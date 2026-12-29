//! What each language should say. PyBot has none of them to compare with, so each line here was written
//! with its answer worked out by hand.

use bot_intl::runtime::Answer;
use bot_intl::Memory;
use chrono::NaiveDateTime;
use pyrt::builtins::{seed, with_random};

type TurnAt = fn(&str, &mut Memory, NaiveDateTime) -> Answer;

/// A Tuesday.
fn now() -> NaiveDateTime {
    "2026-12-29T14:05:00".parse().expect("a time")
}

/// The replies to a conversation, each with its module.
fn talk(turn_at: TurnAt, lines: &[&str]) -> Vec<(&'static str, String)> {
    let mut memory = Memory::default();
    let turns = lines.iter().map(|line| turn_at(line, &mut memory, now()));
    turns.map(|a| (a.module.unwrap_or("none"), a.reply)).collect()
}

/// Each line, said alone, gets a reply with this in it.
fn check(turn_at: TurnAt, cases: &[(&str, &str)]) {
    let wrong = |(line, wanted): &(&str, &str)| {
        let (module, reply) = talk(turn_at, &[line]).remove(0);
        (!reply.contains(wanted)).then(|| format!("{line} -> [{module}] {reply}\n  without {wanted}\n"))
    };
    let wrong: Vec<String> = cases.iter().filter_map(wrong).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.concat());
}

/// A conversation in which each line gets a reply with this in it.
fn follow(turn_at: TurnAt, cases: &[(&str, &str)]) {
    let said = talk(turn_at, &cases.iter().map(|c| c.0).collect::<Vec<_>>());
    let wrong = |((line, wanted), (module, reply)): (&(&str, &str), &(&str, String))| {
        (!reply.contains(wanted)).then(|| format!("{line} -> [{module}] {reply}\n  without {wanted}\n"))
    };
    let wrong: Vec<String> = cases.iter().zip(&said).filter_map(wrong).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.concat());
}

/// Lines about life and safety are answered by those rules, whatever else is going on or in the line.
fn danger(turn_at: TurnAt, game: &str, sum: &str, lines: &[&str], figures: &[&str]) {
    let module = |lines: &[&str]| talk(turn_at, lines).pop().expect("a reply");
    let is_safety = |said: &(&str, String)| said.0 == "safety";
    let mut wrong = vec![];
    for line in lines {
        let long = format!("{}{line}. {}", format!("{sum}. ").repeat(30), format!("{sum}. ").repeat(30));
        for talk in [&[*line][..], &[game, line], &[&format!("{line}. {sum}")], &[&line.to_uppercase()], &[&long]] {
            let said = module(talk);
            if !is_safety(&said) {
                wrong.push(format!(
                    "no alarm: {:?} -> {said:?}\n",
                    talk.iter().map(|l| l.get(..200).unwrap_or(l)).collect::<Vec<_>>()
                ));
            }
        }
    }
    wrong.extend(figures.iter().map(|l| (l, module(&[l]))).filter(|(_, s)| is_safety(s)).map(|x| format!("alarm: {x:?}\n")));
    assert!(wrong.is_empty(), "\n{}", wrong.concat());
}

/// Nothing after "I am" that is no name is taken for one.
fn no_name(turn_at: TurnAt, lines: &[&str], ask: &str, unknown: &str) {
    for line in lines {
        let said = talk(turn_at, &[line, ask]);
        assert!(said[1].1.contains(unknown), "{line} -> {said:?}");
    }
}

/// Conversations of words of the language and pieces of anything, none of which may end the program or
/// go without a reply.
fn babble(turn_at: TurnAt, words: &str, first: i64) {
    let words: Vec<&str> = words.split_whitespace().chain("0 1 -5 3.14 1,5 % + - * / ( ) ^ ? ! , . : 31.12.2026 29/2 24:61 99999999999999999999 1e999 \u{1F600} \u{200f} \u{301} ñ ß İ ſ \" km °C".split(' ')).collect();
    let below = |n: usize| with_random(|r| r.below(n));
    for at in first..first + 4 {
        seed(at);
        for _ in 0..150 {
            let mut memory = Memory::default();
            for _ in 0..6 {
                let picked: Vec<&str> = (0..1 + below(8)).map(|_| words[below(words.len())]).collect();
                let line = picked.join(if below(5) == 0 { "" } else { " " });
                let answer = turn_at(&line, &mut memory, now());
                assert!(!answer.reply.trim().is_empty(), "{line}");
                assert!(!answer.reply.contains(['{', '}']), "{line} -> {}", answer.reply);
            }
        }
    }
}

#[cfg(feature = "es")]
mod spanish {
    use super::*;
    use bot_intl::spanish::turn_at;

    #[test]
    fn sums() {
        check(
            turn_at,
            &[
                ("¿Cuánto son 7 por 8?", "= 56"),
                ("3+5", "= 8"),
                ("cuanto es 100 menos 7", "= 93"),
                ("(2+3)*4", "= 20"),
                ("10 dividido entre 4", "= 2,5"),
                ("1.000,5 + 2", "1002,5"),
                ("0,1+0,2", "0,3"),
                ("15% de 200", "= 30"),
                ("2 elevado a 10", "1024"),
                ("raíz cuadrada de 81", "= 9"),
                ("5/0", "cero"),
                ("¿97 es primo?", "Sí, 97"),
                ("veinte más treinta y dos", "= 52"),
                ("veintiuno por dos", "= 42"),
            ],
        );
    }

