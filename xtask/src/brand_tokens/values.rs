//! Finds values in the parsed snapshot and checks their format.

use yaml_rust2::Yaml;

/// The value at `path` in `brand.yaml`: keys separated by dots, `[key=value]` for the one list
/// entry whose key has that value, a number for a list entry counted from 1.
pub(crate) fn in_yaml<'a>(root: &'a Yaml, path: &str) -> Option<&'a str> {
    node_in_yaml(root, path)?.as_str()
}

/// The number at `path` in `brand.yaml`, which may be written as a number or as text.
pub(crate) fn number_in_yaml(root: &Yaml, path: &str) -> Option<f64> {
    match node_in_yaml(root, path)? {
        Yaml::Integer(number) => fraction(&number.to_string()),
        Yaml::Real(text) | Yaml::String(text) => fraction(text),
        _ => None,
    }
}

fn node_in_yaml<'a>(root: &'a Yaml, path: &str) -> Option<&'a Yaml> {
    path.split('.')
        .try_fold(root, |node, step| match step.split_once('[') {
            None => match node {
                Yaml::Array(entries) => entries.get(step.parse::<usize>().ok()?.checked_sub(1)?),
                _ => member(node, step),
            },
            Some((key, selector)) => {
                let (name, value) = selector.strip_suffix(']')?.split_once('=')?;
                let mut matching = member(node, key)?
                    .as_vec()?
                    .iter()
                    .filter(|entry| member(entry, name).and_then(Yaml::as_str) == Some(value));
                let entry = matching.next()?;
                matching.next().is_none().then_some(entry)
            }
        })
}

fn member<'a>(node: &'a Yaml, key: &str) -> Option<&'a Yaml> {
    node.as_hash()?.get(&Yaml::String(key.to_owned()))
}

/// The member `value` of the object at `path` in `tokens.json`: keys separated by dots.
pub(crate) fn in_json<'a>(root: &'a serde_json::Value, path: &str) -> Option<&'a str> {
    path.split('.')
        .try_fold(root, |node, key| node.as_object()?.get(key))?
        .get("value")?
        .as_str()
}

/// The six digits of `#rrggbb`, in lower case.
pub(crate) fn colour(text: &str) -> Option<String> {
    let digits = text.strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| digits.to_ascii_lowercase())
}

