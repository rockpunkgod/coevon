//! Linux IIO's two rescale helpers use a struct plus output pointers. Only
//! these known ABIs are adapted. The selected C body is compiled unchanged.
//! The independent oracle uses widened rational arithmetic, with truncation
//! towards zero, instead of executing a second copy of the driver's algorithm.
use super::super::Expectation;
use super::{number, Case, Language, Profile};
use serde_json::{json, Value};

const INT: i64 = 1;
const MICRO: i64 = 2;
const NANO: i64 = 3;
const FRACTIONAL: i64 = 10;
const LOG2: i64 = 11;

pub(super) fn adapter(
    lang: Language,
    symbol: &str,
    args: &str,
    body: &str,
) -> Option<(Profile, &'static [&'static str])> {
    if lang != Language::C || !body.contains("IIO_VAL_INT") {
        return None;
    }
    let compact = args.split_whitespace().collect::<String>();
    const OFFSET: &str = concat!(
        "(structrescale*rescale,intscale_type,intscale,intscale2,",
        "intschan_off,int*val,int*val2)"
    );
    const SCALE: &str = "(structrescale*rescale,intscale_type,int*val,int*val2)";
    match (symbol, compact.as_str()) {
        ("rescale_process_offset", OFFSET) => Some((
            Profile::IioOffset,
            &["offset", "scale_type", "scale", "scale2", "schan_off"],
        )),
        ("rescale_process_scale", SCALE) => Some((
            Profile::IioScale,
            &["numerator", "denominator", "scale_type", "val", "val2"],
        )),
        _ => None,
    }
}

pub(super) fn valid_inputs(profile: Profile, args: &[Value]) -> bool {
    let idx = if profile == Profile::IioOffset { 1 } else { 2 };
    args.len() == 5
        && matches!(
            args[idx].as_i64(),
            Some(INT | MICRO | NANO | FRACTIONAL | LOG2)
        )
}

fn multiplier(format: i64) -> i128 {
    if format == MICRO {
        1_000_000
    } else {
        1_000_000_000
    }
}

fn fits(n: i128) -> bool {
    i32::try_from(n).is_ok()
}

fn expected_offset([offset, format, whole, frac, channel]: [i64; 5]) -> Option<Value> {
    let (w, f) = (whole as i128, frac as i128);
    let (num, den) = match format {
        INT => (w, 1),
        FRACTIONAL if f != 0 => (w, f),
        LOG2 if (0..31).contains(&frac) => (w, 1i128 << frac),
        MICRO | NANO => {
            if whole > 0 && frac < 0 {
                return Some(json!({"exception":"EINVAL"}));
            }
            let unit = multiplier(format);
            let magnitude = w.abs() * unit + f.abs();
            (
                if w < 0 || f < 0 {
                    -magnitude
                } else {
                    magnitude
                },
                unit,
            )
        }
        _ => return None,
    };
    if num == 0 {
        return None;
    }
    let offset = channel as i128 + offset as i128 * den / num;
    fits(offset).then(|| json!({"value":number(offset)}))
}

pub(super) fn scale_outcome(format: i64, a: i64, b: i64) -> Value {
    let name = match format {
        INT => return json!({"value":a}),
        MICRO => "MICRO",
        NANO => "NANO",
        FRACTIONAL => "FRACTIONAL",
        LOG2 => "LOG2",
        -22 => return json!({"exception":"EINVAL"}),
        -95 => return json!({"exception":"EOPNOTSUPP"}),
        _ => return json!({"exception":"InvalidReturn"}),
    };
    json!({"value":{"format":name,"val":a,"val2":b}})
}

fn expected_scale([num, den, format, a, b]: [i64; 5]) -> Option<Value> {
    if den == 0 {
        return None;
    }
    let (format, x, y) = match format {
        INT if den == 1 => (INT, a * num, 0),
        INT => (FRACTIONAL, a * num, den),
        FRACTIONAL if b != 0 => (FRACTIONAL, a * num, b * den),
        MICRO | NANO => {
            let unit = multiplier(format);
            let mag = (a as i128).abs() * unit + (b as i128).abs();
            let signed = if a < 0 || b < 0 { -mag } else { mag };
            let scaled = signed * num as i128 / den as i128;
            let whole = scaled / unit;
            if !fits(whole) {
                return None;
            }
            let mut frac = scaled % unit;
            if whole != 0 {
                frac = frac.abs();
            }
            (format, whole as i64, frac as i64)
        }
        _ => return None,
    };
    (fits(x as i128) && fits(y as i128)).then(|| scale_outcome(format, x, y))
}

pub(super) fn oracle(profile: Profile, args: &[Value]) -> Option<Expectation> {
    let input = args
        .iter()
        .map(Value::as_i64)
        .collect::<Option<Vec<_>>>()?
        .try_into()
        .ok()?;
    let expected = match profile {
        Profile::IioOffset => expected_offset(input)?,
        Profile::IioScale => expected_scale(input)?,
        _ => return None,
    };
    Some(Expectation {
        basis: "iio",
        expected,
        evidence: None,
    })
}

pub(super) fn generate(target: usize, profile: Profile) -> Vec<Case> {
    let lo = i32::MIN as i64;
    let hi = i32::MAX as i64;
    let mut rows = vec![];
    for format in [MICRO, NANO] {
        let half = multiplier(format) as i64 / 2;
        if profile == Profile::IioOffset {
            rows.extend([
                ("fixed", [6, format, -1, half, 1]),
                ("fixed", [6, format, 0, -half, 1]),
                ("signs", [6, format, 1, -half, 1]),
                ("negative", [-6, format, -1, half, 1]),
                ("positive", [6, format, 1, half, 1]),
                ("zero", [0, format, -1, half, 0]),
                ("divzero", [6, format, 0, 0, 1]),
                ("minimum", [lo, format, -1, 0, 0]),
                ("maximum", [hi, format, 0, 1, 0]),
            ]);
        } else {
            rows.extend([
                ("fixed", [1, 1, format, -1, half]),
                ("fixed", [1, 1, format, 0, -half]),
                ("signs", [-1, 1, format, -1, half]),
                ("signs", [1, -1, format, 1, half]),
                ("zero", [0, 1, format, 1, half]),
                ("divzero", [1, 0, format, 1, half]),
                ("minimum", [1, 1, format, lo, 0]),
                ("maximum", [hi, 1, format, 2, half]),
            ]);
        }
    }
    if profile == Profile::IioOffset {
        rows.extend([
            ("divzero", [6, INT, 0, 0, 1]),
            ("negative", [-6, INT, 2, 0, 1]),
            ("minneg", [lo, INT, -1, 0, 0]),
            ("signs", [6, FRACTIONAL, -3, 2, 1]),
            ("positive", [6, LOG2, 3, 1, 1]),
            ("divzero", [6, FRACTIONAL, 0, 2, 1]),
        ]);
    } else {
        rows.extend([
            ("minneg", [-1, 1, INT, lo, 0]),
            ("product", [2, 1, INT, hi, 0]),
            ("positive", [2, 3, INT, 7, 0]),
            ("negative", [-2, 3, FRACTIONAL, 7, 4]),
        ]);
    }
    rows.into_iter()
        .map(|(category, values)| {
            let args = values.into_iter().map(Value::from).collect::<Vec<_>>();
            let expected = oracle(profile, &args);
            Case {
                target,
                category,
                args,
                expected,
            }
        })
        .collect()
}