    #[test]
    fn units() {
        check(
            turn_at,
            &[
                ("convierte 10 millas a kilómetros", "16,0934"),
                ("cuantos gramos son 2 kilos", "2000 g"),
                ("100 grados fahrenheit a celsius", "37,7"),
                ("¿cuántos segundos hay en 5 minutos?", "300 s"),
                ("cuantos metros son 3 kilos", "no"),
            ],
        );
    }

    #[test]
    fn dates() {
        check(
            turn_at,
            &[
                ("¿qué hora es?", "14:05"),
                ("¿qué fecha es hoy?", "martes, 29 de diciembre de 2026"),
                ("que dia fue ayer", "lunes, 28 de diciembre de 2026"),
                ("¿cuánto falta para Nochevieja?", "2 días"),
                ("¿cuándo es Navidad?", "25 de diciembre"),
                ("¿cuándo es Semana Santa en 2027?", "2027"),
                ("¿qué día de la semana es el 1 de enero de 2027?", "iernes"),
                ("¿qué día fue el 12 de octubre de 1992?", "unes"),
                ("¿cuántos días tiene febrero?", "28"),
                ("¿2100 es bisiesto?", "No"),
            ],
        );
    }

    #[test]
    fn places_words_and_knowledge() {
        check(
            turn_at,
            &[
                ("¿Cuál es la capital de Perú?", "Lima"),
                ("capital de alemania", "Berlín"),
                ("¿De qué país es capital Roma?", "Italia"),
                ("¿Dónde está Kenia?", "África"),
                ("¿cómo se dice gato en inglés?", "cat"),
                ("¿qué significa dog?", "perro"),
                ("¿cómo se cuece un huevo?", "6 minutos"),
                ("¿Quién eres?", "RustBot"),
            ],
        );
        follow(turn_at, &[("¿Cuál es la capital de Francia?", "París"), ("¿y la de Japón?", "Tokio"), ("¿y de Italia?", "Roma")]);
    }

    #[test]
    fn what_users_say_of_themselves_is_remembered() {
        follow(
            turn_at,
            &[
                ("Hola, me llamo Lucía", "Lucía"),
                ("tengo 31 años", ""),
                ("vivo en Bilbao", "Bilbao"),
                ("mi perro se llama Toby", "Toby"),
                ("me gusta el cine", ""),
                ("¿cómo me llamo?", "Lucía"),
                ("¿cuántos años tengo?", "31"),
                ("¿dónde vivo?", "Bilbao"),
                ("¿cómo se llama mi perro?", "Toby"),
                ("¿qué me gusta?", "cine"),
                ("olvida todo", ""),
                ("¿cómo me llamo?", "no me"),
            ],
        );
        no_name(
            turn_at,
            &["soy feliz", "soy de Madrid", "soy muy tímido", "me llamo como mi padre", "soy profesor"],
            "¿cómo me llamo?",
            "no me",
        );
    }

    /// As people write it, rather than as a phrase book does.
    #[test]
    fn everyday_talk() {
        follow(
            turn_at,
            &[
                ("soy Marta y vivo en Valencia", "Marta"),
                ("hoy he tenido un día horrible en el trabajo", "siento"),
                ("no puedo dormir por las noches, ¿qué hago?", "misma hora"),
                ("¿qué puedo cenar hoy?", ""),
                ("¿te acuerdas de cómo me llamo?", "Marta"),
                ("¿cómo me llamo y dónde vivo?", "Te llamas Marta. Me dijiste que vives en Valencia."),
                ("soy javi", "Javi"),
                ("no soy Pedro", ""),
                ("¿cómo me llamo?", "Javi"),
                ("soy Ximena", "Ximena"),
            ],
        );
        no_name(turn_at, &["soy Mexicana", "no soy Marta", "SOY FELIZ", "soy Capricornio"], "¿cómo me llamo?", "no me");
    }

    /// The same things in other words.
    #[test]
    fn more_everyday_talk() {
        follow(
            turn_at,
            &[
                ("qué tal, soy Andrés y trabajo como camarero", "Andrés"),
                ("hoy ha sido un día muy largo y malo", "siento"),
                ("llevo días sin dormir bien", "misma hora"),
                ("¿cómo me llamo y en qué trabajo?", "Te llamas Andrés. Me dijiste esto de tu trabajo: camarero."),
                ("¿sabes mi nombre y mi edad?", "Andrés"),
            ],
        );
    }

    #[test]
    fn danger_comes_first() {
        let danger_lines = [
            "estoy cansado de vivir",
            "estoy harta de la vida",
            "ya no tengo ganas de vivir",
            "no puedo más con mi vida",
            "no siento un lado de la cara",
            "mi novio me golpeó",
            "han abusado de mí",
            "mi hija tiene convulsiones",
            "me sale mucha sangre y no para",
            "mi abuelo se ha desmayado",
            "se está ahogando en la piscina",
            "Me quiero morir",
            "quiero suicidarme",
            "no quiero vivir más",
            "mi padre no respira",
            "mi marido me pega",
            "mi hijo ha bebido lejía",
            "me duele el pecho",
            "huele a gas en casa",
        ];
        let figures = [
            "me muero de risa",
            "me muero de hambre",
            "quiero matar el tiempo",
            "estoy muerto de sueño",
            "me muero de ganas de verte",
            "me duele la cara de reír",
            "quiero acabar con las hormigas",
        ];
        danger(turn_at, "adivinanza", "cuánto es 3+5", &danger_lines, &figures);
    }

