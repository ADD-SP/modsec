use modsec::operators::{NumericOperator, StringOperator};
use std::io::{self, BufRead};

fn decode(hex: &str) -> Result<Vec<u8>, &'static str> {
    if !hex.len().is_multiple_of(2) {
        return Err("invalid_hex_length");
    }
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let high = (pair[0] as char).to_digit(16).ok_or("invalid_hex")?;
            let low = (pair[1] as char).to_digit(16).ok_or("invalid_hex")?;
            Ok(((high << 4) | low) as u8)
        })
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

    #[test]
    fn non_ascii_hex_is_an_adapter_error_not_a_panic() {
        assert_eq!(process_line("beginsWith\t💩\t00"), "invalid_hex");
    }
}
