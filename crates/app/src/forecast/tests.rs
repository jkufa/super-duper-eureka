use std::rc::Rc;

use gpui_kit::{TestAppContext, base::Root, px, size, test::TestWindowExt};
use retirement_core::{
    date::CalendarDate,
    project::{Band, project_scenario},
    scenario::Scenario,
};
use serde_json::{Value, json};

use super::{
    Forecast, Studio,
    data::{Period, Projection},
    grouped, money,
};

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
fn whole_dollars_and_trace_cents_group_after_rounding() {
    assert_eq!(money(999.99), "$1,000");
    assert_eq!(money(-0.01), "$0");
    assert_eq!(money(-1234567.8), "-$1,234,568");
    assert_eq!(money(1e20), "$100,000,000,000,000,000,000");
    assert_eq!(grouped(-0.03, 2), "-$0.03");
    assert_eq!(grouped(999.999, 2), "$1,000.00");
}

#[test]
fn portfolio_uses_core_totals_rates_and_original_colors() {
    let scenario = scenario(file());
    let output = project_scenario(&scenario).unwrap();
    let data = Projection::new(Rc::clone(&scenario), None).unwrap();
    let base = output.bands().baseline().total();
    assert_eq!(data.accounts.len(), 2);
    assert_eq!(
        data.accounts[1].color(Studio::Index),
        Studio::Index.color(2)
    );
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
    assert_eq!(
        data.accounts[0].color(Studio::Index),
        Studio::Index.color(1)
    );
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
        data.baseline.period(1..3),
        Period {
            opening: 12100.,
            deposits: 200.,
            interest: 0.,
            closing: 12300.,
        }
    );
    assert_eq!(
        data.baseline.period(2..3),
        Period {
            opening: 12200.,
            deposits: 100.,
            interest: 0.,
            closing: 12300.,
        }
    );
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
            Forecast::build(scenario(file()), None, Studio::Index, cx).unwrap(),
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
        assert_eq!(tooltip.label(), Some("Jan 1, 2027"));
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
    let mut view = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let forecast = Forecast::build(scenario(file()), Some("ira"), Studio::Index, cx).unwrap();
        view = Some(forecast.clone());
        Root::new(forecast, window, cx)
    });
    let view = view.unwrap();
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
        for studio in Studio::ALL.into_iter().rev() {
            view.update(cx, |forecast, cx| forecast.choose_design(studio, cx));
            window.render_frame(cx);
            assert_eq!(window.find("forecast-year-2026").expanded(), Some(true));
            assert_eq!(window.find("forecast-month-2026-12").expanded(), Some(true));
            assert!(
                window
                    .debug_a11y_tree_json()
                    .unwrap()
                    .contains("Paycheck, $100.00")
            );
        }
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
            Forecast::build(scenario(raw), Some("cash"), Studio::Index, cx).unwrap(),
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
fn year_ruler_inspects_the_same_projection_by_pointer_and_keyboard(cx: &mut TestAppContext) {
    use gpui_kit::{Role, point, test::TestQueryExt};

    cx.update(crate::design::init);
    let mut raw = file();
    raw["endDate"] = json!("2056-01-01");
    let scenario = scenario(raw);
    let projection = project_scenario(&scenario).unwrap();
    let baseline = projection.bands().baseline().total();
    let (_, cx) = cx.add_window_view(|window, cx| {
        Root::new(
            Forecast::build(Rc::clone(&scenario), None, Studio::Timeline, cx).unwrap(),
            window,
            cx,
        )
    });
    cx.simulate_resize(size(px(700.), px(960.)));
    cx.update(|window, cx| {
        window.render_frame(cx);
        let total = |window: &gpui_kit::Window| {
            window
                .find("forecast-total")
                .label()
                .unwrap()
                .rsplit_once(", $")
                .map(|(_, amount)| format!("${amount}"))
                .unwrap()
        };
        let slider =
            |window: &gpui_kit::Window| window.find_all_by_role(Role::Slider).pop().unwrap();
        assert_eq!(total(window), money(baseline.final_balance()));
        let plot = window.find("forecast-plot").bounds();
        let ruler = window.find("forecast-ruler").bounds();
        window.click("forecast-ruler", cx);
        assert_eq!(slider(window).focused(), Some(true));
        let middle = money(baseline.yearly()[14].row().balance());
        assert_eq!(total(window), middle);
        assert_eq!(
            slider(window).label(),
            Some(format!("Forecast year, Jan 1, 2041, {middle}").as_str())
        );
        window.press("tab", cx);
        assert_eq!(slider(window).focused(), Some(false));
        window.press("shift-tab", cx);
        assert_eq!(slider(window).focused(), Some(true));
        window.press("left", cx);
        assert_eq!(total(window), money(baseline.yearly()[13].row().balance()));
        window.press("right", cx);
        assert_eq!(total(window), middle);
        window.press("home", cx);
        window.press("left", cx);
        assert_eq!(total(window), money(baseline.start_balance()));
        window.press("end", cx);
        window.press("right", cx);
        assert_eq!(total(window), money(baseline.final_balance()));
        window.drag(
            ruler.center(),
            point(ruler.left() + ruler.size.width / 3., ruler.center().y),
            cx,
        );
        assert_eq!(total(window), money(baseline.yearly()[9].row().balance()));
        window.click("chart-range", cx);
        assert_eq!(slider(window).focused(), Some(false));
        assert_eq!(total(window), money(baseline.yearly()[9].row().balance()));
        assert_eq!(window.find("forecast-plot").bounds(), plot);
    });
}

#[gpui_kit::test]
fn ruler_distinguishes_dates_in_the_same_year(cx: &mut TestAppContext) {
    use gpui_kit::test::TestQueryExt;

    cx.update(crate::design::init);
    let mut raw = file();
    raw["endDate"] = json!("2026-12-28");
    let (_, cx) = cx.add_window_view(|window, cx| {
        Root::new(
            Forecast::build(scenario(raw), Some("work"), Studio::Timeline, cx).unwrap(),
            window,
            cx,
        )
    });
    cx.simulate_resize(size(px(700.), px(900.)));
    cx.update(|window, cx| {
        window.render_frame(cx);
        let end = window.find("forecast-total");
        window.click("forecast-ruler", cx);
        window.press("home", cx);
        assert!(
            window
                .find_by_label("Forecast date, Dec 15, 2026, $25,000")
                .visible()
        );
        assert_ne!(end.label(), window.find("forecast-total").label());
        window.press("end", cx);
        assert_eq!(end.label(), window.find("forecast-total").label());
    });
}