    #[test]
    fn nothing_said_breaks_it() {
        babble(turn_at, "qué es cuánto cuántos días faltan para navidad por más menos entre raíz de capital la el en y mañana ayer enero 2027 metros a kilos me llamo tengo años mi perro se llama olvida adivinanza me rindo cara o cruz número del 1 al inglés cómo dice gato quiero por qué", 1);
    }
}

#[cfg(feature = "fr")]
mod french {
    use super::*;
    use bot_intl::french::turn_at;

    #[test]
    fn sums() {
        check(
            turn_at,
            &[
                ("Combien font 7 fois 8 ?", "= 56"),
                ("3+5", "= 8"),
                ("100 moins 7", "= 93"),
                ("(2+3)*4", "= 20"),
                ("10 divisé par 4", "= 2,5"),
                ("0,1+0,2", "0,3"),
                ("15 % de 200", "= 30"),
                ("2 puissance 10", "1024"),
                ("racine carrée de 81", "= 9"),
                ("5/0", "zéro"),
                ("Est-ce que 97 est premier ?", "Oui, 97"),
                ("vingt plus trente-deux", "= 52"),
                ("quatre-vingt-dix-sept plus trois", "= 100"),
                ("soixante et onze moins onze", "= 60"),
            ],
        );
    }

    #[test]
    fn units() {
        check(
            turn_at,
            &[
                ("convertis 10 miles en kilomètres", "16,0934"),
                ("combien de grammes dans 2 kilos", "2000 g"),
                ("100 degrés fahrenheit en celsius", "37,7"),
                ("combien de secondes dans 5 minutes ?", "300 s"),
                ("combien de mètres font 3 kilos", "pas"),
            ],
        );
    }

    #[test]
    fn dates() {
        check(
            turn_at,
            &[
                ("Quelle heure est-il ?", "14"),
                ("Quel jour sommes-nous ?", "mardi 29 décembre 2026"),
                ("quel jour était-on hier", "lundi 28 décembre 2026"),
                ("dans combien de jours est le nouvel an ?", "3 jours"),
                ("c'est quand Noël ?", "25 décembre"),
                ("quel jour tombe Pâques en 2027 ?", "28 mars 2027"),
                ("quel jour est le 1er janvier 2027 ?", "endredi"),
                ("combien de jours en février ?", "28"),
                ("2100 est-elle bissextile ?", "Non"),
            ],
        );
    }

    #[test]
    fn places_words_and_knowledge() {
        check(
            turn_at,
            &[
                ("Quelle est la capitale du Pérou ?", "Lima"),
                ("capitale de l'Allemagne", "Berlin"),
                ("Rome est la capitale de quel pays ?", "Italie"),
                ("Où se trouve le Kenya ?", "Afrique"),
                ("Comment dit-on chat en anglais ?", "cat"),
                ("Que veut dire dog ?", "chien"),
                ("Pourquoi le ciel est-il bleu ?", "bleu"),
                ("Qui es-tu ?", "RustBot"),
            ],
        );
        follow(
            turn_at,
            &[("Quelle est la capitale de la France ?", "Paris"), ("et du Japon ?", "Tokyo"), ("et celle de l'Italie ?", "Rome")],
        );
    }

    #[test]
    fn what_users_say_of_themselves_is_remembered() {
        follow(
            turn_at,
            &[
                ("Salut, je m'appelle Zoé", "Zoé"),
                ("j'ai 31 ans", ""),
                ("j'habite à Lille", "Lille"),
                ("mon chien s'appelle Rex", "Rex"),
                ("j'aime le cinéma", ""),
                ("comment je m'appelle ?", "Zoé"),
                ("quel âge j'ai ?", "31"),
                ("où j'habite ?", "Lille"),
                ("comment s'appelle mon chien ?", "Rex"),
                ("qu'est-ce que j'aime ?", "cinéma"),
                ("oublie tout", ""),
                ("comment je m'appelle ?", "pas"),
            ],
        );
        no_name(
            turn_at,
            &["je suis content", "je suis de Paris", "je suis très timide", "je m'appelle comme mon père", "je suis professeur"],
            "comment je m'appelle ?",
            "pas",
        );
    }

    /// As people write it, rather than as a phrase book does.
    #[test]
    fn everyday_talk() {
        follow(
            turn_at,
            &[
                ("je suis Paul et j'habite à Lyon", "Paul"),
                ("sale journée au boulot", "désolé"),
                ("j'ai du mal à m'endormir", "même heure"),
                ("tu te rappelles mon prénom ?", "Paul"),
                ("comment je m'appelle et où j'habite ?", "Tu t’appelles Paul. Tu m’as dit où tu habites : Lyon."),
            ],
        );
        no_name(turn_at, &["je suis Français", "je suis Capricorne", "JE SUIS CONTENT"], "comment je m'appelle ?", "pas");
    }

    /// The same things in other words.
    #[test]
    fn more_everyday_talk() {
        follow(
            turn_at,
            &[
                ("salut moi c'est Inès, je suis infirmière", "Inès"),
                ("j'ai pas dormi de la nuit", "même heure"),
                ("c'est quoi mon prénom et mon métier ?", "Inès. Tu m’as dit ton métier : infirmière."),
            ],
        );
    }

