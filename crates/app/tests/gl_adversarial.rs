mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Barrier};
use std::thread;

use app::gl::dto::{
    ClosePeriodInput, CreateDraftInput, CreateDraftLineInput, PostVoucherInput, ReopenPeriodInput,
    VoidVoucherInput,
};
use app::gl::ports::{StoredVoucher, StoredVoucherLine};
use app::gl::validation::round_half_up_0;
use app::gl::{
    GlService, GlUseCases, close_period, create_draft, post_voucher, reopen_period, void_voucher,
};
use app::{AppError, Clock};
use domain::AccountingError;
use domain::Money;
use domain::auth::Role;
use domain::gl::VoucherStatus;

use support::{FakeClock, FakeGlUow, actor, company_id, money, user_id, voucher_id};

#[derive(Debug, PartialEq, Eq)]
enum JsonVal {
    Str(String),
    Num(String),
    Bool(bool),
    Obj(BTreeMap<String, JsonVal>),
}

fn parse_json_object(input: &str) -> Result<BTreeMap<String, JsonVal>, String> {
    let mut chars = input.chars().peekable();
    skip_ws(&mut chars);
    match parse_value(&mut chars)? {
        JsonVal::Obj(map) => {
            skip_ws(&mut chars);
            if chars.peek().is_some() {
                return Err("trailing characters after JSON object".to_owned());
            }
            Ok(map)
        }
        other => Err(format!("expected JSON object, got {other:?}")),
    }
}

fn skip_ws(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    while matches!(chars.peek(), Some(' ' | '\t' | '\n' | '\r')) {
        chars.next();
    }
}

