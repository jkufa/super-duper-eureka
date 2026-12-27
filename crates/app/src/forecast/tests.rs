use std::rc::Rc;

use gpui_kit::{TestAppContext, base::Root, px, size, test::TestWindowExt};
use retirement_core::{
    date::CalendarDate,
    project::{Band, project_scenario},
    scenario::Scenario,
};
use serde_json::{Value, json};

use super::{
    Design, Forecast,
    data::{Period, Projection},
};
use crate::amounts::Amounts;

pub(super) fn file() -> Value {
    json!({
        "version": 1,
        "endDate": "2027-03-01",
        "interest": {"annualRate": 0.06, "variance": 0.02},
        "salary": {"annualBase": 0, "asOf": "2026-01-01"},
        "accounts": [
            { "id": "ira", "name": "Roth IRA", "kind": "roth", "included": true,
              "balance": 12000, "balanceAsOf": "2026-12-01", "contributions": [
                  {"id": "save", "name":"Paycheck", "type":"flat", "amount":100,
                   "timing":{"frequency":"monthly","placement":"end"}}
              ] },
            { "id": "cash", "name": "Savings", "kind": "other", "included": false,
              "balance": 500, "balanceAsOf": "2026-12-15", "annualRate": 0.0, "contributions": [] },
            { "id": "work", "name": "Workplace", "kind": "pretax", "included": true,
              "balance": 25000, "balanceAsOf": "2026-12-15", "annualRate": 0.075, "contributions": [] }
        ]
    })
}

pub(super) fn scenario(file: Value) -> Rc<Scenario> {
    Rc::new(
        Scenario::parse(
            serde_json::from_value(file).unwrap(),
            CalendarDate::parse("2026-12-15").unwrap(),
        )
        .unwrap(),
    )
}

#[test]
fn portfolio_uses_core_totals_rates_and_original_colors() {
    let scenario = scenario(file());
    let output = project_scenario(&scenario).unwrap();
    let data = Projection::new(Rc::clone(&scenario), None).unwrap();
    let base = output.bands().baseline().total();
    assert_eq!(data.accounts.len(), 2);
    assert_eq!(data.accounts[1].index, 2);
    assert!(data.estimated(&data.accounts[0]));
    assert_eq!(data.baseline.opening, base.start_balance());
    assert_eq!(data.rate, Some(output.effective_rate()));
    assert_eq!(
        data.years[1].weighted_rate,
        base.yearly()[1].weighted_rate()
    );
    assert_ne!(data.rate, data.years[1].weighted_rate);
    assert_eq!(
        data.timeline(Band::Negative).closing(),
        output.bands().negative().total().final_balance()
    );
    assert_eq!(
        data.timeline(Band::Positive).closing(),
        output.bands().positive().total().final_balance()
    );
    assert_eq!(data.baseline.closing(), base.final_balance());
}

#[test]
fn excluded_accounts_have_their_own_complete_forecast() {
    let scenario = scenario(file());
    let data = Projection::new(Rc::clone(&scenario), Some("cash")).unwrap();
    assert_eq!(data.accounts.len(), 1);
    assert_eq!(data.accounts[0].index, 1);
    assert_eq!(data.rate, Some(0.));
    assert_eq!(data.baseline.opening, 500.);
    assert_eq!(data.baseline.closing(), 500.);
    assert!(data.higher.closing() > 500.);
    assert!(data.lower.closing() < 500.);
    assert!(Projection::new(scenario, Some("missing")).is_err());
}

#[test]
fn partial_years_and_months_show_flows_in_the_period_only() {
    let mut file = file();
    file["interest"]["annualRate"] = json!(0.);
    let data = Projection::new(scenario(file), Some("ira")).unwrap();
    assert_eq!(data.years.len(), 2);
    assert_eq!(data.years[0].months, 0..1);
    assert_eq!(data.years[1].months, 1..3);
    assert_eq!(
        data.baseline.year(&data.years[1]),
        Period {
            opening: 12100.,
            deposits: 200.,
            interest: 0.,
            closing: 12300.,
        }
    );
    assert_eq!(
        data.baseline.month(2),
        Period {
            opening: 12200.,
            deposits: 100.,
            interest: 0.,
            closing: 12300.,
        }
    );
}

