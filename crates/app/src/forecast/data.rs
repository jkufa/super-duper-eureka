use std::{ops::Range, rc::Rc};

use retirement_core::{
    project::{
        Band, MonthlyRow, PeriodFlow, Series, WeightedSeries, project_scenario, trace_account,
    },
    scenario::{Account, Compounding, Scenario},
    schedule::Bucket,
};

pub(super) struct Projection {
    pub scenario: Rc<Scenario>,
    pub portfolio: bool,
    pub accounts: Vec<Holding>,
    pub rate: Option<f64>,
    pub baseline: Timeline,
    pub lower: Timeline,
    pub higher: Timeline,
    pub years: Vec<Year>,
}

pub(super) struct Holding {
    /// Position in the original scenario, including excluded accounts.
    pub index: usize,
    pub rate: f64,
    /// Today's rolled balance followed by the close of each projected month.
    pub balances: Rc<[f64]>,
}

pub(super) struct Year {
    /// Position among the projected calendar years.
    index: usize,
    pub year: i16,
    pub months: Range<usize>,
    pub weighted_rate: Option<f64>,
}

pub(super) struct Timeline {
    pub opening: f64,
    pub months: Vec<MonthlyRow>,
    /// One flow per month in `months`.
    monthly: Vec<PeriodFlow>,
    /// One flow per calendar year in `months`.
    yearly: Vec<PeriodFlow>,
}

impl From<&Series> for Timeline {
    fn from(series: &Series) -> Self {
        Self {
            opening: series.start_balance(),
            months: series.monthly().to_vec(),
            monthly: series.flows().to_vec(),
            yearly: series.yearly_flows().to_vec(),
        }
    }
}

impl From<&WeightedSeries> for Timeline {
    fn from(series: &WeightedSeries) -> Self {
        Self {
            opening: series.start_balance(),
            months: series.monthly().to_vec(),
            monthly: series.flows().to_vec(),
            yearly: series.yearly_flows().to_vec(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub(super) struct Period {
    pub opening: f64,
    pub deposits: f64,
    pub interest: f64,
    pub closing: f64,
}

impl Timeline {
    /// Boundary zero is today. Each following boundary closes one monthly row.
    pub fn balance(&self, boundary: usize) -> f64 {
        match boundary {
            0 => self.opening,
            _ => self.months[boundary - 1].balance(),
        }
    }

    pub fn closing(&self) -> f64 {
        self.balance(self.months.len())
    }

    pub fn whole(&self) -> Period {
        let last = self.months.last();
        Period {
            opening: self.opening,
            deposits: last.map_or(0., |row| row.contributions()),
            interest: last.map_or(0., |row| row.interest()),
            closing: self.closing(),
        }
    }

    pub fn year(&self, year: &Year) -> Period {
        self.period(year.months.clone(), self.yearly[year.index])
    }

    pub fn month(&self, index: usize) -> Period {
        self.period(index..index + 1, self.monthly[index])
    }

    fn period(&self, months: Range<usize>, flow: PeriodFlow) -> Period {
        Period {
            opening: self.balance(months.start),
            deposits: flow.contributions(),
            interest: flow.interest(),
            closing: self.balance(months.end),
        }
    }
}

impl Projection {
    pub fn new(scenario: Rc<Scenario>, account_id: Option<&str>) -> Result<Self, String> {
        let selected = account_id
            .map(|id| {
                scenario
                    .accounts()
                    .iter()
                    .position(|account| account.id().as_str() == id)
                    .ok_or_else(|| format!("Account {id} is no longer in this plan."))
            })
            .transpose()?;
        let output = project_scenario(&scenario).map_err(|error| error.to_string())?;
        let bands = output.bands();
        let base = bands.baseline();
        let total = base.total();
        let accounts: Vec<_> = base
            .accounts()
            .iter()
            .enumerate()
            .filter(|(index, account)| {
                selected.map_or(account.included(), |chosen| *index == chosen)
            })
            .map(|(index, account)| {
                let series = account.series();
                Holding {
                    index,
                    rate: account.annual_rate(),
                    balances: std::iter::once(series.start_balance())
                        .chain(series.monthly().iter().map(|row| row.balance()))
                        .collect(),
                }
            })
            .collect();

        let (baseline, lower, higher, rate) = if let Some(index) = selected {
            let account = &base.accounts()[index];
            (
                Timeline::from(account.series()),
                Timeline::from(bands.negative().accounts()[index].series()),
                Timeline::from(bands.positive().accounts()[index].series()),
                Some(account.annual_rate()),
            )
        } else {
            let baseline = Timeline::from(total);
            let rate = exposed_to_interest(&scenario, &baseline)?.then(|| output.effective_rate());
            (
                baseline,
                Timeline::from(bands.negative().total()),
                Timeline::from(bands.positive().total()),
                rate,
            )
        };
        let years = baseline
            .months
            .chunk_by(|a, b| a.year() == b.year())
            .zip(total.yearly())
            .enumerate()
            .scan(0, |offset, (index, (rows, yearly))| {
                let start = *offset;
                *offset += rows.len();
                Some(Year {
                    index,
                    year: yearly.row().year(),
                    months: start..*offset,
                    weighted_rate: yearly.weighted_rate(),
                })
            })
            .collect();
        Ok(Self {
            scenario,
            portfolio: selected.is_none(),
            accounts,
            rate,
            baseline,
            lower,
            higher,
            years,
        })
    }

    pub fn timeline(&self, band: Band) -> &Timeline {
        match band {
            Band::Baseline => &self.baseline,
            Band::Negative => &self.lower,
            Band::Positive => &self.higher,
        }
    }

    pub fn account(&self, holding: &Holding) -> &Account {
        &self.scenario.accounts()[holding.index]
    }

    pub fn estimated(&self, holding: &Holding) -> bool {
        self.account(holding).balance_as_of() < self.scenario.today()
    }
}

fn exposed_to_interest(scenario: &Scenario, baseline: &Timeline) -> Result<bool, String> {
    let Some((last, earlier)) = baseline.months.split_last() else {
        return Ok(false);
    };
    if baseline.opening > 0. || earlier.last().is_some_and(|row| row.contributions() > 0.) {
        return Ok(true);
    }
    if last.contributions() == 0. {
        return Ok(false);
    }
    if last.interest() != 0. || scenario.interest().compounding() == Compounding::Daily {
        return Ok(true);
    }
    for account in scenario
        .accounts()
        .iter()
        .filter(|account| account.included())
    {
        let trace = trace_account(scenario, account.id().as_str(), Band::Baseline)
            .map_err(|error| error.to_string())?;
        if trace.last().is_some_and(|segment| {
            segment
                .deposits()
                .iter()
                .any(|deposit| deposit.bucket() == Bucket::Start)
        }) {
            return Ok(true);
        }
    }
    Ok(false)
}