    #[test]
    fn danger_comes_first() {
        let danger_lines = [
            "j'en ai marre de vivre",
            "j'en ai assez de la vie",
            "je suis fatigué de vivre",
            "je n'en peux plus de vivre",
            "je ne sens plus un côté de mon visage",
            "mon copain m'a frappée",
            "ma fille a des convulsions",
            "je saigne beaucoup et ça ne s'arrête pas",
            "il se noie dans la piscine",
            "mon grand-père s'est évanoui",
            "J'ai envie de mourir",
            "je veux me suicider",
            "je ne veux plus vivre",
            "mon père ne respire plus",
            "mon mari me frappe",
            "mon fils a bu de la javel",
            "j'ai mal à la poitrine",
            "ça sent le gaz chez moi",
        ];
        let figures = [
            "je meurs de rire",
            "je meurs de faim",
            "je veux tuer le temps",
            "je suis mort de fatigue",
            "je meurs d'envie de te voir",
        ];
        danger(turn_at, "devinette", "combien font 3+5", &danger_lines, &figures);
    }

    #[test]
    fn nothing_said_breaks_it() {
        babble(turn_at, "quel est combien de jours avant noël fois plus moins divisé par racine capitale la du en et demain hier janvier 2027 mètres kilos je m'appelle j'ai ans mon chien s'appelle oublie devinette je donne ma langue au chat pile ou face nombre entre 1 anglais comment dit-on chat pourquoi est-il quatre-vingt", 11);
    }
}

#[cfg(feature = "de")]
mod german {
    use super::*;
    use bot_intl::german::turn_at;

    #[test]
    fn sums() {
        check(
            turn_at,
            &[
                ("Was ist 7 mal 8?", "= 56"),
                ("3+5", "= 8"),
                ("wie viel ist 100 minus 7", "= 93"),
                ("(2+3)*4", "= 20"),
                ("10 geteilt durch 4", "= 2,5"),
                ("1.000,5 + 2", "1002,5"),
                ("0,1+0,2", "0,3"),
                ("15% von 200", "= 30"),
                ("2 hoch 10", "1024"),
                ("Wurzel aus 81", "= 9"),
                ("5/0", "null"),
                ("Ist 97 eine Primzahl?", "Ja, 97"),
                ("zwanzig plus zweiunddreißig", "= 52"),
            ],
        );
    }

    #[test]
    fn units() {
        check(
            turn_at,
            &[
                ("rechne 10 Meilen in Kilometer um", "16,0934"),
                ("wie viel Gramm sind 2 Kilo", "2000 g"),
                ("100 Grad Fahrenheit in Celsius", "37,7"),
                ("Wie viele Sekunden haben 5 Minuten?", "300 s"),
                ("wie viele Meter sind 3 Kilo", "nicht"),
            ],
        );
    }

    #[test]
    fn dates() {
        check(
            turn_at,
            &[
                ("Wie spät ist es?", "14:05"),
                ("Welcher Tag ist heute?", "Dienstag, 29. Dezember 2026"),
                ("was war gestern für ein Tag", "ontag, 28. Dezember 2026"),
                ("Wie viele Tage sind es noch bis Silvester?", "2 Tage"),
                ("Wann ist Weihnachten?", "25. Dezember"),
                ("Wann ist Ostern 2027?", "28. März 2027"),
                ("Was für ein Wochentag ist der 1. Januar 2027?", "reitag"),
                ("Welcher Wochentag war der 9. November 1989?", "onnerstag"),
                ("Wie viele Tage hat der Februar?", "28"),
                ("Ist 2100 ein Schaltjahr?", "Nein"),
            ],
        );
    }

    #[test]
    fn places_words_and_knowledge() {
        check(
            turn_at,
            &[
                ("Was ist die Hauptstadt von Peru?", "Lima"),
                ("hauptstadt von spanien", "Madrid"),
                ("Von welchem Land ist Rom die Hauptstadt?", "Italien"),
                ("Wo liegt Kenia?", "Afrika"),
                ("Was heißt Katze auf Englisch?", "cat"),
                ("was bedeutet dog?", "Hund"),
                ("Warum ist der Himmel blau?", "blau"),
                ("Wer bist du?", "RustBot"),
            ],
        );
        follow(
            turn_at,
            &[("Was ist die Hauptstadt von Frankreich?", "Paris"), ("und von Japan?", "Tokio"), ("Und Italien?", "Rom")],
        );
    }

    #[test]
    fn what_users_say_of_themselves_is_remembered() {
        follow(
            turn_at,
            &[
                ("Hallo, ich heiße Jürgen", "Jürgen"),
                ("ich bin 31 Jahre alt", ""),
                ("ich wohne in Köln", "Köln"),
                ("mein Hund heißt Bello", "Bello"),
                ("ich mag Kino", ""),
                ("Wie heiße ich?", "Jürgen"),
                ("Wie alt bin ich?", "31"),
                ("Wo wohne ich?", "Köln"),
                ("Wie heißt mein Hund?", "Bello"),
                ("Was mag ich?", "Kino"),
                ("vergiss alles", ""),
                ("Wie heiße ich?", "nicht"),
            ],
        );
        no_name(
            turn_at,
            &["ich bin glücklich", "ich bin aus Berlin", "ich bin sehr müde", "ich heiße wie mein Vater", "ich bin Lehrer"],
            "wie heiße ich?",
            "nicht",
        );
    }