fn parse_value(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Result<JsonVal, String> {
    skip_ws(chars);
    match chars.peek().copied() {
        Some('{') => parse_object(chars),
        Some('"') => parse_string(chars).map(JsonVal::Str),
        Some('t' | 'f') => parse_bool(chars).map(JsonVal::Bool),
        Some(c) if c.is_ascii_digit() || c == '-' => parse_number(chars).map(JsonVal::Num),
        other => Err(format!("unexpected token in JSON value: {other:?}")),
    }
}

fn parse_object(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Result<JsonVal, String> {
    if chars.next() != Some('{') {
        return Err("expected '{'".to_owned());
    }
    let mut map = BTreeMap::new();
    skip_ws(chars);
    if chars.peek() == Some(&'}') {
        chars.next();
        return Ok(JsonVal::Obj(map));
    }
    loop {
        skip_ws(chars);
        let key = parse_string(chars)?;
        skip_ws(chars);
        if chars.next() != Some(':') {
            return Err("expected ':' after object key".to_owned());
        }
        let val = parse_value(chars)?;
        map.insert(key, val);
        skip_ws(chars);
        match chars.next() {
            Some(',') => {}
            Some('}') => return Ok(JsonVal::Obj(map)),
            other => return Err(format!("expected ',' or '}}', got {other:?}")),
        }
    }
}

fn parse_string(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Result<String, String> {
    if chars.next() != Some('"') {
        return Err("expected opening '\"'".to_owned());
    }
    let mut out = String::new();
    while let Some(ch) = chars.next() {
        if (ch as u32) < 0x20 {
            return Err(format!(
                "unescaped control char U+{:04X} in JSON string",
                ch as u32
            ));
        }
        match ch {
            '"' => return Ok(out),
            '\\' => match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('/') => out.push('/'),
                Some('b') => out.push('\u{0008}'),
                Some('f') => out.push('\u{000c}'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('u') => {
                    let mut hex = String::with_capacity(4);
                    for _ in 0..4 {
                        let d = chars
                            .next()
                            .ok_or_else(|| "truncated \\u escape".to_owned())?;
                        hex.push(d);
                    }
                    let code = u32::from_str_radix(&hex, 16)
                        .map_err(|_| format!("invalid \\u hex '{hex}'"))?;
                    let decoded = char::from_u32(code)
                        .ok_or_else(|| format!("invalid scalar U+{code:04X}"))?;
                    out.push(decoded);
                }
                other => return Err(format!("invalid escape '\\{other:?}'")),
            },
            c => out.push(c),
        }
    }
    Err("unterminated JSON string".to_owned())
}

fn parse_bool(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Result<bool, String> {
    let mut word = String::new();
    while matches!(chars.peek(), Some(c) if c.is_ascii_alphabetic()) {
        if let Some(c) = chars.next() {
            word.push(c);
        }
    }
    match word.as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("invalid boolean '{word}'")),
    }
}

fn parse_number(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Result<String, String> {
    let mut num = String::new();
    while matches!(chars.peek(), Some(c) if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
    {
        if let Some(c) = chars.next() {
            num.push(c);
        }
    }
    if num.is_empty() {
        return Err("empty JSON number".to_owned());
    }
    Ok(num)
}

fn balanced_vnd_lines(amount: &str) -> Vec<CreateDraftLineInput> {
    let amt = money(amount);
    vec![
        CreateDraftLineInput::vnd_debit("1111", amt).expect("vnd debit"),
        CreateDraftLineInput::vnd_credit("5111", amt).expect("vnd credit"),
    ]
}

fn draft_input(posting_date: &str, amount: &str) -> CreateDraftInput {
    CreateDraftInput {
        voucher_type: "PKT".to_owned(),
        posting_date: posting_date.to_owned(),
        description: "Adversarial probe".to_owned(),
        intercompany: false,
        lines: balanced_vnd_lines(amount),
    }
}

#[test]
fn boundary_dates_and_non_ascii_digits_probe() {
    let co = company_id(9001);
    let maker = user_id(9010);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));
    let maker_ctx = actor(co, maker, Role::JuniorDataEntry);

    // Valid boundary dates: 1900-01-01, 2000-02-29 (400-year leap), 2024-02-29, 9999-12-31, trailing whitespace/newlines
    for (raw, expected_date, expected_year, expected_month) in [
        ("1900-01-01", "1900-01-01", 1900, 1_u8),
        ("2000-02-29", "2000-02-29", 2000, 2_u8),
        ("2024-02-29", "2024-02-29", 2024, 2_u8),
        ("9999-12-31", "9999-12-31", 9999, 12_u8),
        (" \t2024-02-29\r\n ", "2024-02-29", 2024, 2_u8),
    ] {
        let out = create_draft(&uow, &clock, maker_ctx, draft_input(raw, "1000"))
            .unwrap_or_else(|e| panic!("expected valid date for '{raw}', got {e:?}"));
        assert_eq!(out.posting_date, expected_date);
        assert_eq!(out.period_year, expected_year);
        assert_eq!(out.period_month, expected_month);
    }

    // Invalid boundary dates: 1899-12-31, 1900-02-29 (century non-leap), 2100-02-29,
    // non-ASCII digits, internal newlines, null byte, zero month/day
    for bad in [
        "1899-12-31",
        "1900-02-29",
        "2100-02-29",
        "10000-01-01",
        "2024-00-15",
        "2024-01-00",
        "٢٠٢٤-٠٢-٢٩",
        "２０２４-０２-２９",
        "2024-02-\n29",
        "2024-02-29\0",
        "2024-02-29Z",
    ] {
        let res = create_draft(&uow, &clock, maker_ctx, draft_input(bad, "1000"));
        assert!(
            matches!(res, Err(AppError::Validation(_))),
            "expected Validation error for '{bad}', got {res:?}"
        );
    }

    // Period year/month boundaries for close_period & reopen_period
    let chief_ctx = actor(co, user_id(9011), Role::ChiefAccountant);
    assert!(
        close_period(
            &uow,
            &clock,
            chief_ctx,
            ClosePeriodInput {
                year: 1900,
                month: 1
            }
        )
        .is_ok()
    );
    assert!(
        close_period(
            &uow,
            &clock,
            chief_ctx,
            ClosePeriodInput {
                year: 9999,
                month: 12
            }
        )
        .is_ok()
    );
    for bad_year in [i32::MIN, 1899, 10000, i32::MAX] {
        assert!(matches!(
            close_period(
                &uow,
                &clock,
                chief_ctx,
                ClosePeriodInput {
                    year: bad_year,
                    month: 1
                }
            ),
            Err(AppError::Validation(_))
        ));
    }
    assert_eq!(
        close_period(
            &uow,
            &clock,
            chief_ctx,
            ClosePeriodInput {
                year: 2027,
                month: u8::MAX
            }
        ),
        Err(AppError::Domain(AccountingError::InvalidAmount))
    );
}

#[test]
fn fx_rounding_overflow_and_normalization_probe() {
    let co = company_id(9002);
    let maker = user_id(9020);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));
    let maker_ctx = actor(co, maker, Role::JuniorDataEntry);

    // Exact 0.5 tie vs 0.4999 boundaries in round_half_up_0
    assert_eq!(round_half_up_0(money("0.5")).expect("0.5"), money("1"));
    assert_eq!(
        round_half_up_0(money("0.4999")).expect("0.4999"),
        money("0")
    );
    assert_eq!(
        round_half_up_0(money("0.4999999999999999999999999999")).expect("just below 0.5"),
        money("0")
    );
    assert_eq!(
        round_half_up_0(money("0.5000000000000000000000000000")).expect("exact 0.50..0"),
        money("1")
    );

    // 1 * 0.5 = 0.5 -> 1 VND; 1 * 100.4999 -> 100 VND; lowercase " vnd " & whitespace-padded account_code
    let fx_tie = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "pkt".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "FX 0.5 tie".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::fx_debit(
                    " \t1122\n ",
                    " usd ",
                    money("1"),
                    money("0.5"),
                    money("1"),
                ),
                CreateDraftLineInput::fx_credit(
                    " 5111 ",
                    " vnd ",
                    money("1"),
                    money("1.00"),
                    money("1"),
                ),
            ],
        },
    )
    .expect("0.5 tie and lowercase vnd should succeed");
    assert_eq!(fx_tie.total_amount, money("1"));
    assert_eq!(fx_tie.lines[0].account_code, "1122");
    assert_eq!(fx_tie.lines[0].currency_code, "USD");
    assert_eq!(fx_tie.lines[1].currency_code, "VND");

    let fx_below_half = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "FX 0.4999".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::fx_debit(
                    "1122",
                    "USD",
                    money("1"),
                    money("100.4999"),
                    money("100"),
                ),
                CreateDraftLineInput::vnd_credit("5111", money("100")).expect("cr"),
            ],
        },
    )
    .expect("0.4999 rounds down to 100");
    assert_eq!(fx_below_half.total_amount, money("100"));

    // Fractional orig_amount in USD rounds half-up cleanly (10.5 * 25001 = 262510.5 -> 262511)
    let fractional_usd = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Fractional USD orig_amount".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::fx_debit(
                    "1122",
                    "USD",
                    money("10.5"),
                    money("25001"),
                    money("262511"),
                ),
                CreateDraftLineInput::vnd_credit("5111", money("262511")).expect("cr"),
            ],
        },
    )
    .expect("fractional USD orig_amount should succeed");
    assert_eq!(fractional_usd.total_amount, money("262511"));

    // Fractional orig_amount in VND via vnd_debit helper is rejected (fractional debit)
    let fractional_vnd_helper = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Fractional VND helper".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::vnd_debit("1111", money("100.5")).expect("dr"),
                CreateDraftLineInput::vnd_credit("5111", money("100.5")).expect("cr"),
            ],
        },
    );
    assert!(matches!(
        fractional_vnd_helper,
        Err(AppError::Validation(_))
    ));

    // Decimal::MAX checks: single line at Decimal::MAX succeeds; FX overflow and multi-line sum overflow fail cleanly
    let max_dec = "79228162514264337593543950335";
    assert_eq!(
        round_half_up_0(money(max_dec)).expect("max dec"),
        money(max_dec)
    );
    let max_ok = create_draft(&uow, &clock, maker_ctx, draft_input("2027-07-15", max_dec))
        .expect("Decimal::MAX balanced voucher should succeed");
    assert_eq!(max_ok.total_amount, money(max_dec));

    let fx_mul_overflow = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "FX mul overflow".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::fx_debit(
                    "1122",
                    "USD",
                    money(max_dec),
                    money("2"),
                    money(max_dec),
                ),
                CreateDraftLineInput::vnd_credit("5111", money(max_dec)).expect("cr"),
            ],
        },
    );
    assert_eq!(
        fx_mul_overflow,
        Err(AppError::Domain(AccountingError::ArithmeticOverflow))
    );

    let sum_overflow = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Sum overflow".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::vnd_debit("1111", money(max_dec)).expect("dr1"),
                CreateDraftLineInput::vnd_debit("1121", money("1")).expect("dr2"),
                CreateDraftLineInput::vnd_credit("5111", money(max_dec)).expect("cr"),
            ],
        },
    );
    assert_eq!(
        sum_overflow,
        Err(AppError::Domain(AccountingError::ArithmeticOverflow))
    );

    // Tampered untrimmed account_code in StoredVoucher fails COA lookup on post_voucher
    let chief = user_id(9021);
    let tampered_vid = voucher_id(9022);
    uow.insert_raw_voucher(
        co,
        StoredVoucher {
            id: tampered_vid,
            company_id: co,
            voucher_type: "PKT".to_owned(),
            period_year: 2027,
            period_month: 7,
            posting_date: "2027-07-15".to_owned(),
            description: "Untrimmed stored account".to_owned(),
            status: VoucherStatus::Draft,
            intercompany: false,
            maker_id: maker,
            checker_id: None,
            voided_by: None,
            created_at: "2027-07-15T09:00:00Z".to_owned(),
            posted_at: None,
            voided_at: None,
            lines: vec![
                StoredVoucherLine {
                    line_no: 1,
                    account_code: " 1111 ".to_owned(),
                    currency_code: "VND".to_owned(),
                    orig_amount: money("1000"),
                    fx_rate: money("1"),
                    debit: money("1000"),
                    credit: Money::ZERO,
                    dim_dept: None,
                    dim_project: None,
                    branch_id: None,
                },
                StoredVoucherLine {
                    line_no: 2,
                    account_code: "5111".to_owned(),
                    currency_code: "VND".to_owned(),
                    orig_amount: money("1000"),
                    fx_rate: money("1"),
                    debit: Money::ZERO,
                    credit: money("1000"),
                    dim_dept: None,
                    dim_project: None,
                    branch_id: None,
                },
            ],
        },
    );
    let bad_coa_post = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: tampered_vid,
        },
    );
    assert!(matches!(bad_coa_post, Err(AppError::Validation(_))));
}

