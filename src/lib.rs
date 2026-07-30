use std::collections::HashMap;
use std::sync::LazyLock;

static CHAR_STORAGE: LazyLock<HashMap<i32, [i32; 4]>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    let data = [
        (65165, [65165, 65166, 65165, 65166]), (65167, [65167, 65168, 65169, 65170]),
        (64342, [64342, 64343, 64344, 64345]), (65173, [65173, 65174, 65175, 65176]),
        (65177, [65177, 65178, 65179, 65180]), (65181, [65181, 65182, 65183, 65184]),
        (64378, [64378, 64379, 64380, 64381]), (65185, [65185, 65186, 65187, 65188]),
        (65189, [65189, 65190, 65191, 65192]), (65193, [65193, 65194, 65193, 65194]),
        (65195, [65195, 65196, 65195, 65196]), (65197, [65197, 65198, 65197, 65198]),
        (65199, [65199, 65200, 65199, 65200]), (64394, [64394, 64395, 64394, 64395]),
        (65201, [65201, 65202, 65203, 65204]), (65205, [65205, 65206, 65207, 65208]),
        (65209, [65209, 65210, 65211, 65212]), (65213, [65213, 65214, 65215, 65216]),
        (65217, [65217, 65218, 65219, 65220]), (65221, [65221, 65222, 65223, 65224]),
        (65225, [65225, 65226, 65227, 65228]), (65229, [65229, 65230, 65231, 65232]),
        (65233, [65233, 65234, 65235, 65236]), (65237, [65237, 65238, 65239, 65240]),
        (64398, [64398, 64399, 64400, 64401]), (64402, [64402, 64403, 64404, 64405]),
        (65245, [65245, 65246, 65247, 65248]), (65249, [65249, 65250, 65251, 65252]),
        (65253, [65253, 65254, 65255, 65256]), (65261, [65261, 65262, 65261, 65262]),
        (65257, [65257, 65258, 65259, 65260]), (64508, [64508, 64509, 64510, 64511]),
        (65153, [65153, 65154, 65153, 65154]), (1575,  [1575,  65166, 65165, 65166]),
        (1576,  [1576,  65168, 65169, 65170]), (1662,  [1662,  64343, 64344, 64345]),
        (1578,  [1578,  65174, 65175, 65176]), (1579,  [1579,  65178, 65179, 65180]),
        (1580,  [1580,  65182, 65183, 65184]), (1670,  [1670,  64379, 64380, 64381]),
        (1581,  [1581,  65186, 65187, 65188]), (1582,  [1582,  65190, 65191, 65192]),
        (1583,  [1583,  65194, 65193, 65194]), (1584,  [1584,  65196, 65195, 65196]),
        (1585,  [1585,  65198, 65197, 65198]), (1586,  [1586,  65200, 65199, 65200]),
        (1688,  [1688,  64395, 64394, 64395]), (1587,  [1587,  65202, 65203, 65204]),
        (1588,  [1588,  65206, 65207, 65208]), (1589,  [1589,  65210, 65211, 65212]),
        (1590,  [1590,  65214, 65215, 65216]), (1591,  [1591,  65218, 65219, 65220]),
        (1592,  [1592,  65222, 65223, 65224]), (1593,  [1593,  65226, 65227, 65228]),
        (1594,  [1594,  65230, 65231, 65232]), (1601,  [1601,  65234, 65235, 65236]),
        (1602,  [1602,  65238, 65239, 65240]), (1705,  [1705,  64399, 64400, 64401]),
        (1711,  [1711,  64403, 64404, 64405]), (1604,  [1604,  65246, 65247, 65248]),
        (1605,  [1605,  65250, 65251, 65252]), (1606,  [1606,  65254, 65255, 65256]),
        (1608,  [1608,  65262, 65261, 65262]), (1607,  [1607,  65258, 65259, 65260]),
        (1740,  [1740,  64509, 64510, 64511]), (1570,  [1570,  65154, 65153, 65154]),
        (65265, [65265, 65266, 65267, 65268]), (65171, [65171, 65172, 65171, 65172]),
        (65263, [65263, 65264, 65263, 65264]), (65157, [65157, 65158, 65157, 65158]),
        (65155, [65155, 65156, 65155, 65156]), (65159, [65159, 65160, 65159, 65160]),
        (65241, [65241, 65242, 65243, 65244]), (65161, [65161, 65162, 65163, 65164]),
        (1610,  [65265, 65266, 65267, 65268]), (1577,  [65171, 65172, 65171, 65172]),
        (1609,  [65263, 65264, 65263, 65264]), (1572,  [65157, 65158, 65157, 65158]),
        (1571,  [65155, 65156, 65155, 65156]), (1573,  [65159, 65160, 65159, 65160]),
        (1603,  [65241, 65242, 65243, 65244]), (1574,  [65161, 65162, 65163, 65164]),
    ];
    for (k, v) in data {
        m.insert(k, v);
    }
    m
});