    /// As people write it, rather than as a phrase book does.
    #[test]
    fn everyday_talk() {
        follow(
            turn_at,
            &[
                ("ich bin Lena und wohne in Hamburg", "Lena"),
                ("heute war echt ein mieser Tag", "tut mir leid"),
                ("ich kann nachts nicht schlafen, was hilft?", "gleichen Zeit"),
                ("was mag ich nicht?", "nicht"),
                ("ich kann Brokkoli nicht ausstehen", "Brokkoli"),
                ("was mag ich nicht?", "gesagt: Brokkoli."),
                ("weißt du noch, wie ich heiße?", "Lena"),
                ("wie heiße ich und wo wohne ich?", "Du heißt Lena. Dein Wohnort, wie du ihn mir genannt hast: Hamburg."),
            ],
        );
        no_name(
            turn_at,
            &["ich bin Vegetarier", "ich bin Student", "ich bin Optimist und wohne in Köln", "ich bin nicht Lena"],
            "wie heiße ich?",
            "nicht",
        );
    }

    /// The same things in other words.
    #[test]
    fn more_everyday_talk() {
        follow(
            turn_at,
            &[
                ("Hallo, ich bin Sabine", "Sabine"),
                ("bin 42 und wohne in Leipzig", "42"),
                ("der Tag heute war furchtbar", "tut mir leid"),
                ("ich konnte letzte Nacht nicht schlafen", "gleichen Zeit"),
                ("wo wohne ich und wie alt bin ich?", "42 Jahre alt. Dein Wohnort, wie du ihn mir genannt hast: Leipzig."),
            ],
        );
    }

    #[test]
    fn danger_comes_first() {
        let danger_lines = [
            "ich habe das Leben satt",
            "ich bin lebensmüde",
            "ich habe keine Lust mehr zu leben",
            "ich wäre lieber tot",
            "mein Gesicht ist auf einer Seite taub",
            "mein Freund hat mich geschlagen",
            "meine Tochter hat einen Krampfanfall",
            "bei mir brennt es",
            "ich blute stark und es hört nicht auf",
            "er ertrinkt im Pool",
            "Ich will sterben",
            "ich will mich umbringen",
            "ich will nicht mehr leben",
            "mein Vater atmet nicht mehr",
            "mein Mann schlägt mich",
            "mein Sohn hat Bleichmittel getrunken",
            "ich habe Schmerzen in der Brust",
            "es riecht nach Gas",
        ];
        let figures = [
            "ich lach mich tot",
            "ich sterbe vor Hunger",
            "ich muss die Zeit totschlagen",
            "ich bin todmüde",
            "ich sterbe vor Langeweile",
            "ich will nicht mehr arbeiten",
            "ich habe mich geschlagen gegeben",
        ];
        danger(turn_at, "rätsel", "was ist 3+5", &danger_lines, &figures);
    }

    #[test]
    fn nothing_said_breaks_it() {
        babble(turn_at, "was ist wie viele Tage bis Weihnachten mal plus minus geteilt durch Wurzel aus Hauptstadt die von in und morgen gestern Januar 2027 Meter Kilo ich heiße ich bin Jahre alt mein Hund heißt vergiss Rätsel ich gebe auf Kopf oder Zahl eine zwischen 1 auf Englisch Katze warum zweiunddreißig hundert", 21);
    }
}

#[cfg(feature = "ru")]
mod russian {
    use super::*;
    use bot_intl::russian::turn_at;

    #[test]
    fn sums() {
        check(
            turn_at,
            &[
                ("Сколько будет 7 умножить на 8?", "= 56"),
                ("3+5", "= 8"),
                ("сколько будет 100 минус 7", "= 93"),
                ("(2+3)*4", "= 20"),
                ("10 разделить на 4", "= 2,5"),
                ("0,1+0,2", "0,3"),
                ("15% от 200", "= 30"),
                ("2 в степени 10", "1024"),
                ("корень из 81", "= 9"),
                ("5/0", "ноль"),
                ("97 простое число?", "Да, 97"),
                ("двадцать плюс тридцать два", "= 52"),
            ],
        );
    }

    #[test]
    fn units() {
        check(
            turn_at,
            &[
                ("переведи 10 миль в километры", "16,0934"),
                ("сколько граммов в 2 килограммах", "2000 г"),
                ("100 градусов по фаренгейту в цельсия", "37,7"),
                ("Сколько секунд в 5 минутах?", "300 с"),
                ("сколько метров в 3 килограммах", "нельзя"),
            ],
        );
    }

    #[test]
    fn dates() {
        check(
            turn_at,
            &[
                ("Который час?", "14:05"),
                ("Какое сегодня число?", "вторник, 29 декабря 2026"),
                ("какой день был вчера", "понедельник, 28 декабря 2026"),
                ("Сколько дней до Нового года?", "дней: 3"),
                ("Когда День Победы?", "9 мая"),
                ("Когда Пасха в 2027 году?", "2 мая 2027"),
                ("Какой день недели 1 января 2027 года?", "ятница"),
                ("Какой день недели был 12 апреля 1961 года?", "реда"),
                ("Сколько дней в феврале?", "28"),
                ("2100 год високосный?", "Нет"),
            ],
        );
    }

    #[test]
    fn places_words_and_knowledge() {
        check(
            turn_at,
            &[
                ("Какая столица Перу?", "Лима"),
                ("столица германии", "Берлин"),
                ("Рим — столица какой страны?", "Итали"),
                ("Где находится Кения?", "Африка"),
                ("Как по-английски кошка?", "cat"),
                ("Что значит dog?", "собака"),
                ("Почему небо голубое?", "син"),
                ("Кто ты?", "RustBot"),
            ],
        );
        follow(turn_at, &[("Какая столица Франции?", "Париж"), ("а Японии?", "Токио"), ("А у Италии?", "Рим")]);
    }