#[test]
fn audit_json_escaping_resists_injection_and_all_control_chars() {
    let co = company_id(9003);
    let maker = user_id(9030);
    let chief = user_id(9031);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let tricky_acct = "111\"1\\a\nb\x01";
    uow.seed_accounts(co, &[tricky_acct]);

    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    let mut ctrl_and_injection = String::from("bad\",\"injected\":true,\"x\":\"\\");
    for code in 0_u8..=0x1f {
        ctrl_and_injection.push(char::from(code));
    }
    ctrl_and_injection.push_str("end");

    let draft = create_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: ctrl_and_injection.clone(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::vnd_debit(tricky_acct, money("5000")).expect("dr"),
                CreateDraftLineInput::vnd_credit("5111", money("5000")).expect("cr"),
            ],
        },
    )
    .expect("create_draft with special chars");

    post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    )
    .expect("post_voucher");

    void_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        VoidVoucherInput {
            voucher_id: draft.id,
            reason: ctrl_and_injection.clone(),
        },
    )
    .expect("void_voucher with injection payload");

    close_period(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    )
    .expect("close_period");

    reopen_period(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        ReopenPeriodInput {
            year: 2027,
            month: 7,
            reason: ctrl_and_injection.clone(),
        },
    )
    .expect("reopen_period with injection payload");

    let logs = uow.audit_logs();
    assert_eq!(logs.len(), 5);

    // Every audit_logs.details string must parse strictly as RFC 8259 JSON with expected keys only
    for log in &logs {
        let parsed = parse_json_object(&log.details)
            .unwrap_or_else(|e| panic!("invalid JSON for {}: {e} -> {}", log.action, log.details));
        assert!(
            !parsed.contains_key("injected"),
            "JSON injection succeeded on {}: {}",
            log.action,
            log.details
        );
    }

    let void_obj = parse_json_object(&logs[2].details).expect("void json");
    assert_eq!(void_obj.len(), 4);
    assert_eq!(
        void_obj.get("reason"),
        Some(&JsonVal::Str(ctrl_and_injection.trim().to_owned()))
    );

    let reopen_obj = parse_json_object(&logs[4].details).expect("reopen json");
    assert_eq!(reopen_obj.len(), 3);
    assert_eq!(
        reopen_obj.get("reason"),
        Some(&JsonVal::Str(ctrl_and_injection.trim().to_owned()))
    );
}

