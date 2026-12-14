use domain::cost::compute_finished_goods_cost;
use domain::fa::{monthly_straight_line_depreciation, tax_depreciable_basis};
use domain::inv::{compute_nrv_provision, weighted_average_unit_cost};
use domain::money::Money;
use rust_decimal::Decimal;

#[test]
fn inv_weighted_avg_and_nrv_provision() {
    let unit = weighted_average_unit_cost(
        Money::from_decimal(Decimal::from(10_000_000)),
        Decimal::from(3),
    )
    .expect("unit cost");
    assert_eq!(unit.as_decimal(), Decimal::from(3_333_333));

    assert_eq!(
        compute_nrv_provision(
            Money::from_decimal(Decimal::from(5_000_000)),
            Money::from_decimal(Decimal::from(4_200_000)),
        )
        .as_decimal(),
        Decimal::from(800_000)
    );
    assert_eq!(
        compute_nrv_provision(
            Money::from_decimal(Decimal::from(4_000_000)),
            Money::from_decimal(Decimal::from(4_500_000)),
        )
        .as_decimal(),
        Decimal::ZERO
    );
}

#[test]
fn fa_car_cap_and_monthly_depreciation() {
    let car_cost = Money::from_decimal(Decimal::from(2_400_000_000_i64));
    let basis = tax_depreciable_basis(car_cost, true);
    assert_eq!(basis.as_decimal(), Decimal::from(1_600_000_000_i64));

    let monthly = monthly_straight_line_depreciation(basis, 120).expect("monthly");
    assert_eq!(monthly.as_decimal(), Decimal::from(13_333_333));
}

#[test]
fn cost_154_finished_goods_calculation() {
    let fg = compute_finished_goods_cost(
        Money::from_decimal(Decimal::from(1_000_000)),
        Money::from_decimal(Decimal::from(5_000_000)),
        Money::from_decimal(Decimal::from(2_000_000)),
        Money::from_decimal(Decimal::from(1_500_000)),
        Money::from_decimal(Decimal::from(500_000)),
    )
    .expect("fg cost");
    assert_eq!(fg.as_decimal(), Decimal::from(9_000_000));
}