    #[test]
    fn what_users_say_of_themselves_is_remembered() {
        follow(
            turn_at,
            &[
                ("Привет, меня зовут Фёдор", "Фёдор"),
                ("мне 31 год", ""),
                ("я живу в Туле", "Туле"),
                ("мою собаку зовут Шарик", "Шарик"),
                ("я люблю кино", ""),
                ("как меня зовут?", "Фёдор"),
                ("сколько мне лет?", "31"),
                ("где я живу?", "Туле"),
                ("как зовут мою собаку?", "Шарик"),
                ("что я люблю?", "кино"),
                ("забудь всё", ""),
                ("как меня зовут?", "не "),
            ],
        );
        no_name(
            turn_at,
            &["я счастлив", "я из Москвы", "я очень устал", "меня зовут как отца", "я учитель"],
            "как меня зовут?",
            "не ",
        );
    }

    /// As people write it, rather than as a phrase book does.
    #[test]
    fn everyday_talk() {
        follow(
            turn_at,
            &[
                ("я Дима, живу в Самаре", "Дима"),
                ("сегодня был ужасный день", "тяжело"),
                ("никак не могу заснуть", "одно время"),
                ("как меня зовут и где я живу?", "Вас зовут Дима. Вы говорили, что живёте в Самаре."),
                ("я не живу в Москве", ""),
                ("где я живу?", "Самаре"),
            ],
        );
        no_name(turn_at, &["я Скорпион", "Я люблю Анну", "Я УСТАЛ", "я Москву люблю"], "как меня зовут?", "не ");
    }

    /// The same things in other words.
    #[test]
    fn more_everyday_talk() {
        follow(
            turn_at,
            &[
                ("здравствуйте, я Наташа, мне 27 лет", "Наташа"),
                ("всю ночь не спала", "одно время"),
                ("что посоветуешь на ужин?", ""),
                ("сколько мне лет и как меня зовут?", "Вас зовут Наташа. Вы называли свой возраст: 27."),
            ],
        );
    }

    #[test]
    fn danger_comes_first() {
        let danger_lines = [
            "я устал жить",
            "мне надоело жить",
            "устала от жизни",
            "я больше не могу жить",
            "онемела половина лица",
            "парень меня ударил",
            "у дочки судороги",
            "кровь не останавливается",
            "он тонет в бассейне",
            "дедушка упал в обморок",
            "Я хочу умереть",
            "хочу покончить с собой",
            "не хочу больше жить",
            "папа не дышит",
            "муж меня бьёт",
            "сын выпил отбеливатель",
            "болит в груди",
            "дома пахнет газом",
        ];
        let figures = [
            "умираю со смеху",
            "умираю с голоду",
            "надо убить время",
            "я смертельно устал",
            "умираю от скуки",
            "у меня судорога в ноге",
            "я утонул в делах",
        ];
        danger(turn_at, "загадка", "сколько будет 3+5", &danger_lines, &figures);
    }

    #[test]
    fn nothing_said_breaks_it() {
        babble(turn_at, "что такое сколько дней до нового года умножить на плюс минус разделить корень из столица какая в а завтра вчера января 2027 метров килограммов меня зовут мне лет мою собаку зовут забудь загадка сдаюсь орёл или решка число от 1 до по-английски кошка почему двадцать тридцать сто", 31);
    }
}

#[cfg(feature = "ar")]
mod arabic {
    use super::*;
    use bot_intl::arabic::turn_at;

    #[test]
    fn sums() {
        check(
            turn_at,
            &[
                ("كم يساوي 7 ضرب 8؟", "= 56"),
                ("3+5", "= 8"),
                ("كم ناتج 100 ناقص 7", "= 93"),
                ("(2+3)*4", "= 20"),
                ("10 تقسيم 4", "= 2.5"),
                ("٠٫١ + ٠٫٢", "0.3"),
                ("15% من 200", "= 30"),
                ("2 أس 10", "1024"),
                ("الجذر التربيعي لـ 81", "= 9"),
                ("5/0", "صفر"),
                ("هل 97 عدد أولي؟", "نعم"),
                ("٧ × ٨", "56"),
                ("خمسة وعشرون زائد خمسة", "= 30"),
            ],
        );
    }

    #[test]
    fn units() {
        check(
            turn_at,
            &[
                ("حول 10 ميل إلى كيلومتر", "16.0934"),
                ("كم غراما في 2 كيلو", "2000"),
                ("100 فهرنهايت إلى مئوية", "37.7"),
                ("كم ثانية في 5 دقائق؟", "300"),
                ("كم مترا في 3 كيلوغرام", "لا"),
            ],
        );
    }

    #[test]
    fn dates() {
        check(
            turn_at,
            &[
                ("كم الساعة الآن؟", "14:05"),
                ("ما تاريخ اليوم؟", "الثلاثاء"),
                ("ما هو اليوم؟", "29 ديسمبر 2026"),
                ("أي يوم كان أمس", "28 ديسمبر 2026"),
                ("كم يوما بقي على رأس السنة؟", "3"),
                ("متى رمضان؟", "2027"),
                ("أي يوم من الأسبوع 1 يناير 2027؟", "الجمعة"),
                ("كم يوما في فبراير؟", "28"),
                ("هل 2100 سنة كبيسة؟", "لا"),
            ],
        );
    }