#[test]
fn a_month_shows_its_own_deposits_not_the_rounded_difference_of_totals() {
    let mut file = file();
    file["interest"]["annualRate"] = json!(0.);
    file["accounts"][0]["contributions"] = json!([
        {
            "id": "first",
            "type": "flat",
            "amount": 500.04,
            "timing": { "frequency": "oneTime", "on": "2026-12-20" }
        },
        {
            "id": "second",
            "type": "flat",
            "amount": 99.5,
            "timing": { "frequency": "oneTime", "on": "2027-01-10" }
        }
    ]);
    let id = file["accounts"][0]["id"].as_str().unwrap().to_owned();
    let data = Projection::new(scenario(file), Some(&id)).unwrap();
    let january = data.baseline.month(1);
    assert_eq!(january.deposits, 99.5);
    assert_eq!(Amounts::Shown.projected(january.deposits), "$100");
    assert_eq!(
        data.baseline.whole().deposits,
        data.baseline.months.last().unwrap().contributions()
    );
}

#[test]
fn a_year_of_deposits_across_accounts_rounds_like_its_closing_balance() {
    let account = |id: &str, january: f64, february: f64| {
        let deposit = |month: &str, amount: f64, on: &str| {
            json!({ "id": format!("{id}-{month}"), "name": month, "type": "flat", "amount": amount,
                    "timing": { "frequency": "oneTime", "on": on } })
        };
        json!({ "id": id, "name": id, "kind": "other", "included": true, "balance": 0, "balanceAsOf": "2026-12-15", "contributions": [
            deposit("january", january, "2027-01-15"),
            deposit("february", february, "2027-02-15"),
        ] })
    };
    let mut file = file();
    file["interest"] = json!({ "annualRate": 0. });
    file["accounts"] = json!([account("a", 12.5, 11.11), account("b", 21.02, 54.87)]);
    let data = Projection::new(scenario(file), None).unwrap();
    let year = data.baseline.year(&data.years[1]);
    assert_eq!(Amounts::Shown.projected(year.deposits), "$100");
    assert_eq!(Amounts::Shown.projected(year.closing), "$100");
}

#[test]
fn no_exposure_is_distinct_from_a_return_of_zero() {
    let mut file = file();
    file["accounts"][0]["balance"] = json!(0.);
    file["accounts"][2]["balance"] = json!(0.);
    file["interest"]["annualRate"] = json!(0.);
    file["endDate"] = json!("2027-01-01");
    let end_only = Projection::new(scenario(file.clone()), None).unwrap();
    assert_eq!(end_only.baseline.closing(), 100.);
    assert_eq!(end_only.rate, None);
    file["accounts"][0]["contributions"][0]["timing"]["day"] = json!(17);
    file["accounts"][0]["contributions"][0]["timing"]["placement"] = json!("start");
    file["accounts"][2]["annualRate"] = json!(0.);
    assert_eq!(
        Projection::new(scenario(file.clone()), None).unwrap().rate,
        None
    );
    file["accounts"][0]["contributions"][0]["timing"]["day"] = json!(16);
    let start = Projection::new(scenario(file.clone()), None).unwrap();
    assert_eq!(start.rate, Some(0.));
    file["accounts"] = json!([]);
    let empty = Projection::new(scenario(file), None).unwrap();
    assert_eq!(empty.rate, None);
    assert_eq!(empty.years[0].weighted_rate, None);
}

