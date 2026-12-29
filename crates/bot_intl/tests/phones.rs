//! The telephone numbers in the data. A wrong one does harm, so a number may only be given if it is listed
//! here, with the page it was checked against on 2026-12-29.

/// Not telephone numbers, but in the same rules: compressions a minute, minutes under water, hours.
const AMOUNTS: [&str; 5] = ["100", "120", "20", "24", "10"];

fn check(files: &[&str], listed: &[&str]) {
    let numbers = rules::re::Re::new(r"\d(?:[\d \-]|[()] ?(?=\d)|\) ?)*\d");
    for file in files {
        for line in file.lines().filter(|l| l.starts_with("= ") || l.starts_with("+ ")) {
            for number in numbers.find_all(line) {
                let number = number.text();
                assert!(listed.contains(&number) || AMOUNTS.contains(&number), "{number} in {line}");
            }
        }
    }
    for number in listed {
        assert!(files.iter().any(|f| f.contains(number)), "{number} is listed but not used");
    }
}

/// <https://www.korea.kr/news/reporterView.do?newsId=148972268>,
/// <https://www.khan.co.kr/article/202511010800041>, <https://easybokji.com/hotline/>
#[test]
fn korean() {
    check(&[include_str!("../data/ko/safety.txt")], &["109", "112", "119", "1366", "1388", "1577-0199"]);
}

/// Spain: 112, 024 and 016. Mexico, from directories and not the official pages:
/// <https://www.mindove.org/ayuda-inmediata/>, <https://psicologiaymente.com/clinica/tipos-de-suicidio>
#[test]
fn spanish() {
    check(&[include_str!("../data/es/safety.txt")], &["112", "024", "016", "911", "800 911 2000"]);
}

/// <https://www.masecurite.interieur.gouv.fr/fr/fiches-pratiques/famille-et-aides-aux-victimes/numeros-utiles-nationaux>
#[test]
fn french() {
    check(&[include_str!("../data/fr/safety.txt")], &["15", "17", "18", "112", "114", "119", "3018", "3114", "3919"]);
}

/// <https://www.hilfetelefon.de/>, <https://www.betanet.de/notfall-und-beratungsnummern.html>
#[test]
fn german() {
    let listed =
        ["112", "110", "0800 1110111", "0800 1110222", "116 123", "116 016", "0800 123 9900", "142", "0800 222 555", "143"];
    check(&[include_str!("../data/de/safety.txt")], &listed);
}

/// <https://mentavita.app/blog/besplatnaya-psihologicheskaya-pomoshch>
#[test]
fn russian() {
    check(&[include_str!("../data/ru/safety.txt")], &["112", "8 (495) 989-50-50", "8-800-2000-122"]);
}

/// <https://www.sihtak.com/en/articles/emergency-numbers-arab-countries/>,
/// <https://sa.zain.com/ar/personal/emergency-number-in-saudi-arabia>
#[test]
fn arabic() {
    check(&[include_str!("../data/ar/safety.txt")], &["123", "122", "180", "997", "998", "999", "911"]);
}
