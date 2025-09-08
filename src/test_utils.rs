use chrono::NaiveDateTime;
pub fn validate_output(output: &str) {
    let mut lines = output.lines();
    // first line should be the header
    let header = lines.next().expect("output was empty");
    assert_eq!(header, "time, sample");

    for (i, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue; // skip trailing blank line
        }
        let parts: Vec<&str> = line.split(", ").collect();
        assert_eq!(
            parts.len(),
            2,
            "line {i} did not split into 2 parts: {line}"
        );

        // validate timestamp
        NaiveDateTime::parse_from_str(parts[0], "%Y-%m-%d %H:%M:%S")
            .expect("timestamp in line not in expected format");
        //println!("Parsed datetime: {dt}");

        // validate float
        parts[1].parse::<f64>().expect("value not a float");
        //println!("Parsed float: {value}");
    }
}