#[test]
fn sod_boundary_thresholds_and_void_checker_vs_maker_probe() {
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    // Option B with threshold = Some(0): any valid voucher (> 0) requires ChiefAccountant and Maker != Checker
    let co_zero = company_id(9004);
    let client = user_id(9040);
    let chief_a = user_id(9041);
    let chief_b = user_id(9042);
    let uow_zero = FakeGlUow::with_seeded_company(co_zero, Some(Money::ZERO));

    let d_one = create_draft(
        &uow_zero,
        &clock,
        actor(co_zero, client, Role::ClientAccountant),
        draft_input("2027-07-15", "1"),
    )
    .expect("1 VND draft");
    assert!(matches!(
        post_voucher(
            &uow_zero,
            &clock,
            actor(co_zero, client, Role::ClientAccountant),
            PostVoucherInput {
                voucher_id: d_one.id
            }
        ),
        Err(AppError::Forbidden(_))
    ));
    let d_chief = create_draft(
        &uow_zero,
        &clock,
        actor(co_zero, chief_a, Role::ChiefAccountant),
        draft_input("2027-07-15", "1"),
    )
    .expect("chief draft");
    assert!(matches!(
        post_voucher(
            &uow_zero,
            &clock,
            actor(co_zero, chief_a, Role::ChiefAccountant),
            PostVoucherInput {
                voucher_id: d_chief.id
            }
        ),
        Err(AppError::Forbidden(_))
    ));
    assert!(
        post_voucher(
            &uow_zero,
            &clock,
            actor(co_zero, chief_b, Role::ChiefAccountant),
            PostVoucherInput {
                voucher_id: d_chief.id
            }
        )
        .is_ok()
    );

    // Option B with threshold = Some(50_000_000): exact boundary at 49_999_999 vs 50_000_000
    let co_50m = company_id(9005);
    let uow_50m = FakeGlUow::with_seeded_company(co_50m, Some(money("50000000")));

    let d_below = create_draft(
        &uow_50m,
        &clock,
        actor(co_50m, client, Role::ClientAccountant),
        draft_input("2027-07-15", "49999999"),
    )
    .expect("49_999_999 draft");
    assert!(
        post_voucher(
            &uow_50m,
            &clock,
            actor(co_50m, client, Role::ClientAccountant),
            PostVoucherInput {
                voucher_id: d_below.id
            }
        )
        .is_ok()
    );

    let d_exact = create_draft(
        &uow_50m,
        &clock,
        actor(co_50m, client, Role::ClientAccountant),
        draft_input("2027-07-15", "50000000"),
    )
    .expect("50_000_000 draft");
    assert!(matches!(
        post_voucher(
            &uow_50m,
            &clock,
            actor(co_50m, client, Role::ClientAccountant),
            PostVoucherInput {
                voucher_id: d_exact.id
            }
        ),
        Err(AppError::Forbidden(_))
    ));
    // ChiefAccountant != maker posts 50_000_000, then same checker (who != maker) voids it
    post_voucher(
        &uow_50m,
        &clock,
        actor(co_50m, chief_a, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: d_exact.id,
        },
    )
    .expect("chief_a posts");

    let void_by_checker = void_voucher(
        &uow_50m,
        &clock,
        actor(co_50m, chief_a, Role::ChiefAccountant),
        VoidVoucherInput {
            voucher_id: d_exact.id,
            reason: "checker voids maker's voucher".to_owned(),
        },
    )
    .expect("checker != maker may void");
    assert!(matches!(
        void_by_checker.status,
        VoucherStatus::Voided { .. }
    ));

    // Void when maker == actor is forbidden even if posted by a different checker
    let d_maker_chief = create_draft(
        &uow_50m,
        &clock,
        actor(co_50m, chief_a, Role::ChiefAccountant),
        draft_input("2027-07-15", "50000000"),
    )
    .expect("chief_a draft");
    post_voucher(
        &uow_50m,
        &clock,
        actor(co_50m, chief_b, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: d_maker_chief.id,
        },
    )
    .expect("chief_b posts");
    assert!(matches!(
        void_voucher(
            &uow_50m,
            &clock,
            actor(co_50m, chief_a, Role::ChiefAccountant),
            VoidVoucherInput {
                voucher_id: d_maker_chief.id,
                reason: "maker tries to void".to_owned(),
            }
        ),
        Err(AppError::Forbidden(_))
    ));
}