#[gpui_kit::test]
fn chart_modes_hover_and_layout_at_minimum_width(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    cx.update(|cx| cx.set_reduce_motion(true));
    let (_, cx) = cx.add_window_view(|window, cx| {
        Root::new(
            Forecast::build(scenario(file()), None, Design::Mosaic, cx).unwrap(),
            window,
            cx,
        )
    });
    cx.simulate_resize(size(px(700.), px(1050.)));
    cx.update(|window, cx| {
        window.render_frame(cx);
        let plot = window.find("forecast-plot").bounds();
        assert!(plot.size.width > px(630.));
        assert!(plot.bottom() < px(405.));
        assert!(
            window.find("forecast-total").bounds().right()
                < window.find("chart-accounts").bounds().left()
        );
        assert_eq!(window.find("chart-accounts").selected(), Some(true));
        window.hover("forecast-plot", cx);
        let tooltip = window.find("forecast-tooltip");
        assert!(tooltip.visible());
        assert_eq!(tooltip.label(), Some("Jan 1, 2027, $37,241"));
        window.click("chart-growth", cx);
        assert_eq!(window.find("chart-growth").selected(), Some(true));
        window.click("chart-range", cx);
        assert_eq!(window.find("chart-range").selected(), Some(true));
        assert_eq!(window.find("chart-growth").selected(), Some(false));
        assert_eq!(window.find("forecast-plot").bounds(), plot);
    });
}

#[gpui_kit::test]
fn month_inspection_and_band_changes_follow_real_clicks(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    cx.update(|cx| cx.set_reduce_motion(true));
    let (_, cx) = cx.add_window_view(|window, cx| {
        Root::new(
            Forecast::build(scenario(file()), Some("ira"), Design::Mosaic, cx).unwrap(),
            window,
            cx,
        )
    });
    cx.simulate_resize(size(px(940.), px(1200.)));
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("forecast-month-2026-12").is_none());
        window.click("forecast-year-2026", cx);
        assert_eq!(window.find("forecast-year-2026").expanded(), Some(true));
        assert!(window.try_find("forecast-calculation").is_none());
        window.click("forecast-month-2026-12", cx);
        assert!(window.find("forecast-calculation").visible());
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains("17 of 31 days from Dec 15, 2026"));
        assert!(tree.contains("Paycheck, $100.00"));
        let baseline = window.find("forecast-month-2026-12");
        window.click("results-higher", cx);
        assert!(window.try_find("forecast-calculation").is_none());
        let higher = window.find("forecast-month-2026-12");
        assert_ne!(higher.label(), baseline.label());
        window.click("forecast-month-2026-12", cx);
        assert!(window.find("forecast-calculation").visible());
        window.press("enter", cx);
        assert!(window.try_find("forecast-calculation").is_none());
        window.click("forecast-year-2026", cx);
        assert!(window.try_find("forecast-month-2026-12").is_none());
    });
}

#[gpui_kit::test]
fn long_forecasts_page_by_year_and_keep_the_partial_final_month(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let mut raw = file();
    raw["endDate"] = json!("2066-01-12");
    let (_, cx) = cx.add_window_view(|window, cx| {
        Root::new(
            Forecast::build(scenario(raw), Some("cash"), Design::Mosaic, cx).unwrap(),
            window,
            cx,
        )
    });
    cx.simulate_resize(size(px(700.), px(960.)));
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("forecast-year-2066").is_none());
        window.click("next-years", cx);
        assert!(window.try_find("forecast-year-2026").is_none());
        window.click("forecast-year-2066", cx);
        assert!(window.find("forecast-month-2066-01").visible());
        assert!(window.try_find("forecast-month-2066-02").is_none());
        window.click("previous-years", cx);
        assert!(window.find("forecast-year-2026").visible());
    });
}

#[gpui_kit::test]
fn hovering_a_hidden_chart_masks_the_balance_in_both_designs(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    cx.update(|cx| {
        cx.set_reduce_motion(true);
        cx.set_global(crate::amounts::Amounts::Hidden);
    });
    let mut forecast = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = Forecast::build(scenario(file()), None, Design::Index, cx).unwrap();
        forecast = Some(view.clone());
        Root::new(view, window, cx)
    });
    let forecast = forecast.unwrap();
    cx.simulate_resize(size(px(700.), px(1050.)));
    for design in Design::ALL {
        cx.update(|window, cx| {
            forecast.update(cx, |view, cx| view.choose_design(design, cx));
            window.render_frame(cx);
            window.hover("forecast-plot", cx);
            assert_eq!(
                window.find("forecast-tooltip").label(),
                Some("Jan 1, 2027, $••••••")
            );
        });
    }
}
