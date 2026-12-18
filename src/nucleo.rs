//! nucleo.rs — Language Phrase Travel Cards domain core (pure, testable).

#[derive(Clone, Debug)]
pub struct Phrase {
    pub id: &'static str,
    pub category: &'static str,
    pub en: &'static str,
    pub pt: &'static str,
    pub es: &'static str,
    pub pron: &'static str,
    pub rank: u32,
}

pub const PHRASES: &[Phrase] = &[
    Phrase { id: "hello", category: "greetings", en: "Hello", pt: "Olá", es: "Hola", pron: "oh-LAH / OH-lah", rank: 1 },
    Phrase { id: "good-morning", category: "greetings", en: "Good morning", pt: "Bom dia", es: "Buenos días", pron: "bom JEE-ah / BWEH-nos DEE-ahs", rank: 2 },
    Phrase { id: "thank-you", category: "greetings", en: "Thank you", pt: "Obrigado/a", es: "Gracias", pron: "oh-bree-GAH-doo / GRAH-see-ahs", rank: 3 },
    Phrase { id: "please", category: "greetings", en: "Please", pt: "Por favor", es: "Por favor", pron: "por fah-VOR", rank: 4 },
    Phrase { id: "excuse-me", category: "greetings", en: "Excuse me", pt: "Com licença", es: "Perdón", pron: "kom lee-SEN-sah / pair-DON", rank: 5 },
    Phrase { id: "the-bill", category: "food", en: "The bill, please", pt: "A conta, por favor", es: "La cuenta, por favor", pron: "ah KON-tah / lah KWEN-tah", rank: 1 },
    Phrase { id: "water", category: "food", en: "Water, please", pt: "Água, por favor", es: "Agua, por favor", pron: "AH-gwah", rank: 2 },
    Phrase { id: "no-spicy", category: "food", en: "Not spicy, please", pt: "Sem pimenta, por favor", es: "Sin picante, por favor", pron: "sem pee-MEN-tah / seen pee-KAHN-teh", rank: 3 },
    Phrase { id: "vegetarian", category: "food", en: "I am vegetarian", pt: "Sou vegetariano/a", es: "Soy vegetariano/a", pron: "soh veh-zheh-tah-ree-AH-noo / soy veh-heh-tah-ree-AH-no", rank: 4 },
    Phrase { id: "delicious", category: "food", en: "It was delicious", pt: "Estava delicioso", es: "Estaba delicioso", pron: "es-TAH-vah deh-lee-see-OH-zoo / es-TAH-bah deh-lee-see-OH-so", rank: 5 },
    Phrase { id: "where-is", category: "transport", en: "Where is the station?", pt: "Onde fica a estação?", es: "¿Dónde está la estación?", pron: "ON-jee FEE-kah ah es-tah-SOWN / DON-deh es-TAH lah es-tah-SYON", rank: 1 },
    Phrase { id: "ticket", category: "transport", en: "One ticket, please", pt: "Um bilhete, por favor", es: "Un billete, por favor", pron: "oom bee-LYEH-chee / oon bee-YEH-teh", rank: 2 },
    Phrase { id: "how-much", category: "transport", en: "How much is it?", pt: "Quanto custa?", es: "¿Cuánto cuesta?", pron: "KWAN-too KOOS-tah / KWAN-to KWES-tah", rank: 3 },
    Phrase { id: "stop-here", category: "transport", en: "Stop here, please", pt: "Pare aqui, por favor", es: "Pare aquí, por favor", pron: "PAH-ree ah-KEE / PAH-reh ah-KEE", rank: 4 },
    Phrase { id: "left-right", category: "transport", en: "Left or right?", pt: "Esquerda ou direita?", es: "¿Izquierda o derecha?", pron: "es-KAIR-dah oh jee-RAY-tah / ees-KYEHR-dah o deh-REH-chah", rank: 5 },
    Phrase { id: "reservation", category: "hotel", en: "I have a reservation", pt: "Tenho uma reserva", es: "Tengo una reserva", pron: "TEN-yoo OO-mah heh-ZAIR-vah / TEN-go OO-nah reh-SEHR-bah", rank: 1 },
    Phrase { id: "wifi", category: "hotel", en: "What is the Wi-Fi password?", pt: "Qual é a senha do Wi-Fi?", es: "¿Cuál es la contraseña del Wi-Fi?", pron: "kwow eh ah SEN-yah / kwahl es lah kon-trah-SEN-yah", rank: 2 },
    Phrase { id: "breakfast", category: "hotel", en: "What time is breakfast?", pt: "A que horas é o café da manhã?", es: "¿A qué hora es el desayuno?", pron: "ah kee OH-ras eh oo kah-FEH / ah keh OH-rah es el deh-sah-YOO-no", rank: 3 },
    Phrase { id: "towel", category: "hotel", en: "One more towel, please", pt: "Mais uma toalha, por favor", es: "Una toalla más, por favor", pron: "myce OO-mah toh-AH-lyah / OO-nah toh-AH-yah mahs", rank: 4 },
    Phrase { id: "checkout", category: "hotel", en: "What time is checkout?", pt: "A que horas é o checkout?", es: "¿A qué hora es la salida?", pron: "ah kee OH-ras / ah keh OH-rah es lah sah-LEE-dah", rank: 5 },
    Phrase { id: "discount", category: "shopping", en: "Is there a discount?", pt: "Tem desconto?", es: "¿Hay descuento?", pron: "tem des-KON-too / eye des-KWEN-to", rank: 1 },
    Phrase { id: "card", category: "shopping", en: "Do you accept cards?", pt: "Aceita cartão?", es: "¿Acepta tarjeta?", pron: "ah-SAY-tah kar-TOWN / ah-SEP-tah tar-HEH-tah", rank: 2 },
    Phrase { id: "too-expensive", category: "shopping", en: "That is too expensive", pt: "Está muito caro", es: "Es muy caro", pron: "es-TAH MOO-ee-too KAH-roo / es mwee KAH-ro", rank: 3 },
    Phrase { id: "just-looking", category: "shopping", en: "Just looking, thanks", pt: "Só estou olhando, obrigado", es: "Solo estoy mirando, gracias", pron: "saw es-TOH oh-LYAN-doo / SO-lo es-TOY mee-RAHN-do", rank: 4 },
    Phrase { id: "bag", category: "shopping", en: "A bag, please", pt: "Uma sacola, por favor", es: "Una bolsa, por favor", pron: "OO-mah sah-KAW-lah / OO-nah BOL-sah", rank: 5 },
    Phrase { id: "help", category: "emergency", en: "Help!", pt: "Socorro!", es: "¡Ayuda!", pron: "soh-KOH-hoo / ah-YOO-dah", rank: 1 },
    Phrase { id: "doctor", category: "emergency", en: "I need a doctor", pt: "Preciso de um médico", es: "Necesito un médico", pron: "preh-SEE-zoo jee oom MEH-jee-koo / neh-seh-SEE-to oon MEH-dee-ko", rank: 2 },
    Phrase { id: "lost", category: "emergency", en: "I am lost", pt: "Estou perdido/a", es: "Estoy perdido/a", pron: "es-TOH pair-JEE-doo / es-TOY pair-DEE-do", rank: 3 },
    Phrase { id: "police", category: "emergency", en: "Call the police, please", pt: "Chame a polícia, por favor", es: "Llame a la policía, por favor", pron: "SHAH-mee ah poh-LEE-see-ah / YAH-meh ah lah poh-lee-SEE-ah", rank: 4 },
    Phrase { id: "allergy", category: "emergency", en: "I have an allergy", pt: "Tenho alergia", es: "Tengo una alergia", pron: "TEN-yoo ah-lair-ZHEE-ah / TEN-go OO-nah ah-LEHR-hee-ah", rank: 5 },
];