#[test]
fn concurrent_post_and_close_period_race_preserves_atomicity_and_gapless_seq() {
    let co = company_id(9006);
    let maker = user_id(9060);
    let chief = user_id(9061);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));
    let svc: Arc<dyn GlUseCases> = Arc::new(GlService::new(uow.clone(), clock));

    // 1. Concurrent double-post on the SAME draft: exactly 1 succeeds, 7 return Conflict
    let single_draft = svc
        .create_draft(
            actor(co, maker, Role::JuniorDataEntry),
            draft_input("2027-07-15", "100000"),
        )
        .expect("single draft");
    let post_threads = 8;
    let barrier = Arc::new(Barrier::new(post_threads));
    let mut handles = Vec::with_capacity(post_threads);
    for _ in 0..post_threads {
        let s = Arc::clone(&svc);
        let b = Arc::clone(&barrier);
        let vid = single_draft.id;
        handles.push(thread::spawn(move || {
            b.wait();
            s.post_voucher(
                actor(co, chief, Role::ChiefAccountant),
                PostVoucherInput { voucher_id: vid },
            )
        }));
    }
    let mut ok_count = 0usize;
    let mut conflict_count = 0usize;
    for h in handles {
        match h.join().expect("thread join") {
            Ok(_) => ok_count += 1,
            Err(AppError::Conflict(_)) => conflict_count += 1,
            Err(other) => panic!("unexpected error on concurrent double-post: {other:?}"),
        }
    }
    assert_eq!(ok_count, 1);
    assert_eq!(conflict_count, post_threads - 1);
    assert_eq!(uow.sequence_value(co, "PKT", 2027, 7), 1);

    // 2. Concurrent post_voucher across 20 drafts racing with close_period(2027, 7)
    let draft_count = 20;
    let mut draft_ids = Vec::with_capacity(draft_count);
    for _ in 0..draft_count {
        let d = svc
            .create_draft(
                actor(co, maker, Role::JuniorDataEntry),
                draft_input("2027-07-16", "200000"),
            )
            .expect("race draft");
        draft_ids.push(d.id);
    }

    let race_barrier = Arc::new(Barrier::new(draft_count + 1));
    let mut post_handles = Vec::with_capacity(draft_count);
    for vid in draft_ids {
        let s = Arc::clone(&svc);
        let b = Arc::clone(&race_barrier);
        post_handles.push(thread::spawn(move || {
            b.wait();
            s.post_voucher(
                actor(co, chief, Role::ChiefAccountant),
                PostVoucherInput { voucher_id: vid },
            )
        }));
    }
    let close_handle = {
        let s = Arc::clone(&svc);
        let b = Arc::clone(&race_barrier);
        thread::spawn(move || {
            b.wait();
            s.close_period(
                actor(co, chief, Role::ChiefAccountant),
                ClosePeriodInput {
                    year: 2027,
                    month: 7,
                },
            )
        })
    };

    close_handle
        .join()
        .expect("close join")
        .expect("close_period succeeds");

    let mut posted_numbers = BTreeSet::new();
    let mut closed_rejections = 0usize;
    for h in post_handles {
        match h.join().expect("post join") {
            Ok(v) => match v.status {
                VoucherStatus::Posted { voucher_number } => {
                    assert!(
                        posted_numbers.insert(voucher_number.clone()),
                        "duplicate voucher number {voucher_number}"
                    );
                }
                other => panic!("unexpected status {other:?}"),
            },
            Err(AppError::Domain(AccountingError::PeriodClosed(label))) => {
                assert_eq!(label, "2027-07");
                closed_rejections += 1;
            }
            Err(other) => panic!("unexpected error in post-vs-close race: {other:?}"),
        }
    }

    let total_posted = 1 + posted_numbers.len();
    assert_eq!(posted_numbers.len() + closed_rejections, draft_count);
    assert_eq!(
        uow.sequence_value(co, "PKT", 2027, 7),
        u32::try_from(total_posted).expect("u32")
    );
    for seq in 2..=total_posted {
        let expected = format!("PKT-202707-{seq:04}");
        assert!(
            posted_numbers.contains(&expected),
            "missing gapless voucher number {expected}"
        );
    }
    let post_audits = uow
        .audit_logs()
        .into_iter()
        .filter(|a| a.action == "POST_VOUCHER")
        .count();
    assert_eq!(post_audits, total_posted);

    // 3. Concurrent void_voucher on the same posted voucher: exactly 1 succeeds, 7 return AlreadyVoided
    let void_target = svc
        .create_draft(
            actor(co, maker, Role::JuniorDataEntry),
            draft_input("2027-08-01", "300000"),
        )
        .expect("aug draft");
    svc.post_voucher(
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: void_target.id,
        },
    )
    .expect("aug post");

    let void_threads = 8;
    let void_barrier = Arc::new(Barrier::new(void_threads));
    let mut void_handles = Vec::with_capacity(void_threads);
    for _ in 0..void_threads {
        let s = Arc::clone(&svc);
        let b = Arc::clone(&void_barrier);
        let vid = void_target.id;
        void_handles.push(thread::spawn(move || {
            b.wait();
            s.void_voucher(
                actor(co, chief, Role::ChiefAccountant),
                VoidVoucherInput {
                    voucher_id: vid,
                    reason: "concurrent void".to_owned(),
                },
            )
        }));
    }
    let mut void_ok = 0usize;
    let mut already_voided = 0usize;
    for h in void_handles {
        match h.join().expect("void join") {
            Ok(_) => void_ok += 1,
            Err(AppError::Domain(AccountingError::AlreadyVoided)) => already_voided += 1,
            Err(other) => panic!("unexpected concurrent void error: {other:?}"),
        }
    }
    assert_eq!(void_ok, 1);
    assert_eq!(already_voided, void_threads - 1);

    // 4. Cross-company voucher void & period reopen remain isolated
    let co_other = company_id(9007);
    let uow_other = uow.clone();
    uow_other.seed_company(app::gl::ports::CompanyGlConfig {
        company_id: co_other,
        regime: domain::gl::account::AccountingRegime::Tt99_2025,
        functional_currency: "VND".to_owned(),
        approval_threshold: None,
    });
    assert!(matches!(
        svc.void_voucher(
            actor(co_other, chief, Role::ChiefAccountant),
            VoidVoucherInput {
                voucher_id: void_target.id,
                reason: "cross-tenant void".to_owned(),
            }
        ),
        Err(AppError::NotFound(_))
    ));
    assert!(matches!(
        svc.reopen_period(
            actor(co_other, chief, Role::ChiefAccountant),
            ReopenPeriodInput {
                year: 2027,
                month: 7,
                reason: "cross-tenant reopen".to_owned(),
            }
        ),
        Err(AppError::NotFound(_))
    ));
}