static BOOL_STORAGE: LazyLock<HashMap<i32, [i32; 2]>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    let data = [
        (65165, [0, 1]), (65167, [1, 1]), (64342, [1, 1]), (65173, [1, 1]),
        (65177, [1, 1]), (65181, [1, 1]), (64378, [1, 1]), (65185, [1, 1]),
        (65189, [1, 1]), (65193, [0, 1]), (65195, [0, 1]), (65197, [0, 1]),
        (65199, [0, 1]), (64394, [0, 1]), (65201, [1, 1]), (65205, [1, 1]),
        (65209, [1, 1]), (65213, [1, 1]), (65217, [1, 1]), (65221, [1, 1]),
        (65225, [1, 1]), (65229, [1, 1]), (65233, [1, 1]), (65237, [1, 1]),
        (64398, [1, 1]), (64402, [1, 1]), (65245, [1, 1]), (65249, [1, 1]),
        (65253, [1, 1]), (65261, [0, 1]), (65257, [1, 1]), (64508, [1, 1]),
        (65153, [0, 1]), (1575,  [0, 1]), (1576,  [1, 1]), (1662,  [1, 1]),
        (1578,  [1, 1]), (1579,  [1, 1]), (1580,  [1, 1]), (1670,  [1, 1]),
        (1581,  [1, 1]), (1582,  [1, 1]), (1583,  [0, 1]), (1584,  [0, 1]),
        (1585,  [0, 1]), (1586,  [0, 1]), (1688,  [0, 1]), (1587,  [1, 1]),
        (1588,  [1, 1]), (1589,  [1, 1]), (1590,  [1, 1]), (1591,  [1, 1]),
        (1592,  [1, 1]), (1593,  [1, 1]), (1594,  [1, 1]), (1601,  [1, 1]),
        (1602,  [1, 1]), (1705,  [1, 1]), (1711,  [1, 1]), (1604,  [1, 1]),
        (1605,  [1, 1]), (1606,  [1, 1]), (1608,  [0, 1]), (1607,  [1, 1]),
        (1740,  [1, 1]), (1570,  [0, 1]), (65265, [1, 1]), (65171, [0, 1]),
        (65263, [0, 1]), (65157, [0, 1]), (65155, [0, 1]), (65159, [0, 0]),
        (65241, [1, 1]), (65161, [1, 1]), (1610,  [1, 1]), (1577,  [0, 1]),
        (1609,  [0, 1]), (1572,  [0, 1]), (1571,  [0, 1]), (1573,  [0, 1]),
        (1603,  [1, 1]), (1574,  [1, 1]),
    ];
    for (k, v) in data {
        m.insert(k, v);
    }
    m
});

/// Checks if a character is within the Persian/Arabic Unicode blocks.
pub fn is_persian_char(ch: char) -> bool {
    let ch16 = ch as i32;
    (1536..=1791).contains(&ch16) || (65136..=65279).contains(&ch16)
}

/// Checks if a character is a digit (English, Persian, or Arabic).
pub fn is_digit_char(ch: char) -> bool {
    matches!(ch, '0'..='9' | '۰'..='۹' | '٠'..='٩')
}