pub const CATEGORIES: [&str; 6] = ["greetings", "food", "transport", "hotel", "shopping", "emergency"];

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Extract a top-level string field from a flat JSON object (stdlib only).
pub fn json_string(input: &str, field: &str) -> Option<String> {
    let key = format!("\"{}\"", field);
    let start = input.find(&key)? + key.len();
    let rest = input[start..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some(other) => out.push(other),
                None => return None,
            },
            '"' => return Some(out),
            c => out.push(c),
        }
    }
    None
}

/// Extract a top-level string-array field from a flat JSON object.
pub fn json_string_array(input: &str, field: &str) -> Vec<String> {
    let key = format!("\"{}\"", field);
    let Some(start) = input.find(&key) else { return Vec::new() };
    let rest = &input[start + key.len()..];
    let Some(open) = rest.find('[') else { return Vec::new() };
    let Some(close) = rest[open..].find(']') else { return Vec::new() };
    let inner = &rest[open + 1..open + close];
    let mut out = Vec::new();
    let mut cur: Option<String> = None;
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match (&mut cur, c) {
            (None, '"') => cur = Some(String::new()),
            (Some(s), '\\') => {
                if let Some(n) = chars.next() { s.push(n); }
            }
            (Some(_), '"') => out.push(cur.take().unwrap()),
            (Some(s), c) => s.push(c),
            _ => {}
        }
    }
    out
}

pub struct Deck {
    pub category: String,
    pub cards: Vec<(Phrase, bool)>, // phrase, known
    pub known_count: usize,
    pub mastery: u32,
    pub next: Option<String>,
}