/// The number of a radius such as `6px`, from 0 to 9999.
pub(crate) fn radius(text: &str) -> Option<f64> {
    let number = text.strip_suffix("px")?;
    let (whole, fraction) = number.split_once('.').unwrap_or((number, "0"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(fraction) {
        return None;
    }
    number.parse().ok().filter(|value| in_range(*value))
}

/// Whether a radius or a supplement value lies in the accepted range.
pub(crate) fn in_range(value: f64) -> bool {
    (0.0..=9999.0).contains(&value)
}

/// Vertical offset, blur and opacity of `0 <y>px <blur>px rgba(0,0,0,<alpha>)`.
pub(crate) fn shadow(text: &str) -> Option<Vec<f64>> {
    let (y, rest) = text.strip_prefix("0 ")?.split_once(' ')?;
    let (blur, colour) = rest.split_once(' ')?;
    let alpha = colour.strip_prefix("rgba(0,0,0,")?.strip_suffix(')')?;
    let alpha = fraction(alpha).filter(|alpha| *alpha <= 1.0)?;
    Some(vec![radius(y)?, radius(blur)?, alpha])
}

/// The seconds of a duration such as `100ms`.
pub(crate) fn duration(text: &str) -> Option<Vec<f64>> {
    fraction(text.strip_suffix("ms")?).map(|ms| vec![ms / 1000.0])
}

/// The number of a length such as `2px`.
pub(crate) fn length(text: &str) -> Option<Vec<f64>> {
    radius(text).map(|value| vec![value])
}

/// The four numbers of `cubic-bezier(x1, y1, x2, y2)`, each from 0 to 1.
pub(crate) fn curve(text: &str) -> Option<Vec<f64>> {
    let numbers = text.strip_prefix("cubic-bezier(")?.strip_suffix(')')?;
    let numbers: Vec<f64> = numbers
        .split(", ")
        .map(|number| fraction(number).filter(|value| *value <= 1.0))
        .collect::<Option<_>>()?;
    (numbers.len() == 4).then_some(numbers)
}

/// A number of the export: a decimal number, with `px` if it is a length.
pub(crate) fn number(text: &str) -> Option<f64> {
    fraction(text.strip_suffix("px").unwrap_or(text))
}

/// The opacity of the light edge `inset 0 1px 0 rgba(255,255,255,<alpha>)`; 0 for `none`.
pub(crate) fn rim(text: &str) -> Option<f64> {
    if text == "none" {
        return Some(0.0);
    }
    let alpha = text.strip_prefix("inset 0 1px 0 rgba(255,255,255,")?;
    fraction(alpha.strip_suffix(')')?).filter(|alpha| *alpha <= 1.0)
}

/// A decimal number without a sign or exponent, in the accepted range.
fn fraction(text: &str) -> Option<f64> {
    radius(&format!("{text}px"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const YAML: &str = "
scales: {orange: {light: ['#aaaaaa', '#bbbbbb']}}
semantic:
  - {role: Info, tint: '#111111'}
  - {role: Warning, tint: '#222222'}
  - {role: Twice, tint: '#333333'}
  - {role: Twice, tint: '#444444'}
number: 3
";

    fn yaml(path: &str) -> Option<String> {
        let documents = yaml_rust2::YamlLoader::load_from_str(YAML).unwrap();
        in_yaml(&documents[0], path).map(str::to_owned)
    }

    #[test]
    fn a_yaml_path_selects_by_key_by_number_and_by_member() {
        assert_eq!(yaml("scales.orange.light.1").as_deref(), Some("#aaaaaa"));
        assert_eq!(yaml("scales.orange.light.2").as_deref(), Some("#bbbbbb"));
        assert_eq!(
            yaml("semantic[role=Warning].tint").as_deref(),
            Some("#222222")
        );
    }

    #[test]
    fn a_yaml_path_without_exactly_one_text_value_selects_nothing() {
        for path in [
            "scales.orange.light.0",
            "scales.orange.light.3",
            "scales.orange",
            "scales.blue.light.1",
            "semantic[role=Danger].tint",
            "semantic[role=Twice].tint",
            "semantic[role=Info].solid",
            "scales[role=Info].tint",
            "number",
        ] {
            assert_eq!(yaml(path), None, "{path}");
        }
    }

    #[test]
    fn a_json_path_selects_the_member_value() {
        let json = serde_json::json!({"a": {"1": {"value": "x"}, "2": {"value": 3}, "3": "y"}});
        assert_eq!(in_json(&json, "a.1"), Some("x"));
        for path in ["a", "a.2", "a.3", "a.4", "b.1"] {
            assert_eq!(in_json(&json, path), None, "{path}");
        }
    }

    #[test]
    fn a_colour_has_six_digits_in_either_case() {
        assert_eq!(colour("#E05232").as_deref(), Some("e05232"));
        for text in ["e05232", "#e0523", "#e05232ff", "#e0523g", "", "#é0523"] {
            assert_eq!(colour(text), None, "{text}");
        }
    }

    #[test]
    fn a_radius_is_a_decimal_number_of_pixels_up_to_9999() {
        assert_eq!(radius("0px"), Some(0.0));
        assert_eq!(radius("6.5px"), Some(6.5));
        assert_eq!(radius("9999px"), Some(9999.0));
        for text in [
            "3", "px", "-1px", "+1px", "1e2px", ".5px", "5.px", "10000px", "9999.5px", "3 px",
            "3PX", "infpx", "1.2.3px",
        ] {
            assert_eq!(radius(text), None, "{text}");
        }
    }

    #[test]
    fn a_shadow_is_a_black_drop_shadow() {
        assert_eq!(
            shadow("0 4px 12px rgba(0,0,0,0.08)"),
            Some(vec![4.0, 12.0, 0.08])
        );
        for text in [
            "none",
            "0 4px rgba(0,0,0,0.08)",
            "1px 4px 12px rgba(0,0,0,0.08)",
            "0 4px 12px rgba(9,0,0,0.08)",
            "0 4px 12px rgba(0,0,0,1.5)",
        ] {
            assert_eq!(shadow(text), None, "{text}");
        }
    }

    #[test]
    fn a_duration_a_length_and_a_curve_have_their_css_form() {
        assert_eq!(length("2px"), Some(vec![2.0]));
        for text in ["2", "2em", "-2px"] {
            assert_eq!(length(text), None, "{text}");
        }
        assert_eq!(duration("100ms"), Some(vec![0.1]));
        assert_eq!(
            curve("cubic-bezier(0.33, 1, 0.68, 1)"),
            Some(vec![0.33, 1.0, 0.68, 1.0])
        );
        for text in ["100", "0.1s", "-1ms"] {
            assert_eq!(duration(text), None, "{text}");
        }
        for text in [
            "ease-out",
            "cubic-bezier(0, 0, 1)",
            "cubic-bezier(0, 2, 1, 1)",
        ] {
            assert_eq!(curve(text), None, "{text}");
        }
    }

    #[test]
    fn numbers_are_read_with_and_without_quotes_and_unit() {
        let yaml = "{a: 48, b: '1.15', c: 1.5, d: -1, e: x, f: [1]}";
        let yaml = yaml_rust2::YamlLoader::load_from_str(yaml).unwrap();
        let at = |path| number_in_yaml(&yaml[0], path);
        assert_eq!(["a", "b", "c"].map(at), [Some(48.0), Some(1.15), Some(1.5)]);
        assert_eq!(["d", "e", "f", "g"].map(at), [None; 4]);
        assert_eq!(number("48px"), Some(48.0));
        assert_eq!(number("1.15"), Some(1.15));
        assert_eq!(["px", "-1px", "1em", "1e3"].map(number), [None; 4]);
    }

    #[test]
    fn a_light_edge_is_read_as_its_opacity() {
        assert_eq!(rim("none"), Some(0.0));
        assert_eq!(rim("inset 0 1px 0 rgba(255,255,255,0.05)"), Some(0.05));
        for text in [
            "inset 0 1px 0 rgba(255,255,255,1.5)",
            "inset 0 2px 0 rgba(255,255,255,0.05)",
            "0 1px 0 rgba(255,255,255,0.05)",
        ] {
            assert_eq!(rim(text), None, "{text}");
        }
    }
}