fn map_char(prev: i32, curr: i32, next: i32) -> char {
    let pr = BOOL_STORAGE.get(&prev).map(|tmp| tmp[0]).unwrap_or(0);
    let ne = BOOL_STORAGE.get(&next).map(|tmp| tmp[1]).unwrap_or(0);

    if let Some(ctmp) = CHAR_STORAGE.get(&curr) {
        let index = (pr + (ne * 2)) as usize;
        char::from_u32(ctmp[index] as u32).unwrap_or('?')
    } else {
        char::from_u32(curr as u32).unwrap_or('?')
    }
}

/// Reshapes a single line of text for RTL rendering while preserving multi-digit numbers.
pub fn reshape_line(input: &str) -> String {
    let char_temp: Vec<char> = input.chars().collect();
    let mut list_t: Vec<char> = Vec::new();
    let mut list_f: Vec<char> = Vec::new();

    let mut i = 0;
    while i < char_temp.len() {
        let ch = char_temp[i];

        if is_persian_char(ch) && !is_digit_char(ch) {
            let prev = if i == 0 { 0 } else { char_temp[i - 1] as i32 };
            let curr = ch as i32;
            let next = if i == char_temp.len() - 1 { 0 } else { char_temp[i + 1] as i32 };

            let ch_t = map_char(prev, curr, next);

            list_t.reverse();
            list_f.extend(&list_t);
            list_f.push(ch_t);

            list_t.clear();
        } else {
            list_t.push(ch);
        }
        i += 1;
    }

    list_t.reverse();
    list_f.extend(&list_t);
    list_f.reverse();

    list_f.into_iter().collect()
}
/// Main API function. Takes a multi-line string and reshapes Persian characters while preserving English digits and blocks.
pub fn reshape(input: &str) -> String {
    let mut out_str = String::new();
    let mut lines = input.lines();
    let mut more = false;

    while let Some(line) = lines.next() {
        if more {
            out_str.push('\n');
        }
        out_str.push_str(&reshape_line(line));
        more = true;
    }

    out_str
}

pub fn to_persian_digits(input: &str) -> String {
    input
        .chars()
        .map(|ch| match ch {
            '0' => '۰',
            '1' => '۱',
            '2' => '۲',
            '3' => '۳',
            '4' => '۴',
            '5' => '۵',
            '6' => '۶',
            '7' => '۷',
            '8' => '۸',
            '9' => '۹',
            _ => ch,
        })
        .collect()
}

pub fn to_english_digits(input: &str) -> String {
    input
        .chars()
        .map(|ch| match ch {
            '۰' | '٠' => '0',
            '۱' | '١' => '1',
            '۲' | '٢' => '2',
            '۳' | '٣' => '3',
            '۴' | '٤' => '4',
            '۵' | '٥' => '5',
            '۶' | '٦' => '6',
            '۷' | '٧' => '7',
            '۸' | '٨' => '8',
            '۹' | '٩' => '9',
            _ => ch,
        })
        .collect()
}

pub trait PersianReshapeExt {
    fn reshape_fa(&self) -> String;
    fn to_fa_digits(&self) -> String;
    fn to_en_digits(&self) -> String;
}

impl PersianReshapeExt for str {
    fn reshape_fa(&self) -> String {
        reshape(self)
    }

    fn to_fa_digits(&self) -> String {
        to_persian_digits(self)
    }

    fn to_en_digits(&self) -> String {
        to_english_digits(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_shaping() {
        let input = "درود";
        let output = reshape(input);
        assert!(!output.is_empty());
    }

    #[test]
    fn test_preserves_english_numbers() {
        let input = "درود 123";
        let output = reshape(input);
        assert!(output.contains("123"));
    }

    #[test]
    fn test_preserves_persian_numbers() {
        let input = "کد ۱۲۳۴۵ است";
        let output = reshape(input);
        assert!(output.contains("۱۲۳۴۵"));
    }

    #[test]
    fn test_digit_conversions() {
        let en_text = "شماره: 1234567890";
        let fa_text = "شماره: ۱۲۳۴۵۶۷۸۹۰";

        assert_eq!(en_text.to_fa_digits(), fa_text);

        assert_eq!(fa_text.to_en_digits(), en_text);
    }

    #[test]
    fn test_parsing_after_conversion() {
        let fa_num = "۱۲۳۴";
        let parsed: Result<i32, _> = fa_num.to_en_digits().parse();
        assert_eq!(parsed, Ok(1234));
    }
}