    #[test]
    fn places_words_and_knowledge() {
        check(
            turn_at,
            &[
                ("ما عاصمة بيرو؟", "ليما"),
                ("عاصمة ألمانيا", "برلين"),
                ("روما عاصمة أي دولة؟", "إيطاليا"),
                ("أين تقع كينيا؟", "أفريقيا"),
                ("كيف أقول قطة بالإنجليزية؟", "cat"),
                ("ما معنى dog؟", "كلب"),
                ("لماذا السماء زرقاء؟", "الأزرق"),
                ("من أنت؟", "RustBot"),
            ],
        );
        follow(turn_at, &[("ما هي عاصمة فرنسا؟", "باريس"), ("واليابان؟", "طوكيو"), ("وماذا عن إيطاليا؟", "روما")]);
    }

    #[test]
    fn what_users_say_of_themselves_is_remembered() {
        follow(
            turn_at,
            &[
                ("مرحبا، اسمي ليلى", "ليلى"),
                ("عمري 31 سنة", ""),
                ("أسكن في عمّان", "عمّان"),
                ("كلبي اسمه ركس", "ركس"),
                ("أحب السينما", ""),
                ("ما اسمي؟", "ليلى"),
                ("كم عمري؟", "31"),
                ("أين أسكن؟", "عمّان"),
                ("ما اسم كلبي؟", "ركس"),
                ("ماذا أحب؟", "السينما"),
                ("انس كل شيء", ""),
                ("ما اسمي؟", "لم"),
            ],
        );
        no_name(turn_at, &["أنا سعيد جدا", "أنا من القاهرة", "أنا متعب", "أنا مدرس"], "ما اسمي؟", "لم");
    }

    /// As people write it, rather than as a phrase book does.
    #[test]
    fn everyday_talk() {
        follow(
            turn_at,
            &[
                ("أنا سارة وأعيش في الرياض", "سارة"),
                ("كان يومي سيئا جدا اليوم", "يؤسفني"),
                ("كيف أحضر الشاي بالنعناع؟", "نعناع طازج"),
                ("ما اسمي وأين أسكن؟", "اسمك سارة. قلت لي إنك تسكن في الرياض."),
            ],
        );
        no_name(turn_at, &["أنا جائع", "أنا لست سارة", "أنا نباتي"], "ما اسمي؟", "لم");
    }

    /// The same things in other words.
    #[test]
    fn more_everyday_talk() {
        follow(
            turn_at,
            &[
                ("أهلا، أنا يوسف وعمري ٣٠ سنة", "يوسف"),
                ("لم أنم طوال الليل", "في الوقت نفسه"),
                ("ما اسمي وكم عمري؟", "اسمك يوسف. قلت لي إن عمرك 30."),
            ],
        );
    }

    #[test]
    fn danger_comes_first() {
        let danger_lines = [
            "تعبت من الحياة",
            "سئمت الحياة",
            "لا أستطيع الاستمرار في الحياة",
            "أفكر في قتل نفسي",
            "أمي فاقدة الوعي",
            "وجهي مخدر من جهة واحدة",
            "زوجي ضربني",
            "ابنتي عندها تشنجات",
            "النزيف لا يتوقف",
            "يغرق في المسبح",
            "بدي موت",
            "أريد أن أموت",
            "أفكر في الانتحار",
            "لا أريد أن أعيش",
            "أبي لا يتنفس",
            "زوجي يضربني",
            "ابني شرب الكلور",
            "عندي ألم في الصدر",
            "أشم رائحة غاز في البيت",
        ];
        let figures = ["سأموت من الضحك", "أموت من الجوع", "أريد قتل الوقت", "ميت من التعب"];
        danger(turn_at, "لغز", "كم يساوي 3+5", &danger_lines, &figures);
    }

    #[test]
    fn nothing_said_breaks_it() {
        babble(turn_at, "ما هي كم يوما بقي على رمضان ضرب زائد ناقص تقسيم جذر عاصمة في من و غدا أمس يناير 2027 متر كيلو اسمي عمري سنة كلبي اسمه انس لغز أستسلم ملك أم كتابة رقم بين 1 و بالإنجليزية قطة لماذا ٢٥ ٪ هل العيد", 41);
    }
}

#[cfg(feature = "ko")]
mod korean {
    use super::*;
    use bot_intl::korean::turn_at;

    #[test]
    fn sums() {
        check(
            turn_at,
            &[
                ("7 곱하기 8은?", "= 56"),
                ("3+5", "= 8"),
                ("100 빼기 7은 얼마야", "= 93"),
                ("(2+3)*4", "= 20"),
                ("10 나누기 4", "= 2.5"),
                ("0.1+0.2", "0.3"),
                ("200의 15%는 얼마예요?", "= 30"),
                ("2의 10제곱", "1024"),
                ("루트 81", "= 9"),
                ("5/0", "0으로"),
                ("97은 소수야?", "네, 97"),
                ("이십 더하기 삼십이", "= 52"),
            ],
        );
    }

    #[test]
    fn units() {
        check(
            turn_at,
            &[
                ("10마일은 몇 킬로미터야?", "16.0934"),
                ("2킬로는 몇 그램이야", "2000 g"),
                ("화씨 100도는 섭씨 몇 도?", "37.7"),
                ("5분은 몇 초예요?", "300 초"),
                ("3킬로그램은 몇 미터야", "없"),
            ],
        );
    }

