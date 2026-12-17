use modsec::{Transformation, UnicodeMap, apply_transformations, apply_transformations_with_map};

fn main() {
    let map = UnicodeMap::parse("1252\n1242:51 ff34:5a\n", 1252).unwrap();
    let inputs: &[&[u8]] = &[
        b"%u2363",
        b"%u1242+%uFF34+%u2363",
        b"%uFF41%uFF5A%uFF42%uFF59",
        b"%u2363%u1242%u2363",
        b"%u0041%U0062",
        b"Letters",
        b"",
        b"%u006",
        b"%u00G1",
    ];
    for mapped in [true, false] {
        for (index, input) in inputs.iter().enumerate() {
            let output = if mapped {
                apply_transformations_with_map(input, &[Transformation::UrlDecodeUni], &map)
            } else {
                apply_transformations(input, &[Transformation::UrlDecodeUni])
            };
            print!("{}:{index}:", if mapped { "map" } else { "default" });
            for byte in output.as_ref() {
                print!("{byte:02x}");
            }
            println!();
        }
    }
}