pub fn build_deck(category: &str, known: &[String]) -> Result<Deck, String> {
    if category != "all" && !CATEGORIES.contains(&category) {
        return Err(format!("unknown category {category:?}"));
    }
    let mut cards: Vec<(Phrase, bool)> = PHRASES
        .iter()
        .filter(|p| category == "all" || p.category == category)
        .map(|p| (p.clone(), known.iter().any(|k| k == p.id)))
        .collect();
    // Study order: unknown first, then by usefulness rank, then id.
    cards.sort_by(|a, b| {
        a.1.cmp(&b.1)
            .then(a.0.rank.cmp(&b.0.rank))
            .then(a.0.id.cmp(b.0.id))
    });
    let known_count = cards.iter().filter(|(_, k)| *k).count();
    let mastery = if cards.is_empty() { 100 } else {
        (100 * known_count / cards.len()) as u32
    };
    let next = cards.iter().find(|(_, k)| !k).map(|(p, _)| p.id.to_string());
    Ok(Deck { category: category.to_string(), cards, known_count, mastery, next })
}

pub fn deck_json(deck: &Deck) -> String {
    let mut s = String::from("{");
    s.push_str(&format!("\"category\":\"{}\",", json_escape(&deck.category)));
    s.push_str(&format!("\"total\":{},\"knownCount\":{},\"mastery\":{},",
        deck.cards.len(), deck.known_count, deck.mastery));
    match &deck.next {
        Some(n) => s.push_str(&format!("\"next\":\"{}\",", json_escape(n))),
        None => s.push_str("\"next\":null,"),
    }
    s.push_str("\"cards\":[");
    for (i, (p, known)) in deck.cards.iter().enumerate() {
        if i > 0 { s.push(','); }
        s.push_str(&format!(
            "{{\"id\":\"{}\",\"category\":\"{}\",\"en\":\"{}\",\"pt\":\"{}\",\"es\":\"{}\",\"pron\":\"{}\",\"known\":{}}}",
            p.id, p.category, json_escape(p.en), json_escape(p.pt),
            json_escape(p.es), json_escape(p.pron), known));
    }
    s.push_str("],\"notes\":[");
    let unknown = deck.cards.len() - deck.known_count;
    s.push_str(&format!("{{\"code\":\"note_study\",\"value\":\"{}\"}},", unknown));
    s.push_str("{\"code\":\"note_emergency\",\"value\":\"\"}],\"chart\":[");
    for (i, cat) in CATEGORIES.iter().enumerate() {
        if i > 0 { s.push(','); }
        let n = PHRASES.iter().filter(|p| p.category == *cat).count();
        s.push_str(&format!("{{\"label\":\"{}\",\"value\":{}}}", cat, n));
    }
    s.push_str("]}");
    s
}

pub fn analyze_input(input: &str) -> Result<String, String> {
    let category = json_string(input, "category").unwrap_or_else(|| "all".to_string());
    let known = json_string_array(input, "known");
    Ok(deck_json(&build_deck(&category, &known)?))
}

pub fn demo_deck() -> Deck {
    let known: Vec<String> = ["hello", "thank-you", "please", "water", "how-much", "help"]
        .iter().map(|s| s.to_string()).collect();
    build_deck("all", &known).expect("demo deck")
}

pub fn demo_summary(lang: &str) -> String {
    let head = match lang {
        "pt" => "Cartões de Frases de Viagem",
        "es" => "Tarjetas de Frases de Viaje",
        _ => "Language Phrase Travel Cards",
    };
    let d = demo_deck();
    format!("ARA 1887 {head} — demo (2026-12-18)\ncards={} known={} mastery={}% category={}",
        d.cards.len(), d.known_count, d.mastery, d.category)
}

pub fn i18n_keys(lang: &str) -> &'static [&'static str] {
    match lang {
        "en" => &["analyzeBtn", "badge", "error", "f_category", "f_known", "footer", "formHint", "formTitle", "knownWord", "limits", "loading", "m_cards", "m_known", "m_mastery", "m_next", "note_emergency", "note_study", "notesTitle", "reload", "result", "subtitle", "tapWord", "title"],
        "pt" => &["analyzeBtn", "badge", "error", "f_category", "f_known", "footer", "formHint", "formTitle", "knownWord", "limits", "loading", "m_cards", "m_known", "m_mastery", "m_next", "note_emergency", "note_study", "notesTitle", "reload", "result", "subtitle", "tapWord", "title"],
        "es" => &["analyzeBtn", "badge", "error", "f_category", "f_known", "footer", "formHint", "formTitle", "knownWord", "limits", "loading", "m_cards", "m_known", "m_mastery", "m_next", "note_emergency", "note_study", "notesTitle", "reload", "result", "subtitle", "tapWord", "title"],
        _ => &[],
    }
}
