use modsec::operators::{NumericOperator, StringOperator};
use std::io::{self, BufRead};

fn decode(hex: &str) -> Result<Vec<u8>, &'static str> {
    if !hex.len().is_multiple_of(2) {
        return Err("invalid_hex_length");
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| "invalid_hex"))
        .collect()
}

fn process_line(line: &str) -> String {
    let fields: Vec<_> = line.split('\t').collect();
    let result = (|| -> Result<bool, &'static str> {
        if fields.len() != 3 {
            return Err("adapter_field_count");
        }
        let input = decode(fields[1])?;
        let param = decode(fields[2])?;
        let value = match fields[0] {
            "beginsWith" => StringOperator::BeginsWith.evaluate(&input, &param),
            "contains" => StringOperator::Contains.evaluate(&input, &param),
            "endsWith" => StringOperator::EndsWith.evaluate(&input, &param),
            "within" => StringOperator::Within.evaluate(&input, &param),
            "streq" => StringOperator::Streq.evaluate(&input, &param),
            "eq" => NumericOperator::Eq.evaluate(&input, &param),
            "gt" => NumericOperator::Gt.evaluate(&input, &param),
            "ge" => NumericOperator::Ge.evaluate(&input, &param),
            "lt" => NumericOperator::Lt.evaluate(&input, &param),
            "le" => NumericOperator::Le.evaluate(&input, &param),
            "rx" => return Err("not_supported_regex_use_public_rule_api"),
            _ => return Err("not_supported_operator"),
        };
        Ok(value)
    })();
    match result {
        Ok(actual) => format!("observed\t{}", u8::from(actual)),
        Err(reason) => reason.to_owned(),
    }
}

fn main() {
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        println!("{}", process_line(&line));
    }
}

#[cfg(test)]
mod tests {
    use super::process_line;

    #[test]
    fn mismatch_kat_records_actual_false_not_expected_true() {
        assert_eq!(process_line("beginsWith\t474554\t504f5354"), "observed\t0");
    }

    #[test]
    fn missing_observation_kat_preserves_adapter_error() {
        assert_eq!(process_line("contains\t4z\t47"), "invalid_hex");
    }
}