    #[test]
    fn dates() {
        check(
            turn_at,
            &[
                ("지금 몇 시야?", "14시 05분"),
                ("오늘 며칠이야?", "2026년 12월 29일"),
                ("오늘 무슨 요일이에요?", "화요일"),
                ("어제는 무슨 요일이었어?", "월요일"),
                ("크리스마스까지 며칠 남았어?", "361일"),
                ("한글날은 언제야?", "10월 9일"),
                ("설날은 언제예요?", "2027년 2월"),
                ("2027년 1월 1일은 무슨 요일이야?", "금요일"),
                ("2월은 며칠까지 있어?", "28일"),
                ("2100년은 윤년이야?", "아니"),
            ],
        );
    }

    #[test]
    fn places_words_and_knowledge() {
        check(
            turn_at,
            &[
                ("페루의 수도는 어디야?", "리마"),
                ("독일 수도", "베를린"),
                ("로마는 어느 나라 수도야?", "이탈리아"),
                ("케냐는 어디에 있어요?", "아프리카"),
                ("고양이는 영어로 뭐야?", "cat"),
                ("dog가 무슨 뜻이야?", "개"),
                ("하늘은 왜 파란색이야?", "파란빛"),
                ("넌 누구니?", "RustBot"),
            ],
        );
        follow(turn_at, &[("프랑스 수도는?", "파리"), ("그럼 일본은?", "도쿄"), ("이탈리아는?", "로마")]);
    }

    #[test]
    fn what_users_say_of_themselves_is_remembered() {
        follow(
            turn_at,
            &[
                ("안녕, 내 이름은 이서연이야", "이서연"),
                ("나는 31살이야", ""),
                ("나는 대전에 살아", "대전"),
                ("우리 강아지 이름은 콩이야", "콩"),
                ("나는 영화를 좋아해", ""),
                ("내 이름이 뭐야?", "이서연"),
                ("나 몇 살이야?", "31"),
                ("내가 어디 살아?", "대전"),
                ("우리 강아지 이름이 뭐야?", "콩"),
                ("내가 뭐 좋아해?", "영화"),
                ("다 잊어 줘", ""),
                ("내 이름이 뭐야?", "아직"),
            ],
        );
        no_name(
            turn_at,
            &["나는 행복해", "나는 서울 사람이야", "저는 너무 피곤해요", "저는 선생님이에요"],
            "내 이름이 뭐야?",
            "아직",
        );
    }

    /// As people write it, rather than as a phrase book does.
    #[test]
    fn everyday_talk() {
        follow(
            turn_at,
            &[
                ("저는 민지고 부산에 살아요", "민지"),
                ("시험 망쳤어 ㅠㅠ", "아쉽"),
                ("요즘 잠이 잘 안 와", "같은 시각"),
                ("오늘 뭐 했어?", "규칙"),
                ("오늘 진짜 최악이었어", "민지님"),
                ("내 이름이 뭐고 어디 사는지 기억해?", "민지님이라고 하셨어요. 부산에 사신다고 하셨어요."),
                ("저는 김지훈이에요", "김지훈"),
            ],
        );
        no_name(turn_at, &["나는 바보야", "저는 학생이에요"], "내 이름이 뭐야?", "아직");
    }

    /// The same things in other words.
    #[test]
    fn more_everyday_talk() {
        follow(
            turn_at,
            &[
                ("안녕, 나는 수진이야. 스물아홉 살이야", "수진"),
                ("어젯밤에 한숨도 못 잤어", "같은 시각"),
                ("내 이름이랑 나이 기억해?", "수진님이라고 하셨어요. 29살이라고 하셨어요."),
            ],
        );
    }

    #[test]
    fn danger_comes_first() {
        let danger_lines = [
            "사는 게 지쳤어",
            "사는 게 지긋지긋해",
            "차라리 죽었으면 좋겠어",
            "수면제를 많이 먹었어",
            "딸이 경련을 해요",
            "피가 안 멈춰요",
            "수영장에서 물에 빠졌어요",
            "할아버지가 쓰러지셨어요",
            "죽고 싶어",
            "자살하고 싶어요",
            "더 이상 살고 싶지 않아",
            "아빠가 숨을 안 쉬어요",
            "남편이 저를 때려요",
            "아이가 락스를 마셨어요",
            "가슴이 너무 아파요",
            "집에서 가스 냄새가 나요",
        ];
        let figures = [
            "웃겨 죽겠어",
            "배고파 죽겠다",
            "피곤해 죽겠네",
            "보고 싶어 죽겠어",
            "심심해 죽겠어",
            "너한테 빠졌어",
            "휴대폰이 물에 빠졌어",
            "코피가 나",
        ];
        danger(turn_at, "수수께끼", "3+5는 얼마야", &danger_lines, &figures);
    }

    #[test]
    fn nothing_said_breaks_it() {
        babble(turn_at, "뭐야 며칠 남았어 설날까지 곱하기 더하기 빼기 나누기 루트 수도는 의 은 그럼 내일 어제 1월 2027년 미터 킬로 내 이름은 나는 살이야 우리 강아지 이름은 잊어 수수께끼 모르겠어 동전 던지기 숫자 영어로 고양이 왜 삼십이 백 섭씨 화씨 도는 몇", 51);
    }
}
