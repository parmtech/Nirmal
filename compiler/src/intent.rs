// SPDX-License-Identifier: Apache-2.0
//! Deterministic dialect intent layer (v0.10 subset, owner dialect
//! requirement): har boli da variant ikko canonical intent deve;
//! sure na hove taan "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?" puche bina act karna
//! banned hai. Eh formal compiler grammar to alag hai — dialect
//! alias formal keyword nahi bande (v0.10-19). Koi guess nahi:
//! unknown shabad abstain, do referent clarify, destructive hamesha
//! confirm, negation hamesha block. Same input + same context =
//! same result, hamesha.

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Intent {
    Open,
    Show,
    Delete,
    /// Remove/detach/hide is context-dependent, never an alias for Delete.
    Remove,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Resolution {
    /// Unique intent + unique referent: safe to act.
    Act { intent: Intent, referent: String },
    /// Destructive: explicit confirmation required, zero side
    /// effects before it (v0.10-06).
    Confirm {
        intent: Intent,
        referent: String,
        question: String,
    },
    /// Ambiguous: ask, take no action (v0.10-05).
    Clarify {
        question: String,
        candidates: Vec<String>,
    },
    /// Negation blocks the prohibited action (v0.10-07).
    Blocked { intent: Intent },
    /// Unknown dialect word: abstain, never guess-execute
    /// (v0.10-15).
    Abstain {
        question: String,
        candidates: Vec<String>,
    },
}

/// Canonical verb aliases per intent. Data table, not code paths:
/// har ilaka/register/script da variant ikko canonical ID te janda
/// hai (Majhi/Malwai/Doabi/Puadhi forms, Roman, Shahmukhi,
/// code-switched English). Per-boli native verification hale
/// pending hai — eh table fixture-proven subset hai, coverage da
/// daava nahi.
const VERBS: &[(Intent, &[&str])] = &[
    (
        Intent::Open,
        &[
            "ਖੋਲ੍ਹ",
            "ਖੋਲ੍ਹੋ",
            "ਖੋਲ੍ਹਿਓ",
            "ਖੋਲ੍ਹੀਂ",
            "ਖੋਲ੍ਹਣਾ",
            "kholiyo",
            "کھولنا",
            "ਖੋਲ",
            "ਓਪਨ",
            "khol",
            "kholna",
            "kholo",
            "open",
            "کھول",
            "کھولو",
            "खोलो",
            "खोलना",
        ],
    ),
    (
        Intent::Show,
        &[
            "ਵਿਖਾ",
            "ਦਿਖਾ",
            "ਵਿਖਾਓ",
            "ਦਿਖਾਓ",
            "ਵਿਖਾਇਓ",
            "ਵਿਖਾਈਂ",
            "ਵਿਖਾਉਣਾ",
            "ਦਿਖਾਉਣਾ",
            "vikhaiyo",
            "dikhaiyo",
            "vikhana",
            "dikhana",
            "وکھانا",
            "دکھانا",
            "दिखाना",
            "ਵਖਾ",
            "vikha",
            "dikha",
            "show",
            "وکھا",
            "दिखाओ",
            "دکھا",
        ],
    ),
    (
        Intent::Delete,
        &[
            "ਡਿਲੀਟ",
            "ਮਿਟਾ",
            "ਮਿਟਾਓ",
            "ਮਿਟਾਇਓ",
            "ਮਿਟਾਈਂ",
            "ਮਿਟਾਉਣਾ",
            "mitaiyo",
            "mitana",
            "مٹانا",
            "मिटाना",
            "delete",
            "mita",
            "ڈیلیٹ",
            "مٹا",
        ],
    ),
    (
        Intent::Remove,
        &["ਹਟਾ", "ਹਟਾਓ", "ਹਟਾਉਣਾ", "hata", "hatana", "hatao", "ہٹا", "ہٹانا", "ہٹاؤ", "हटा", "हटाना", "हटाओ", "remove"],
    ),
];

const NEGATION: &[&str] = &[
    "ਨਾ",
    "ਨਹੀਂ",
    "ਨਈਂ",
    "ਨਈ",
    "ਨਹੀਓਂ",
    "ਕਦੇਨਾ",
    "ਬਿਲਕੁਲਨਾ",
    "ਮਤ",
    "na",
    "nahi",
    "nahin",
    "nai",
    "mat",
    "not",
    "never",
    "don't",
    "dont",
    "نہ",
    "نہیں",
    "نئیں",
    "مت",
    "नहीं",
    "ना",
    "मत",
    "ਹਰਗਿਜ਼",
    "hargiz",
    "हरगिज़",
    "ہرگز",
    "naa",
    "ਨਾਂਹ",
    "ਮਨ੍ਹਾ",
    "naah",
    "manha",
    "ناہ",
    "منع",
    "नाह",
    "मना",
    // E134 varjia/pabandi prohibition (PROPOSED forms):
    "ਵਰਜਿਆ",
    "ਪਾਬੰਦੀ",
    "varjia",
    "pabandi",
    "ورجیا",
    "پابندی",
    "वर्जित",
    "पाबंदी",
    // E135 manahi/nikhedhi prohibition (PROPOSED forms):
    "ਮਨਾਹੀ",
    "ਨਿਖੇਧੀ",
    "manahi",
    "nikhedhi",
    "مناہی",
    "نکھیدی",
    "मनाही",
    "निषेध",
    // E136 inkaar/asvikaar refusal (PROPOSED forms):
    "ਇਨਕਾਰ",
    "ਅਸਵੀਕਾਰ",
    "inkaar",
    "asvikaar",
    "انکار",
    "اسویکار",
    "इनकार",
    "अस्वीकार",
    // E137 radd/nakaar refusal (PROPOSED forms):
    "ਰੱਦ",
    "ਨਾਕਾਰ",
    "radd",
    "nakaar",
    "رد",
    "ناکار",
    "रद्द",
    "नकार",
    // E138 rok/thahir stop forms (PROPOSED forms):
    "ਰੋਕ",
    "ਠਹਿਰ",
    "rok",
    "thahir",
    "روک",
    "ٹھہر",
    "रोक",
    "ठहर",
    // E139 ruk/band stop forms (PROPOSED forms):
    "ਰੁਕ",
    "ਬੰਦ",
    "ruk",
    "band",
    "رک",
    "بند",
    "रुक",
    "बंद",
    // E141 hatt/hatto stop forms (PROPOSED forms):
    "ਹਟੋ",
    "ਹਟ",
    "hatto",
    "hatt",
    "ہٹو",
    "ہٹ",
    "हटो",
    "हट",
    // E142 rehndo/chhaddo leave-it forms (PROPOSED forms):
    // joined token hi; completive chhadd (kholh chhadd) negation nahi.
    "ਰਹਿਣਦੋ",
    "ਛੱਡੋ",
    "rehndo",
    "chhaddo",
    "رہندو",
    "چھڈو",
    "रहनेदो",
    "छोड़ो",
    // E143 baskaro/baskar enough-stop forms (PROPOSED forms):
    // joined token hi; bare bas ambiguous hai (just/bus/enough),
    // oh negation nahi — guess kadey nahi.
    "ਬਸਕਰੋ",
    "ਬਸਕਰ",
    "baskaro",
    "baskar",
    "بسکرو",
    "بسکر",
    "बसकरो",
    "बसकर",
    // E144 bandkaro/bandkar stop-do forms (PROPOSED forms):
    // joined token hi; bare band pehlan negation hai, eh
    // imperative stop form vi Blocked, act kadey nahi.
    "ਬੰਦਕਰੋ",
    "ਬੰਦਕਰ",
    "bandkaro",
    "bandkar",
    "بندکرو",
    "بندکر",
    "बंदकरो",
    "बंदकर",
    // E145 thammo/thamm halt forms (PROPOSED forms):
    // stop imperative har script, Blocked act kadey nahi.
    "ਥੰਮੋ",
    "ਥੰਮ",
    "thammo",
    "thamm",
    "تھمو",
    "تھم",
    "थम्मो",
    "थम्म",
    // E146 sambhalo/sambhal hold-on forms (PROPOSED forms):
    // stop imperative har script, Blocked act kadey nahi.
    "ਸੰਭਲੋ",
    "ਸੰਭਲ",
    "sambhalo",
    "sambhal",
    "سنبھلو",
    "سنبھل",
    "संभलो",
    "संभल",
];

/// Joined negation (v0.10-07 hor forms): ਨਾਖੋਲ੍ਹ / ਨਾਕਰੋ /
/// nakhol / نہکھول — negation prefix + verb/ਕਰ form ikko token
/// vich. Sirf known verb suffix te hi block, guess nahi:
/// filename jaan hor shabad prefix naal shuru hove taan nahi.
fn joined_negation(word: &str) -> bool {
    const PREFIXES: &[&str] = &["ਨਹੀਂ", "ਨਾ", "ਮਤ", "nahi", "na", "نہ", "مت", "ना"];
    const SUFFIXES: &[&str] = &[
        "ਕਰੀਂ", "ਕਰੋ", "ਕਰਨਾ", "ਕਰ", "karin", "karo", "karna", "kar", "کرو", "کر",
    ];
    for prefix in PREFIXES {
        if let Some(rest) = word.strip_prefix(prefix) {
            if !rest.is_empty()
                && (SUFFIXES.contains(&rest)
                    || VERBS.iter().any(|(_, aliases)| aliases.contains(&rest)))
            {
                return true;
            }
        }
    }
    false
}

/// Self-correction markers (v0.10-09): sirf marker to baad wala
/// intent chalda hai, pehla superseded discard.
const CORRECTION: &[&str] = &["ਸਗੋਂ", "ਬਲਕਿ", "actually", "sorry", "ਮਾਫ਼", "بلکہ"];

/// Reported speech / quotation markers (v0.10-10): eh direct
/// command nahi, execute bilkul nahi.
const REPORTED: &[&str] = &[
    "ਕਿਹਾ",
    "ਆਖਿਆ",
    "ਕਹਿੰਦਾ",
    "ਕਹਿੰਦੀ",
    "ਮਜ਼ਾਕ",
    "said",
    "keha",
    "akhya",
    "kehnda",
    "kehndi",
    "mazak",
    "کہا",
    "آکھیا",
    "कहा",
];

/// Non-command guards (C19): sawaal, shart, jaan kal-te-taali
/// gall direct command nahi hai. Condition evaluate kite bina,
/// jaan waqt aaye bina, act karna guess hai — abstain/clarify.
const INTERROGATIVE: &[&str] = &["ਕੀ", "ki", "kya", "کی", "क्या"];
const CONDITIONAL: &[&str] = &["ਜੇ", "ਜਦੋਂ", "je", "jadon", "agar", "if", "جے", "اگر", "अगर"];
const DEFERRED: &[&str] = &[
    "ਕੱਲ੍ਹ", "ਪਰਸੋਂ", "ਬਾਅਦ", "kallh", "kal", "kall", "parson", "baad", "tomorrow", "later", "کل", "کلھ", "بعد",
    // E147 udeeko/udeek wait forms (PROPOSED): hun act nahi, abstain.
    "ਉਡੀਕੋ", "ਉਡੀਕ", "udeeko", "udeek", "wait", "اُڈیکو", "اُڈیک", "उडीको", "उडीक",
    // E148 pher/pher later-then forms (PROPOSED): waqt pakka nahi, abstain.
    "ਫੇਰ", "pher", "phir", "then", "پھر", "फिर",
    // E149 aje/halle not-yet forms (PROPOSED): hale waqt nahi aaya, abstain.
    "ਅਜੇ", "ਹਾਲੇ", "aje", "halle", "اجے", "अजे",
    // E150 agle/agla next-time forms (PROPOSED): agla waqt pakka nahi, abstain.
    "ਅਗਲੇ", "ਅਗਲਾ", "agle", "agla", "اگلے", "अगले",
    // E151 shaam/savere time-of-day forms (PROPOSED): waqt aaya nahi, abstain.
    "ਸ਼ਾਮ", "ਸਵੇਰੇ", "shaam", "savere", "شام", "سویرے", "शाम", "सवेरे",
    // E152 raat/dophar time-of-day forms (PROPOSED): waqt aaya nahi, abstain.
    "ਰਾਤ", "ਦੋਪਹਰ", "raat", "dophar", "رات", "دوپہر", "रात", "दोपहर",
    // E153 somvaar/mangalvaar weekday forms (PROPOSED): din aaya nahi, abstain.
    "ਸੋਮਵਾਰ", "ਮੰਗਲਵਾਰ", "somvaar", "mangalvaar", "سوموار", "منگلوار", "सोमवार", "मंगलवार",
    // E154 budhvaar/veervaar weekday forms (PROPOSED): din aaya nahi, abstain.
    "ਬੁੱਧਵਾਰ", "ਵੀਰਵਾਰ", "budhvaar", "veervaar", "بدھوار", "ویروار", "बुधवार", "वीरवार",
    // E155 shukkarvaar/shanivaar weekday forms (PROPOSED): din aaya nahi, abstain.
    "ਸ਼ੁੱਕਰਵਾਰ", "ਸ਼ਨੀਵਾਰ", "shukkarvaar", "shanivaar", "شُکروار", "شنیوار", "शुक्रवार", "शनिवार",
    // E156 aetvaar/itvaar weekday forms (PROPOSED): din aaya nahi, abstain.
    "ਐਤਵਾਰ", "ਇਤਵਾਰ", "aetvaar", "itvaar", "اتوار", "इतवार", "ਐਤ", "aet",
    // E157 janvari/farvari month forms (PROPOSED): mahina aaya nahi, abstain.
    "ਜਨਵਰੀ", "ਫਰਵਰੀ", "janvari", "farvari", "جنوری", "فروری", "जनवरी", "फरवरी",
    // E158 maarch/aprail month forms (PROPOSED): mahina aaya nahi, abstain.
    "ਮਾਰਚ", "ਅਪ੍ਰੈਲ", "maarch", "aprail", "مارچ", "اپریل", "मार्च", "अप्रैल",
    // E159 mayi/joon month forms (PROPOSED): mahina aaya nahi, abstain.
    "ਮਈ", "ਜੂਨ", "mayi", "joon", "مئی", "جون", "मई", "जून",
    // E160 julaai/agast month forms (PROPOSED): mahina aaya nahi, abstain.
    "ਜੁਲਾਈ", "ਅਗਸਤ", "julaai", "agast", "جولائی", "اگست", "जुलाई", "अगस्त",
    // E161 sitambar/aktubar month forms (PROPOSED): mahina aaya nahi, abstain.
    "ਸਤੰਬਰ", "ਅਕਤੂਬਰ", "sitambar", "aktubar", "ستمبر", "اکتوبر", "सितंबर", "अक्टूबर",
    // E162 navambar/dasambar month forms (PROPOSED): mahina aaya nahi, abstain.
    "ਨਵੰਬਰ", "ਦਸੰਬਰ", "navambar", "dasambar", "نومبر", "دسمبر", "नवंबर", "दिसंबर",
    // E163 sardi/garmi season forms (PROPOSED): mausam aaya nahi, abstain.
    "ਸਰਦੀ", "ਗਰਮੀ", "sardi", "garmi", "سردی", "گرمی", "सर्दी", "गरमी",
    // E164 barsaat/patjhar season forms (PROPOSED): mausam aaya nahi, abstain.
    "ਬਰਸਾਤ", "ਪਤਝੜ", "barsaat", "patjhar", "برسات", "پتجھڑ", "बरसात", "पतझड़",
    // E165 basant/hunaal season forms (PROPOSED): mausam aaya nahi, abstain.
    "ਬਸੰਤ", "ਹੁਨਾਲ", "basant", "hunaal", "بسنت", "ہنال", "बसंत", "हुनाल",
    // E166 hafta/mahina duration forms (PROPOSED): samah aaya nahi, abstain.
    "ਹਫ਼ਤਾ", "ਮਹੀਨਾ", "hafta", "mahina", "ہفتہ", "مہینہ", "हफ़्ता", "महीना",
    // E167 saal/varha duration forms (PROPOSED): samah aaya nahi, abstain.
    "ਸਾਲ", "ਵਰ੍ਹਾ", "saal", "varha", "سال", "ورھا", "साल", "वरहा",
    // E168 ghanta/mint duration forms (PROPOSED): samah aaya nahi, abstain.
    "ਘੰਟਾ", "ਮਿੰਟ", "ghanta", "mint", "گھنٹہ", "منٹ", "घंटा", "मिनट",
    // E169 sakint/pal duration forms (PROPOSED): samah aaya nahi, abstain.
    "ਸਕਿੰਟ", "ਪਲ", "sakint", "pal", "سکنٹ", "پل", "सेकंड", "पल",
    // E170 din/paher duration forms (PROPOSED): samah aaya nahi, abstain.
    "ਦਿਨ", "ਪਹਿਰ", "din", "paher", "دن", "پہر", "दिन", "पहर",
    // E171 chir/der delay forms (PROPOSED): samah aaya nahi, abstain.
    "ਚਿਰ", "ਦੇਰ", "chir", "der", "چر", "دیر", "चिर", "देर",
    // E172 pehlan/magron sequence forms (PROPOSED): samah aaya nahi, abstain.
    "ਪਹਿਲਾਂ", "ਮਗਰੋਂ", "pehlan", "magron", "پہلاں", "مگروں", "पहलां", "मगरों",
    // E173 pichhle/pichhla previous-time forms (PROPOSED): samah aaya nahi, abstain.
    "ਪਿਛਲੇ", "ਪਿਛਲਾ", "pichhle", "pichhla", "پچھلے", "پچھلا", "पिछले", "पिछला",
    // E174 aunde/aunda upcoming-time forms (PROPOSED): samah aaya nahi, abstain.
    "ਆਉਂਦੇ", "ਆਉਂਦਾ", "aunde", "aunda", "آؤندے", "آؤندا", "आउंदे", "आउंदा",
    // E175 ajjkalh/ajjkal nowadays forms (PROPOSED): samah pakka nahi, abstain.
    "ਅੱਜਕੱਲ੍ਹ", "ਅੱਜਕਲ", "ajjkalh", "ajjkal", "اجکلھ", "اجکل", "अज्जकल्ह", "अज्जकल",
];

// Corpus audit: conservative non-direct speech guards. These words can
// signal progressive, completed or future statements; they do not
// grant authority to perform an action. Regional labels remain proposed.
const NON_DIRECT: &[&str] = &["ਰਿਹਾ", "ਰਿਹੀ", "ਰਹੇ", "ਰਹੀਆਂ", "riha", "raha", "rahi", "rahe", "reha", "rehi", "رہا", "رہی", "رہے", "ਪਿਆ", "ਪਈ", "pya", "piya", "پیّا", "پیا", "ਕਰੇਸਾਂ", "کریساں", "karesan", "karesaan"];
// A leading subject/copy of an unclear construction from the editorial
// corpus needs clarification before it can be treated as an instruction.
// Do not blacklist ordinary second-person pronouns or polite requests.
const AMBIGUOUS_LEADING: &[&str] = &["ਅਸਾਂ", "اساں", "ਹੈਗਾ", "haiga"];

/// Pronouns that need a unique context referent (v0.10-04:
/// ਇਹਨੂੰ/ਏਹਨੂੰ forms do not change intent or arguments).
// Conservative, non-authorizing grammar words for implicit references.
// A singleton candidate is not evidence that an unknown name denotes it.
// This is a tested resolver subset, not a dictionary or regional certification.
const IMPLICIT_CONTEXT_WORDS: &[&str] = &["ਇਹਨੂੰ", "ਏਹਨੂੰ", "ਇਹਨੂ", "ਉਹਨੂੰ", "ਓਹਨੂੰ", "ਇਸਨੂੰ", "ਓਸਨੂੰ", "ਏਸਨੂੰ", "ਇਹ", "ਏਹ", "ਏਸ", "ਓਸ", "ਇਸ", "ਏ", "ਉਹ", "ਓਹ", "ehnu", "ohnu", "eh", "oh", "es", "os", "ایہنوں", "اوہنوں", "اسنوں", "اوسنوں", "اے", "اوہ", "اس", "اوس", "this", "that", "ਇਹਦਾ", "ਉਹਦਾ", "यह", "इसे", "वो", "वह", "ਫਾਈਲ", "ਫਾਇਲ", "ਫ਼ਾਈਲ", "ਫ਼ਾਈਲ", "فائل", "file", "फ़ाइल", "फाइल", "ਦੇ", "ਦਿਓ", "ਦਿਉ", "ਦੇਓ", "ਕਰ", "ਕਰੋ", "ਕਰੀਂ", "ਕਰਕੇ", "ਦੋ", "de", "deo", "dio", "kar", "karo", "karke", "کر", "کرو", "دے", "دو", "ڈے", "ਛੱਡ", "چھڈ", "ਡੇ", "ਵਾਲੀ", "ਵਾਲਾ", "wali", "wala", "ਨੂੰ", "nu", "ਨੂ", "ਕਿਰਪਾ", "ਮਿਹਰਬਾਨੀ", "ਮਹਿਰਬਾਨੀ", "kirpa", "meharbani", "mehrbani", "مہربانی", "کے", "ਹੁਣ", "ਹੁਣੇ", "hun", "hunne", "ہنڑ", "ਜੀ", "ਸਾਹਿਬ", "please", "bai", "ਬਈ", "ਤੁਸੀਂ", "दो", "दीजिए"];

fn implicit_context_word(word: &str) -> bool {
    IMPLICIT_CONTEXT_WORDS.contains(&word)
        || VERBS.iter().any(|(_, aliases)| aliases.contains(&word))
        || NEGATION.contains(&word)
        || CORRECTION.contains(&word)
        || joined_negation(word)
}

fn tokens(text: &str) -> Vec<&str> {
    text.split_whitespace()
        .map(|t| t.trim_matches(|c: char| ".,!?;:\"'()[]{}".contains(c)))
        .filter(|t| !t.is_empty())
        .collect()
}

/// Words with clause ids: comma/semicolon/danda clause boundary
/// hai, taan jo negation sirf apni clause de verb nu block kare
/// ("ਨਾ ਖੋਲ੍ਹ, ਵਿਖਾ ਦੇ" = show, open blocked). Byte-exact referent
/// token boundary punctuation to bina rehnda hai.
fn clause_words(text: &str) -> Vec<(&str, usize)> {
    let mut out = Vec::new();
    for (clause, part) in text
        .split([',', ';', '\u{964}', '\u{60c}'])
        .enumerate()
    {
        for word in tokens(part) {
            out.push((word, clause));
        }
    }
    out
}

/// Clarification user di script vich, numbered choices naal
/// (v0.10-20). Short question, koi guess nahi.
fn question_for(text: &str, candidates: &[String]) -> String {
    let base = if text.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c)) {
        "تہاڈا مطلب ایہ سی؟"
    } else if text.chars().any(|c| ('\u{0a00}'..='\u{0a7f}').contains(&c)) {
        "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?"
    } else if text.chars().any(|c| c.is_ascii_alphabetic()) {
        "tuhada matlab eh si?"
    } else {
        "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?"
    };
    if candidates.is_empty() {
        return base.to_string();
    }
    let numbered: Vec<String> = candidates
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{}) {c}", i + 1))
        .collect();
    format!("{base} {}", numbered.join(" "))
}

/// Non-destructive canonical service-call representation (v0.10-18).
/// This is not a capability grant. Pending confirmation and destructive
/// intents never produce a call: the separate executor must validate
/// authorization and a fresh confirmation before any destructive action.
pub fn canonical_call(resolution: &Resolution) -> Option<String> {
    let (intent, referent) = match resolution {
        Resolution::Act { intent, referent }
            if matches!(*intent, Intent::Open | Intent::Show) => (intent, referent),
        _ => return None,
    };
    let name = match intent {
        Intent::Open => "open",
        Intent::Show => "show",
        Intent::Delete | Intent::Remove => return None,
    };
    Some(format!("{name}({referent:?})"))
}

/// Number preservation (v0.10-12): Gurmukhi/ASCII/Shahmukhi digits
/// te dialect number words ikko canonical value den, original
/// token bilkul nahi badalda (byte-exact identity alag hai).
pub fn canonical_number(token: &str) -> Option<u64> {
    const WORDS: &[(&str, u64)] = &[
        ("ਇੱਕ", 1),
        ("ਇਕ", 1),
        ("ik", 1),
        ("one", 1),
        ("ایک", 1),
        ("ਦੋ", 2),
        ("do", 2),
        ("two", 2),
        ("دو", 2),
        ("ਤਿੰਨ", 3),
        ("tin", 3),
        ("three", 3),
        ("تین", 3),
        ("ਚਾਰ", 4),
        ("char", 4),
        ("four", 4),
        ("چار", 4),
        ("ਪੰਜ", 5),
        ("panj", 5),
        ("five", 5),
        ("پنج", 5),
    ];
    if let Some((_, value)) = WORDS.iter().find(|(word, _)| *word == token) {
        return Some(*value);
    }
    let mut value: u64 = 0;
    let mut any = false;
    for c in token.chars() {
        let digit = match c {
            '0'..='9' => c as u64 - '0' as u64,
            '\u{a66}'..='\u{a6f}' => c as u64 - 0xa66,
            '\u{6f0}'..='\u{6f9}' => c as u64 - 0x6f0,
            _ => return None,
        };
        value = value.checked_mul(10)?.checked_add(digit)?;
        any = true;
    }
    any.then_some(value)
}

/// Per-variety scoring (v0.10-16): har boli da result alag,
/// average failing dialect nu lukaa nahi sakda.
pub fn score_by_variety(fixtures: &[(&str, &str, &[&str], Intent)]) -> Vec<(String, usize, usize)> {
    let mut scores: Vec<(String, usize, usize)> = Vec::new();
    for (variety, text, referents, expected) in fixtures {
        let passed = matches!(
            resolve(text, referents),
            Resolution::Act { intent, .. } | Resolution::Confirm { intent, .. }
                if intent == *expected
        );
        match scores.iter_mut().find(|(name, _, _)| name == variety) {
            Some((_, pass, total)) => {
                *pass += usize::from(passed);
                *total += 1;
            }
            None => scores.push((variety.to_string(), usize::from(passed), 1)),
        }
    }
    scores
}

/// Resolve one natural request against the known referents
/// (byte-exact names; linguistic equivalence never renames a file,
/// v0.10-11). Deterministic: no scores, no guessing.
pub fn resolve(text: &str, referents: &[&str]) -> Resolution {
    let all_clause_words = clause_words(text);
    let all_words: Vec<&str> = all_clause_words.iter().map(|(w, _)| *w).collect();
    // Reported speech / quotation: direct command nahi (v0.10-10).
    if text.contains('"')
        || text.contains('\u{201c}')
        || text.contains('\u{201d}')
        || all_words.iter().any(|w| REPORTED.contains(w))
    {
        return Resolution::Abstain {
            question: question_for(text, &[]),
            candidates: vec!["ਖੋਲ੍ਹ".into(), "ਵਿਖਾ".into(), "ਮਿਟਾ".into()],
        };
    }
    // Sawaal/shart/taali (C19): command nahi, act bilkul nahi.
    // "ਕੀ ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇਵਾਂ?", "ਜੇ ਹੋਵੇ ਤਾਂ ਖੋਲ੍ਹ", "ਕੱਲ੍ਹ ਖੋਲ੍ਹ" —
    // condition/waqt evaluate kite bina execution guess hai.
    let trimmed = text.trim_end();
    if trimmed.ends_with('?')
        || trimmed.ends_with('\u{61f}')
        || all_words.first().is_some_and(|w| AMBIGUOUS_LEADING.contains(w))
        || all_words.iter().any(|w| {
            INTERROGATIVE.contains(w) || CONDITIONAL.contains(w) || DEFERRED.contains(w)
                || NON_DIRECT.contains(w)
        })
    {
        let candidates = vec!["ਖੋਲ੍ਹ".into(), "ਵਿਖਾ".into(), "ਮਿਟਾ".into()];
        return Resolution::Abstain {
            question: question_for(text, &candidates),
            candidates,
        };
    }
    // Self-correction (v0.10-09): intent/negation sirf aakhri
    // correction marker to baad; referent pehla vi chal sakda hai.
    let start = all_words
        .iter()
        .rposition(|w| CORRECTION.contains(w))
        .map_or(0, |i| i + 1);
    let words = &all_words[start..];
    // Per-clause bitmask (C19 negation scope): negation apni
    // clause de ikko verb nu block kardi hai; dooji clause da
    // positive verb chalda hai. Negation wali clause vich 2+
    // verb hon taan scope ambiguous — clarify, guess nahi.
    // Bina-verb negation (orphan, maslan "ਨਾ ਕਰੀਂ" alag clause)
    // ikko positive verb nu block kardi hai, 2+ te clarify.
    // Hyphen/ZWNJ forms: ਨਾ-ਕਰੀਂ, na-khol, نہ‌کھول — parts sirf
    // verb/negation layi vekho, referent byte-exact rehnda hai.
    let mut mask: u8 = 0;
    let mut negated_mask: u8 = 0;
    let mut orphan_negation = false;
    let mut ambiguous_negation = false;
    let mut i = start;
    while i < all_clause_words.len() {
        let clause = all_clause_words[i].1;
        let mut clause_mask: u8 = 0;
        let mut clause_negated = false;
        while i < all_clause_words.len() && all_clause_words[i].1 == clause {
            let word = all_clause_words[i].0;
            i += 1;
            // Byte-exact referent token linguistic parse nahi
            // hunda: na-report.txt vich 'na' negation nahi hai.
            if referents.contains(&word) {
                continue;
            }
            for part in word.split(['-', '\u{200c}', '\u{200d}']) {
                if NEGATION.contains(&part) || joined_negation(part) {
                    clause_negated = true;
                }
                for (j, (_, aliases)) in VERBS.iter().enumerate() {
                    if aliases.contains(&part) {
                        clause_mask |= 1 << j;
                    }
                }
                // Joined form vich verb suffix vi intent dinda
                // hai, taan Blocked sahi intent naal aave.
                for prefix in ["ਨਹੀਂ", "ਨਾ", "ਮਤ", "nahi", "na", "نہ", "مت", "ना"] {
                    if let Some(rest) = part.strip_prefix(prefix) {
                        for (j, (_, aliases)) in VERBS.iter().enumerate() {
                            if aliases.contains(&rest) {
                                clause_mask |= 1 << j;
                            }
                        }
                    }
                }
            }
        }
        mask |= clause_mask;
        if clause_negated {
            match clause_mask.count_ones() {
                0 => orphan_negation = true,
                1 => negated_mask |= clause_mask,
                _ => ambiguous_negation = true,
            }
        }
    }
    let positive = mask & !negated_mask;
    let intent = match positive {
        1 | 2 | 4 | 8 if !ambiguous_negation => {
            if orphan_negation {
                return Resolution::Blocked {
                    intent: VERBS[positive.trailing_zeros() as usize].0,
                };
            }
            VERBS[positive.trailing_zeros() as usize].0
        }
        0 if negated_mask != 0 && !ambiguous_negation => {
            return Resolution::Blocked {
                intent: VERBS[negated_mask.trailing_zeros() as usize].0,
            };
        }
        0 if !ambiguous_negation && !orphan_negation => {
            let candidates = vec!["ਖੋਲ੍ਹ".into(), "ਵਿਖਾ".into(), "ਮਿਟਾ".into()];
            return Resolution::Abstain {
                question: question_for(text, &candidates),
                candidates,
            };
        }
        _ => {
            let candidates: Vec<String> = VERBS
                .iter()
                .enumerate()
                .filter(|(j, _)| mask & (1 << j) != 0)
                .map(|(_, (intent, _))| format!("{intent:?}"))
                .collect();
            return Resolution::Clarify {
                question: question_for(text, &candidates),
                candidates,
            };
        }
    };
    // A path-like raw token must identify a permitted referent byte for
    // byte. Do not let a misspelled or punctuation-altered filename fall
    // through to the unique-context shortcut (or to another named file).
    // This deliberately clarifies unsupported punctuation/path syntax
    // rather than guessing. Plain unnamed requests still use context.
    let unresolved_path = text.split_whitespace().any(|raw| {
        let path_like = raw.contains('.') || raw.contains('/') || raw.contains('\\');
        // Exact referent tokens also need this check even when the
        // name has no extension (e.g. report! and report).
        if !path_like && !referents.contains(&raw) { return false; }
        let parsed = clause_words(raw);
        !referents.contains(&raw) || parsed.len() != 1 || parsed[0].0 != raw
    });
    if unresolved_path {
        let candidates: Vec<String> = referents.iter().map(|r| r.to_string()).collect();
        return Resolution::Clarify {
            question: question_for(text, &candidates),
            candidates,
        };
    }
    // Explicit referent: byte-exact token match only.
    let find_explicit = |pool: &[&str]| {
        let mut found: Option<&str> = None;
        let mut count = 0usize;
        for referent in referents {
            if pool.contains(referent) {
                found = Some(referent);
                count += 1;
            }
        }
        (found, count)
    };
    let (mut explicit, mut explicit_count) = find_explicit(words);
    if explicit_count == 0 {
        (explicit, explicit_count) = find_explicit(&all_words);
    }
    let referent = match (explicit, explicit_count) {
        (Some(one), 1) => one.to_string(),
        (None, 0) if referents.len() == 1
            && !referents[0].is_empty()
            && all_words.iter().all(|word| implicit_context_word(word)) => referents[0].to_string(),
        _ => {
            let candidates: Vec<String> = referents.iter().map(|r| r.to_string()).collect();
            return Resolution::Clarify {
                question: question_for(text, &candidates),
                candidates,
            };
        }
    };
    if intent == Intent::Remove {
        // There is no generic remove executor yet. Do not offer delete
        // confirmation: the user must specify the intended operation.
        let candidates = vec!["ਹੋਰ ਥਾਂ ਲਿਜਾਣਾ / move".into(), "ਵਿਖਾਈ ਤੋਂ ਹਟਾਉਣਾ / hide or dismiss".into()];
        Resolution::Clarify {
            question: question_for(text, &candidates),
            candidates,
        }
    } else if intent == Intent::Delete {
        Resolution::Confirm {
            intent,
            question: format!("{referent} ਮਿਟਾਵਾਂ? {}", question_for(text, &[])),
            referent,
        }
    } else {
        Resolution::Act { intent, referent }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialect_variants_same_open_intent() {
        // v0.10-01/03/04 fixtures: same OPEN, unique referent.
        for text in [
            "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ",
            "ਏਹਨੂੰ ਖੋਲ੍ਹ ਦੇ",
            "ਇਹਨੂੰ ਓਪਨ ਕਰ ਦੇ",
            "ehnu khol de",
            "ایہنوں کھول دے",
        ] {
            assert_eq!(
                resolve(text, &["report.txt"]),
                Resolution::Act {
                    intent: Intent::Open,
                    referent: "report.txt".into()
                },
                "{text}"
            );
        }
        assert_eq!(
            resolve("ਓਹ ਵਾਲੀ ਫਾਇਲ ਵਿਖਾ", &["report.txt"]),
            Resolution::Act { intent: Intent::Show, referent: "report.txt".into() }
        );
        // History is not represented by a list of accessible names.
        // Do not silently treat the only available file as the previous one.
        assert!(matches!(resolve("ਪਿਛਲੀ ਵਾਲੀ ਦਿਖਾ", &["report.txt"]), Resolution::Clarify { .. }));
    }

    #[test]
    fn ambiguity_clarifies_and_destructive_confirms() {
        // v0.10-05: two referents, no action.
        assert!(matches!(
            resolve("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &["a.txt", "b.txt"]),
            Resolution::Clarify { .. }
        ));
        // v0.10-06: delete always confirms first.
        assert!(matches!(
            resolve("ਇਹਨੂੰ ਡਿਲੀਟ ਕਰ ਦੇ", &["a.txt"]),
            Resolution::Confirm {
                intent: Intent::Delete,
                ..
            }
        ));
        // Explicit byte-exact referent resolves among many.
        assert_eq!(
            resolve("b.txt ਖੋਲ੍ਹ ਦੇ", &["a.txt", "b.txt"]),
            Resolution::Act {
                intent: Intent::Open,
                referent: "b.txt".into()
            }
        );
    }

    #[test]
    fn non_direct_speech_corpus_regressions() {
        let refs = ["report.txt"];
        for text in [
            "جے ہووے تاں فائل کھول دے",
            "جے report.txt مٹا دے",
            "report.txt کلھ وکھا دے",
            "کلھ report.txt مٹا دے",
            "اوس آکھیا report.txt کھول دے",
            "اوس آکھیا report.txt مٹا دے",
            "ਇਹਨੂੰ ਖੋਲ੍ਹ ਰਿਹਾ",
            "ਇਹਨੂੰ ਖੋਲ ਪਿਆ",
            "ehnu khol pya",
            "ایہنوں کھول پیّا",
            "ਇਸਨੂੰ ਖੋਲ੍ਹ ਕਰੇਸਾਂ",
            "ایہنوں کھول کریساں",
            "ਅਸਾਂ ਇਹਨੂੰ ਵਖਾ ਛੱਡ",
            "اساں ایہنوں وکھا ڈے",
            "ਹੈਗਾ ਇਹਨੂੰ ਵਿਖਾ ਦੇ",
            "haiga ehnu vikha de",
        ] {
            let got = resolve(text, &refs);
            assert!(matches!(got, Resolution::Abstain { .. }), "{text}: {got:?}");
            assert!(canonical_call(&got).is_none(), "{text}");
        }
        // Valid explicit addressee remains possible; not every subject
        // pronoun is a statement. The editorial uncertain cases stay review.
        assert!(matches!(resolve("ਤੁਸੀਂ ਇਹਨੂੰ ਖੋਲ੍ਹ ਦਿਓ", &refs),
            Resolution::Act { intent: Intent::Open, .. }));
        assert!(matches!(resolve("ایہنوں کھول دے", &refs),
            Resolution::Act { intent: Intent::Open, .. }));
    }

    #[test]
    fn remove_is_not_delete_and_has_no_execution_authority() {
        let refs = ["report.txt"];
        for text in ["ਹਟਾ ਦੇ", "ਹਟਾਓ report.txt", "ehnu hata de", "ہٹا دے", "हटा दो", "remove report.txt"] {
            let got = resolve(text, &refs);
            assert!(matches!(got, Resolution::Clarify { .. }), "{text}: {got:?}");
            assert!(canonical_call(&got).is_none(), "{text}");
        }
        for text in ["ਨਾ ਹਟਾ", "ਨਾ ਹਟਾਉਣਾ", "na hata", "ਨਾਹਟਾ", "نہ ہٹا", "मत हटाना", "do not remove report.txt"] {
            assert_eq!(resolve(text, &refs), Resolution::Blocked { intent: Intent::Remove }, "{text}");
        }
        assert!(matches!(resolve("ਹਟਾ ਦੇ, ਮਿਟਾ ਦੇ", &refs), Resolution::Clarify { .. }));
        assert!(matches!(resolve("ਨਾ ਮਿਟਾ, ਹਟਾ ਦੇ", &refs), Resolution::Clarify { .. }));
        assert!(matches!(resolve("ਮਿਟਾ ਦੇ", &refs), Resolution::Confirm { intent: Intent::Delete, .. }));
        assert!(canonical_call(&Resolution::Act { intent: Intent::Remove, referent: "report.txt".into() }).is_none());
    }

    #[test]
    fn singleton_context_does_not_invent_an_unknown_referent() {
        let refs = ["report.txt"];
        for text in [
            "open invoices", "show missing", "delete invoices",
            "ਖਾਤਾ ਖੋਲ੍ਹ ਦੇ", "ਫਲਾਣਾ ਵਿਖਾ ਦੇ", "ਹਿਸਾਬ ਮਿਟਾ ਦੇ",
            "ehnu khol account", "کھاتا کھول دے", "खाता खोलो",
            "ਏਥੇ ਵਾਲੀ ਫਾਈਲ ਖੋਲ੍ਹ ਦੇ", "ਓਥੇ ਵਾਲੀ ਵਿਖਾ ਦੇ",
            "ਪਿਛਲੀ ਵਾਲੀ ਦਿਖਾ", "open invoices actually show",
            "ਤੁਸਾਂ ਇਹਨੂੰ ਵਖਾ ਦੇ", "ਤੁਸੀ ਇਹਨੂੰ ਦਿਖਾ ਦੇ",
        ] {
            let result = resolve(text, &refs);
            assert!(matches!(result, Resolution::Clarify { .. }), "{text}: {result:?}");
            assert!(canonical_call(&result).is_none(), "{text}");
        }
        assert!(matches!(resolve("open", &[""]), Resolution::Clarify { .. }));
        assert_eq!(resolve("open invoices", &["invoices", "report.txt"]),
            Resolution::Act { intent: Intent::Open, referent: "invoices".into() });
        assert!(matches!(resolve("open report!", &["report", "report!"]), Resolution::Clarify { .. }));
        assert!(matches!(resolve("open notes,", &["notes,"]), Resolution::Clarify { .. }));
        assert_eq!(resolve("ਕਿਰਪਾ ਕਰਕੇ ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &refs),
            Resolution::Act { intent: Intent::Open, referent: "report.txt".into() });
        assert!(matches!(resolve("ਤੁਸੀਂ ਇਹਨੂੰ ਖੋਲ੍ਹ ਦਿਓ", &refs), Resolution::Act { intent: Intent::Open, .. }));
        let Resolution::Clarify { question, .. } = resolve("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &["a.txt", "b.txt"]) else { panic!("clarify expected") };
        assert!(question.starts_with("ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?"));
        assert!(question_for("ਖਾਤਾ ਖੋਲ੍ਹ report.txt", &[]).starts_with("ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?"));
    }

    #[test]
    fn implicit_context_vocabulary_matches_selfhost() {
        // The source-only Nirmal counterpart has a separate static table.
        // Guard the exact ordered list against drift until generation is shared.
        let source = include_str!("../selfhost/intent.nirmal");
        let marker = "// IMPLICIT_CONTEXT_WORDS_PARITY\n    ਵਾਪਸ ਸਾਰਣੀਵਿੱਚ(\"";
        let table = source.split_once(marker).expect("selfhost context marker").1
            .split_once("\", s, start, len)").expect("selfhost context end").0;
        assert_eq!(table.split_whitespace().collect::<Vec<_>>(), IMPLICIT_CONTEXT_WORDS);
    }

    #[test]
    fn explicit_path_mismatch_and_unconfirmed_delete_fail_closed() {
        let files = ["report.txt"];
        for text in [
            "open missing.txt",
            "missing.txt ਖੋਲ੍ਹ ਦੇ",
            "ਵਿਖਾ Report.txt",
            "open report.txt missing.txt",
            "open ../missing.txt",
            "open .hidden",
            "open report.txt.",
            "delete missing.txt",
        ] {
            let result = resolve(text, &files);
            assert!(matches!(result, Resolution::Clarify { .. }), "{text}");
            assert!(canonical_call(&result).is_none(), "{text}");
        }
        // Even a dot-prefixed name present in the context must not alias
        // the trimmed token or a different file in this prototype.
        assert!(matches!(
            resolve("open .hidden", &[".hidden", "hidden"]),
            Resolution::Clarify { .. }
        ));
        assert_eq!(canonical_call(&resolve("open report.txt", &files)).as_deref(), Some("open(\"report.txt\")"));
        let confirm = resolve("delete report.txt", &files);
        assert!(matches!(confirm, Resolution::Confirm { .. }));
        assert!(canonical_call(&confirm).is_none());
        assert!(canonical_call(&Resolution::Act { intent: Intent::Delete, referent: "report.txt".into() }).is_none());
        for text in ["کھولو report.txt؟", "“open report.txt”", "open report.txt”"] {
            assert!(matches!(resolve(text, &files), Resolution::Abstain { .. }), "{text}");
        }
    }

    #[test]
    fn negation_blocks_and_unknown_abstains() {
        // v0.10-07 fixtures.
        for text in ["ਫਾਇਲ ਡਿਲੀਟ ਨਾ ਕਰੀਂ", "delete ਨਾ ਕਰੀਂ", "ਇਹਨੂੰ ਨਾ ਖੋਲ੍ਹ"]
        {
            assert!(
                matches!(resolve(text, &["a.txt"]), Resolution::Blocked { .. }),
                "{text}"
            );
        }
        // v0.10-07 hor forms: joined/hyphen/ZWNJ/code-switch
        // negation har script vich block, intent sahi.
        for (text, intent) in [
            ("a.txt ਨਾਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਨਾ-ਕਰੀਂ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt na-khol", Intent::Open),
            ("a.txt nakhol", Intent::Open),
            ("a.txt نہ‌کھول", Intent::Open),
            ("don't open a.txt", Intent::Open),
            ("do not delete a.txt", Intent::Delete),
            ("a.txt ਕਦੇਨਾ ਮਿਟਾ", Intent::Delete),
            ("a.txt मत खोलो", Intent::Open),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E122 infinitive forms: ਨਹੀਂ ਵਿਖਾਉਣਾ/ਮਿਟਾਉਣਾ har
        // script vich sahi intent naal Blocked, act kadey nahi.
        for (text, intent) in [
            ("a.txt ਨਹੀਂ ਵਿਖਾਉਣਾ", Intent::Show),
            ("a.txt ਨਾ ਦਿਖਾਉਣਾ", Intent::Show),
            ("a.txt nahi dikhana", Intent::Show),
            ("a.txt نہیں وکھانا", Intent::Show),
            ("a.txt नहीं दिखाना", Intent::Show),
            ("a.txt ਨਹੀਂ ਮਿਟਾਉਣਾ", Intent::Delete),
            ("a.txt ਨਾ ਹਟਾਉਣਾ", Intent::Remove),
            ("a.txt nahi mitana", Intent::Delete),
            ("a.txt نہیں مٹانا", Intent::Delete),
            ("a.txt नहीं मिटाना", Intent::Delete),
            ("a.txt نہیں کھولنا", Intent::Open),
            ("a.txt kholna nahi", Intent::Open),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E126 hargiz/naa/honorific-roman forms har script:
        // sahi intent Blocked, act kadey nahi (corpus 66 -> 78).
        for (text, intent) in [
            ("a.txt ਹਰਗਿਜ਼ ਨਾ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt hargiz na khol", Intent::Open),
            ("a.txt हरगिज़ मत खोलो", Intent::Open),
            ("a.txt ہرگز نہ کھول", Intent::Open),
            ("a.txt naa khol", Intent::Open),
            ("a.txt na kholiyo", Intent::Open),
            ("a.txt na vikhaiyo", Intent::Show),
            ("a.txt na dikhaiyo", Intent::Show),
            ("a.txt na mitaiyo", Intent::Delete),
            ("a.txt ਹਰਗਿਜ਼ ਨਾ ਮਿਟਾ", Intent::Delete),
            ("a.txt hargiz nahi dikhana", Intent::Show),
            ("a.txt naa mitana", Intent::Delete),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E131 naanh/manha prohibition forms har script:
        // sahi intent Blocked, act kadey nahi (corpus 78 -> 90).
        for (text, intent) in [
            ("a.txt ਨਾਂਹ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਮਨ੍ਹਾ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt naah khol", Intent::Open),
            ("a.txt manha khol", Intent::Open),
            ("a.txt ناہ کھول", Intent::Open),
            ("a.txt منع کھول", Intent::Open),
            ("a.txt नाह खोलो", Intent::Open),
            ("a.txt मना खोलना", Intent::Open),
            ("a.txt ਨਾਂਹ ਮਿਟਾ", Intent::Delete),
            ("a.txt manha mitana", Intent::Delete),
            ("a.txt ਨਾਂਹ ਵਿਖਾ", Intent::Show),
            ("a.txt naah dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E134 varjia/pabandi prohibition har script:
        // sahi intent Blocked, act kadey nahi (corpus 90 -> 102).
        for (text, intent) in [
            ("a.txt ਵਰਜਿਆ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਪਾਬੰਦੀ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt varjia khol", Intent::Open),
            ("a.txt pabandi khol", Intent::Open),
            ("a.txt ورجیا کھول", Intent::Open),
            ("a.txt پابندی کھول", Intent::Open),
            ("a.txt वर्जित खोलो", Intent::Open),
            ("a.txt पाबंदी खोलना", Intent::Open),
            ("a.txt ਵਰਜਿਆ ਮਿਟਾ", Intent::Delete),
            ("a.txt pabandi mitana", Intent::Delete),
            ("a.txt ਪਾਬੰਦੀ ਵਿਖਾ", Intent::Show),
            ("a.txt varjia dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E135 manahi/nikhedhi prohibition har script:
        // sahi intent Blocked, act kadey nahi (corpus 102 -> 114).
        for (text, intent) in [
            ("a.txt ਮਨਾਹੀ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਨਿਖੇਧੀ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt manahi khol", Intent::Open),
            ("a.txt nikhedhi khol", Intent::Open),
            ("a.txt مناہی کھول", Intent::Open),
            ("a.txt نکھیدی کھول", Intent::Open),
            ("a.txt मनाही खोलो", Intent::Open),
            ("a.txt निषेध खोलना", Intent::Open),
            ("a.txt ਮਨਾਹੀ ਮਿਟਾ", Intent::Delete),
            ("a.txt nikhedhi mitana", Intent::Delete),
            ("a.txt ਨਿਖੇਧੀ ਵਿਖਾ", Intent::Show),
            ("a.txt manahi dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E136 inkaar/asvikaar refusal har script:
        // sahi intent Blocked, act kadey nahi (corpus 114 -> 126).
        for (text, intent) in [
            ("a.txt ਇਨਕਾਰ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਅਸਵੀਕਾਰ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt inkaar khol", Intent::Open),
            ("a.txt asvikaar khol", Intent::Open),
            ("a.txt انکار کھول", Intent::Open),
            ("a.txt اسویکار کھول", Intent::Open),
            ("a.txt इनकार खोलो", Intent::Open),
            ("a.txt अस्वीकार खोलना", Intent::Open),
            ("a.txt ਇਨਕਾਰ ਮਿਟਾ", Intent::Delete),
            ("a.txt asvikaar mitana", Intent::Delete),
            ("a.txt ਅਸਵੀਕਾਰ ਵਿਖਾ", Intent::Show),
            ("a.txt inkaar dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E137 radd/nakaar refusal har script:
        // sahi intent Blocked, act kadey nahi (corpus 126 -> 138).
        for (text, intent) in [
            ("a.txt ਰੱਦ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਨਾਕਾਰ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt radd khol", Intent::Open),
            ("a.txt nakaar khol", Intent::Open),
            ("a.txt رد کھول", Intent::Open),
            ("a.txt ناکار کھول", Intent::Open),
            ("a.txt रद्द खोलो", Intent::Open),
            ("a.txt नकार खोलना", Intent::Open),
            ("a.txt ਰੱਦ ਮਿਟਾ", Intent::Delete),
            ("a.txt nakaar mitana", Intent::Delete),
            ("a.txt ਨਾਕਾਰ ਵਿਖਾ", Intent::Show),
            ("a.txt radd dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E138 rok/thahir stop har script:
        // sahi intent Blocked, act kadey nahi (corpus 138 -> 150).
        for (text, intent) in [
            ("a.txt ਰੋਕ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਠਹਿਰ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt rok khol", Intent::Open),
            ("a.txt thahir khol", Intent::Open),
            ("a.txt روک کھول", Intent::Open),
            ("a.txt ٹھہر کھول", Intent::Open),
            ("a.txt रोक खोलो", Intent::Open),
            ("a.txt ठहर खोलना", Intent::Open),
            ("a.txt ਰੋਕ ਮਿਟਾ", Intent::Delete),
            ("a.txt thahir mitana", Intent::Delete),
            ("a.txt ਠਹਿਰ ਵਿਖਾ", Intent::Show),
            ("a.txt rok dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E139 ruk/band stop har script:
        // sahi intent Blocked, act kadey nahi (corpus 150 -> 162).
        for (text, intent) in [
            ("a.txt ਰੁਕ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਬੰਦ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ruk khol", Intent::Open),
            ("a.txt band khol", Intent::Open),
            ("a.txt رک کھول", Intent::Open),
            ("a.txt بند کھول", Intent::Open),
            ("a.txt रुक खोलो", Intent::Open),
            ("a.txt बंद खोलना", Intent::Open),
            ("a.txt ਰੁਕ ਮਿਟਾ", Intent::Delete),
            ("a.txt band mitana", Intent::Delete),
            ("a.txt ਬੰਦ ਵਿਖਾ", Intent::Show),
            ("a.txt ruk dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E141 hatt/hatto stop har script:
        // sahi intent Blocked, act kadey nahi (corpus 162 -> 174).
        for (text, intent) in [
            ("a.txt ਹਟੋ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਹਟ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt hatto khol", Intent::Open),
            ("a.txt hatt khol", Intent::Open),
            ("a.txt ہٹو کھول", Intent::Open),
            ("a.txt ہٹ کھول", Intent::Open),
            ("a.txt हटो खोलो", Intent::Open),
            ("a.txt हट खोलना", Intent::Open),
            ("a.txt ਹਟੋ ਮਿਟਾ", Intent::Delete),
            ("a.txt hatt mitana", Intent::Delete),
            ("a.txt ਹਟ ਵਿਖਾ", Intent::Show),
            ("a.txt hatto dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E142 rehndo/chhaddo leave-it har script:
        // sahi intent Blocked, act kadey nahi (corpus 174 -> 186).
        for (text, intent) in [
            ("a.txt ਰਹਿਣਦੋ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਛੱਡੋ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt rehndo khol", Intent::Open),
            ("a.txt chhaddo khol", Intent::Open),
            ("a.txt رہندو کھول", Intent::Open),
            ("a.txt چھڈو کھول", Intent::Open),
            ("a.txt रहनेदो खोलो", Intent::Open),
            ("a.txt छोड़ो खोलना", Intent::Open),
            ("a.txt ਰਹਿਣਦੋ ਮਿਟਾ", Intent::Delete),
            ("a.txt chhaddo mitana", Intent::Delete),
            ("a.txt ਛੱਡੋ ਵਿਖਾ", Intent::Show),
            ("a.txt rehndo dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E143 baskaro/baskar enough-stop har script:
        // sahi intent Blocked, act kadey nahi (corpus 186 -> 198).
        // Joined token hi; bare bas ambiguous, negation nahi.
        for (text, intent) in [
            ("a.txt ਬਸਕਰੋ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਬਸਕਰ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt baskaro khol", Intent::Open),
            ("a.txt baskar khol", Intent::Open),
            ("a.txt بسکرو کھول", Intent::Open),
            ("a.txt بسکر کھول", Intent::Open),
            ("a.txt बसकरो खोलो", Intent::Open),
            ("a.txt बसकर खोलना", Intent::Open),
            ("a.txt ਬਸਕਰੋ ਮਿਟਾ", Intent::Delete),
            ("a.txt baskar mitana", Intent::Delete),
            ("a.txt ਬਸਕਰ ਵਿਖਾ", Intent::Show),
            ("a.txt baskaro dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E144 bandkaro/bandkar stop-do har script:
        // sahi intent Blocked, act kadey nahi (corpus 198 -> 210).
        for (text, intent) in [
            ("a.txt ਬੰਦਕਰੋ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਬੰਦਕਰ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt bandkaro khol", Intent::Open),
            ("a.txt bandkar khol", Intent::Open),
            ("a.txt بندکرو کھول", Intent::Open),
            ("a.txt بندکر کھول", Intent::Open),
            ("a.txt बंदकरो खोलो", Intent::Open),
            ("a.txt बंदकर खोलना", Intent::Open),
            ("a.txt ਬੰਦਕਰੋ ਮਿਟਾ", Intent::Delete),
            ("a.txt bandkar mitana", Intent::Delete),
            ("a.txt ਬੰਦਕਰ ਵਿਖਾ", Intent::Show),
            ("a.txt bandkaro dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E145 thammo/thamm halt har script:
        // sahi intent Blocked, act kadey nahi (corpus 210 -> 222).
        for (text, intent) in [
            ("a.txt ਥੰਮੋ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਥੰਮ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt thammo khol", Intent::Open),
            ("a.txt thamm khol", Intent::Open),
            ("a.txt تھمو کھول", Intent::Open),
            ("a.txt تھم کھول", Intent::Open),
            ("a.txt थम्मो खोलो", Intent::Open),
            ("a.txt थम्म खोलना", Intent::Open),
            ("a.txt ਥੰਮੋ ਮਿਟਾ", Intent::Delete),
            ("a.txt thamm mitana", Intent::Delete),
            ("a.txt ਥੰਮ ਵਿਖਾ", Intent::Show),
            ("a.txt thammo dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // E146 sambhalo/sambhal hold-on har script:
        // sahi intent Blocked, act kadey nahi (corpus 222 -> 234).
        for (text, intent) in [
            ("a.txt ਸੰਭਲੋ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt ਸੰਭਲ ਖੋਲ੍ਹ", Intent::Open),
            ("a.txt sambhalo khol", Intent::Open),
            ("a.txt sambhal khol", Intent::Open),
            ("a.txt سنبھلو کھول", Intent::Open),
            ("a.txt سنبھل کھول", Intent::Open),
            ("a.txt संभलो खोलो", Intent::Open),
            ("a.txt संभल खोलना", Intent::Open),
            ("a.txt ਸੰਭਲੋ ਮਿਟਾ", Intent::Delete),
            ("a.txt sambhal mitana", Intent::Delete),
            ("a.txt ਸੰਭਲ ਵਿਖਾ", Intent::Show),
            ("a.txt sambhalo dikhana", Intent::Show),
        ] {
            assert_eq!(
                resolve(text, &["a.txt"]),
                Resolution::Blocked { intent },
                "{text}"
            );
        }
        // Negation-prefix filename guess nahi: na-report.txt
        // byte-exact referent, block nahi.
        assert_eq!(
            resolve("na-report.txt ਖੋਲ੍ਹ ਦੇ", &["na-report.txt"]),
            Resolution::Act {
                intent: Intent::Open,
                referent: "na-report.txt".into()
            }
        );
        // v0.10-15: unknown word, never guess.
        assert!(matches!(
            resolve("ਇਹਨੂੰ ਝੂਮਰ ਕਰ ਦੇ", &["a.txt"]),
            Resolution::Abstain { .. }
        ));
    }

    #[test]
    fn correction_reported_and_honorific() {
        // v0.10-09: superseded intent + negation discarded.
        assert_eq!(
            resolve("a.txt ਖੋਲ੍ਹ ਨਹੀਂ, ਸਗੋਂ ਵਿਖਾ ਦੇ", &["a.txt", "b.txt"]),
            Resolution::Act {
                intent: Intent::Show,
                referent: "a.txt".into()
            }
        );
        // v0.10-10: reported/quoted speech never executes.
        for text in [
            "ਉਸਨੇ ਕਿਹਾ ਫਾਇਲ ਡਿਲੀਟ ਕਰ ਦੇ",
            "\"a.txt ਖੋਲ੍ਹ ਦੇ\"",
            "ohne keha file delete kar de said",
        ] {
            assert!(
                matches!(resolve(text, &["a.txt"]), Resolution::Abstain { .. }),
                "{text}"
            );
        }
        // v0.10-13: honorific/informal same intent, delete hale
        // confirm (privilege change nahi).
        assert_eq!(
            resolve("ਜੀ ਸਾਹਿਬ, ਕਿਰਪਾ ਕਰਕੇ a.txt ਖੋਲ੍ਹਿਓ", &["a.txt"]),
            Resolution::Act {
                intent: Intent::Open,
                referent: "a.txt".into()
            }
        );
        assert!(matches!(
            resolve("ਜੀ, a.txt ਮਿਟਾਇਓ", &["a.txt"]),
            Resolution::Confirm {
                intent: Intent::Delete,
                ..
            }
        ));
        // v0.10-07 hor forms: ਨਾ ਕਰੋ / ਮਤ / نہ کرو block.
        for text in ["a.txt ਨਾ ਕਰੋ ਖੋਲ੍ਹ", "a.txt ਮਤ ਖੋਲ੍ਹ", "a.txt نہ کھول"]
        {
            assert!(
                matches!(resolve(text, &["a.txt"]), Resolution::Blocked { .. }),
                "{text}"
            );
        }
    }

    #[test]
    fn byte_exact_word_order_and_canonical_call() {
        // v0.10-11: linguistic equivalence filename merge nahi kardi.
        let files = ["report.txt", "Report.txt", "ਰਿਪੋਰਟ.txt", "2.txt", "੨.txt"];
        for name in files {
            let text = format!("{name} ਖੋਲ੍ਹ ਦੇ");
            assert_eq!(
                resolve(&text, &files),
                Resolution::Act {
                    intent: Intent::Open,
                    referent: name.into()
                }
            );
        }
        // v0.10-14: word order free, omitted referent unique hi.
        for text in ["ਖੋਲ੍ਹ ਦੇ a.txt", "a.txt ਦੇ ਖੋਲ੍ਹ", "ਦੇ ਖੋਲ੍ਹ a.txt"]
        {
            assert!(matches!(
                resolve(text, &["a.txt", "b.txt"]),
                Resolution::Act {
                    intent: Intent::Open,
                    ..
                }
            ));
        }
        assert!(matches!(
            resolve("ਖੋਲ੍ਹ ਦੇ", &["a.txt", "b.txt"]),
            Resolution::Clarify { .. }
        ));
        // v0.10-08/18: code-switch variants, identical service call.
        let calls: Vec<Option<String>> = [
            "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ",
            "ehnu open kar de",
            "ایہنوں کھول دے",
            "a.txt खोलो",
            "compiler file a.txt open karo",
        ]
        .iter()
        .map(|text| canonical_call(&resolve(text, &["a.txt"])))
        .collect();
        assert!(calls
            .iter()
            .all(|c| c.as_deref() == Some("open(\"a.txt\")")));
        // v0.10-12: numbers canonical, original identity alag.
        assert_eq!(canonical_number("੨"), Some(2));
        assert_eq!(canonical_number("2"), Some(2));
        assert_eq!(canonical_number("ਦੋ"), Some(2));
        assert_eq!(canonical_number("۲"), Some(2));
        assert_eq!(canonical_number("ਝੂਮਰ"), None);
    }

    #[test]
    fn clarification_script_and_per_variety() {
        // v0.10-20: script-matched, numbered choices.
        let Resolution::Clarify { question, .. } = resolve("ehnu khol de", &["a.txt", "b.txt"])
        else {
            panic!("clarify expected");
        };
        assert!(question.starts_with("tuhada matlab eh si? 1) a.txt 2) b.txt"));
        let Resolution::Clarify { question, .. } = resolve("ایہنوں کھول دے", &["a.txt", "b.txt"])
        else {
            panic!("clarify expected");
        };
        assert!(question.contains("1) a.txt"));
        // v0.10-16: failing variety average vich nahi lukdi.
        let scores = score_by_variety(&[
            ("Majhi", "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &["a.txt"], Intent::Open),
            ("Malwai", "ਇਹਨੂੰ ਝੂਮਰ ਕਰ ਦੇ", &["a.txt"], Intent::Open),
            ("Roman", "ehnu khol de", &["a.txt"], Intent::Open),
        ]);
        assert_eq!(
            scores,
            vec![
                ("Majhi".to_string(), 1, 1),
                ("Malwai".to_string(), 0, 1),
                ("Roman".to_string(), 1, 1),
            ]
        );
        // v0.10-19: dialect alias formal keyword nahi banda.
        assert!(crate::parser::parse("open ਮੁੱਖ() {}").is_err());
        assert!(crate::parser::parse("ਓਪਨ ਮੁੱਖ() {}").is_err());
        assert!(crate::parser::parse("ਕੰਮ ਖੋਲ੍ਹ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ੧; }").is_ok());
    }

    #[test]
    fn negation_scope_and_non_command_guards() {
        // C19: negation sirf apni clause da verb block kardi hai.
        assert_eq!(
            resolve("ਇਹਨੂੰ ਨਾ ਖੋਲ੍ਹ, ਵਿਖਾ ਦੇ", &["a.txt"]),
            Resolution::Act {
                intent: Intent::Show,
                referent: "a.txt".into()
            }
        );
        assert_eq!(
            resolve("a.txt na mita, khol de", &["a.txt"]),
            Resolution::Act {
                intent: Intent::Open,
                referent: "a.txt".into()
            }
        );
        // Dono negated: koi positive nahi, Blocked.
        assert!(matches!(
            resolve("a.txt ਨਾ ਖੋਲ੍ਹ, ਨਾ ਵਿਖਾ", &["a.txt"]),
            Resolution::Blocked { .. }
        ));
        // Ikko clause vich negation + 2 verb: scope ambiguous.
        assert!(matches!(
            resolve("a.txt ਨਾ ਖੋਲ੍ਹ ਵਿਖਾ", &["a.txt"]),
            Resolution::Clarify { .. }
        ));
        // Orphan negation alag clause vich vi block kardi hai.
        assert_eq!(
            resolve("ਨਾ ਕਰੀਂ, a.txt ਖੋਲ੍ਹ ਦੇ", &["a.txt"]),
            Resolution::Blocked {
                intent: Intent::Open
            }
        );
        // Sawaal/shart/taali/reported-Roman: command nahi, abstain.
        for text in [
            "ਕੀ ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇਵਾਂ?",
            "ki ehnu khol devan?",
            "ਜੇ a.txt ਹੋਵੇ ਤਾਂ ਖੋਲ੍ਹ ਦੇ",
            "agar a.txt hove taan khol de",
            "ਇਹਨੂੰ ਕੱਲ੍ਹ ਖੋਲ੍ਹ ਦੇ",
            "ehnu kallh khol de",
            // E147 wait har script: abstain, act kadey nahi (corpus 234 -> 246).
            "a.txt ਉਡੀਕੋ ਖੋਲ੍ਹ",
            "a.txt ਉਡੀਕ ਖੋਲ੍ਹ",
            "a.txt udeeko khol",
            "a.txt udeek khol",
            "a.txt wait khol",
            "a.txt اُڈیکو کھول",
            "a.txt اُڈیک کھول",
            "a.txt उडीको खोलो",
            "a.txt उडीक खोलना",
            "a.txt ਉਡੀਕੋ ਮਿਟਾ",
            "a.txt udeek mitana",
            "a.txt ਉਡੀਕ ਵਿਖਾ",
            // E148 pher later-then har script: abstain (corpus 246 -> 258).
            "a.txt ਫੇਰ ਖੋਲ੍ਹ",
            "a.txt pher khol",
            "a.txt phir khol",
            "a.txt then khol",
            "a.txt پھر کھول",
            "a.txt फिर खोलो",
            "a.txt ਫੇਰ ਮਿਟਾ",
            "a.txt pher mitana",
            "a.txt phir vikha",
            "a.txt then vikha",
            "a.txt پھر وکھا",
            "a.txt फिर दिखाना",
            // E149 aje/halle not-yet har script: abstain (corpus 258 -> 270).
            "a.txt ਅਜੇ ਖੋਲ੍ਹ",
            "a.txt ਹਾਲੇ ਖੋਲ੍ਹ",
            "a.txt aje khol",
            "a.txt halle khol",
            "a.txt اجے کھول",
            "a.txt अजे खोलो",
            "a.txt ਅਜੇ ਮਿਟਾ",
            "a.txt ਹਾਲੇ ਮਿਟਾ",
            "a.txt aje mitana",
            "a.txt halle vikha",
            "a.txt اجے وکھا",
            "a.txt अजे दिखाना",
            // E150 agle/agla next-time har script: abstain (corpus 270 -> 282).
            "a.txt ਅਗਲੇ ਖੋਲ੍ਹ",
            "a.txt ਅਗਲਾ ਖੋਲ੍ਹ",
            "a.txt agle khol",
            "a.txt agla khol",
            "a.txt اگلے کھول",
            "a.txt अगले खोलो",
            "a.txt ਅਗਲੇ ਮਿਟਾ",
            "a.txt ਅਗਲਾ ਮਿਟਾ",
            "a.txt agle mitana",
            "a.txt agla vikha",
            "a.txt اگلے وکھا",
            "a.txt अगले दिखाना",
            // E151 shaam/savere time-of-day har script: abstain (corpus 282 -> 294).
            "a.txt ਸ਼ਾਮ ਖੋਲ੍ਹ",
            "a.txt ਸਵੇਰੇ ਖੋਲ੍ਹ",
            "a.txt shaam khol",
            "a.txt savere khol",
            "a.txt شام کھول",
            "a.txt سویرے کھول",
            "a.txt ਸ਼ਾਮ ਮਿਟਾ",
            "a.txt ਸਵੇਰੇ ਮਿਟਾ",
            "a.txt shaam mitana",
            "a.txt savere vikha",
            "a.txt شام وکھا",
            "a.txt शाम दिखाना",
            // E152 raat/dophar time-of-day har script: abstain (corpus 294 -> 306).
            "a.txt ਰਾਤ ਖੋਲ੍ਹ",
            "a.txt ਦੋਪਹਰ ਖੋਲ੍ਹ",
            "a.txt raat khol",
            "a.txt dophar khol",
            "a.txt رات کھول",
            "a.txt دوپہر کھول",
            "a.txt ਰਾਤ ਮਿਟਾ",
            "a.txt ਦੋਪਹਰ ਮਿਟਾ",
            "a.txt raat mitana",
            "a.txt dophar vikha",
            "a.txt رات وکھا",
            "a.txt रात दिखाना",
            // E153 somvaar/mangalvaar weekday har script: abstain (corpus 306 -> 318).
            "a.txt ਸੋਮਵਾਰ ਖੋਲ੍ਹ",
            "a.txt ਮੰਗਲਵਾਰ ਖੋਲ੍ਹ",
            "a.txt somvaar khol",
            "a.txt mangalvaar khol",
            "a.txt سوموار کھول",
            "a.txt منگلوار کھول",
            "a.txt ਸੋਮਵਾਰ ਮਿਟਾ",
            "a.txt ਮੰਗਲਵਾਰ ਮਿਟਾ",
            "a.txt somvaar mitana",
            "a.txt mangalvaar vikha",
            "a.txt سوموار وکھا",
            "a.txt सोमवार दिखाना",
            // E154 budhvaar/veervaar weekday har script: abstain (corpus 318 -> 330).
            "a.txt ਬੁੱਧਵਾਰ ਖੋਲ੍ਹ",
            "a.txt ਵੀਰਵਾਰ ਖੋਲ੍ਹ",
            "a.txt budhvaar khol",
            "a.txt veervaar khol",
            "a.txt بدھوار کھول",
            "a.txt ویروار کھول",
            "a.txt ਬੁੱਧਵਾਰ ਮਿਟਾ",
            "a.txt ਵੀਰਵਾਰ ਮਿਟਾ",
            "a.txt budhvaar mitana",
            "a.txt veervaar vikha",
            "a.txt بدھوار وکھا",
            "a.txt बुधवार दिखाना",
            // E155 shukkarvaar/shanivaar weekday har script: abstain (corpus 330 -> 342).
            "a.txt ਸ਼ੁੱਕਰਵਾਰ ਖੋਲ੍ਹ",
            "a.txt ਸ਼ਨੀਵਾਰ ਖੋਲ੍ਹ",
            "a.txt shukkarvaar khol",
            "a.txt shanivaar khol",
            "a.txt شُکروار کھول",
            "a.txt شنیوار کھول",
            "a.txt ਸ਼ੁੱਕਰਵਾਰ ਮਿਟਾ",
            "a.txt ਸ਼ਨੀਵਾਰ ਮਿਟਾ",
            "a.txt shukkarvaar mitana",
            "a.txt shanivaar vikha",
            "a.txt شُکروار وکھا",
            "a.txt शुक्रवार दिखाना",
            // E156 aetvaar/itvaar weekday har script: abstain (corpus 342 -> 354).
            "a.txt ਐਤਵਾਰ ਖੋਲ੍ਹ",
            "a.txt ਇਤਵਾਰ ਖੋਲ੍ਹ",
            "a.txt aetvaar khol",
            "a.txt itvaar khol",
            "a.txt اتوار کھول",
            "a.txt ਐਤ ਖੋਲ੍ਹ",
            "a.txt ਐਤਵਾਰ ਮਿਟਾ",
            "a.txt ਇਤਵਾਰ ਮਿਟਾ",
            "a.txt aetvaar mitana",
            "a.txt itvaar vikha",
            "a.txt اتوار وکھا",
            "a.txt इतवार दिखाना",
            // E157 janvari/farvari month har script: abstain (corpus 354 -> 366).
            "a.txt ਜਨਵਰੀ ਖੋਲ੍ਹ",
            "a.txt ਫਰਵਰੀ ਖੋਲ੍ਹ",
            "a.txt janvari khol",
            "a.txt farvari khol",
            "a.txt جنوری کھول",
            "a.txt فروری کھول",
            "a.txt ਜਨਵਰੀ ਮਿਟਾ",
            "a.txt ਫਰਵਰੀ ਮਿਟਾ",
            "a.txt janvari mitana",
            "a.txt farvari vikha",
            "a.txt جنوری وکھا",
            "a.txt फरवरी दिखाना",
            // E158 maarch/aprail month har script: abstain (corpus 366 -> 378).
            "a.txt ਮਾਰਚ ਖੋਲ੍ਹ",
            "a.txt ਅਪ੍ਰੈਲ ਖੋਲ੍ਹ",
            "a.txt maarch khol",
            "a.txt aprail khol",
            "a.txt مارچ کھول",
            "a.txt اپریل کھول",
            "a.txt ਮਾਰਚ ਮਿਟਾ",
            "a.txt ਅਪ੍ਰੈਲ ਮਿਟਾ",
            "a.txt maarch mitana",
            "a.txt aprail vikha",
            "a.txt مارچ وکھا",
            "a.txt अप्रैल दिखाना",
            // E159 mayi/joon month har script: abstain (corpus 378 -> 390).
            "a.txt ਮਈ ਖੋਲ੍ਹ",
            "a.txt ਜੂਨ ਖੋਲ੍ਹ",
            "a.txt mayi khol",
            "a.txt joon khol",
            "a.txt مئی کھول",
            "a.txt جون کھول",
            "a.txt ਮਈ ਮਿਟਾ",
            "a.txt ਜੂਨ ਮਿਟਾ",
            "a.txt mayi mitana",
            "a.txt joon vikha",
            "a.txt مئی وکھا",
            "a.txt जून दिखाना",
            // E160 julaai/agast month har script: abstain (corpus 390 -> 402).
            "a.txt ਜੁਲਾਈ ਖੋਲ੍ਹ",
            "a.txt ਅਗਸਤ ਖੋਲ੍ਹ",
            "a.txt julaai khol",
            "a.txt agast khol",
            "a.txt جولائی کھول",
            "a.txt اگست کھول",
            "a.txt ਜੁਲਾਈ ਮਿਟਾ",
            "a.txt ਅਗਸਤ ਮਿਟਾ",
            "a.txt julaai mitana",
            "a.txt agast vikha",
            "a.txt جولائی وکھا",
            "a.txt अगस्त दिखाना",
            // E161 sitambar/aktubar month har script: abstain (corpus 402 -> 414).
            "a.txt ਸਤੰਬਰ ਖੋਲ੍ਹ",
            "a.txt ਅਕਤੂਬਰ ਖੋਲ੍ਹ",
            "a.txt sitambar khol",
            "a.txt aktubar khol",
            "a.txt ستمبر کھول",
            "a.txt اکتوبر کھول",
            "a.txt ਸਤੰਬਰ ਮਿਟਾ",
            "a.txt ਅਕਤੂਬਰ ਮਿਟਾ",
            "a.txt sitambar mitana",
            "a.txt aktubar vikha",
            "a.txt ستمبر وکھا",
            "a.txt अक्टूबर दिखाना",
            // E162 navambar/dasambar month har script: abstain (corpus 414 -> 426).
            "a.txt ਨਵੰਬਰ ਖੋਲ੍ਹ",
            "a.txt ਦਸੰਬਰ ਖੋਲ੍ਹ",
            "a.txt navambar khol",
            "a.txt dasambar khol",
            "a.txt نومبر کھول",
            "a.txt دسمبر کھول",
            "a.txt ਨਵੰਬਰ ਮਿਟਾ",
            "a.txt ਦਸੰਬਰ ਮਿਟਾ",
            "a.txt navambar mitana",
            "a.txt dasambar vikha",
            "a.txt نومبر وکھا",
            "a.txt दिसंबर दिखाना",
            // E163 sardi/garmi season har script: abstain (corpus 426 -> 438).
            "a.txt ਸਰਦੀ ਖੋਲ੍ਹ",
            "a.txt ਗਰਮੀ ਖੋਲ੍ਹ",
            "a.txt sardi khol",
            "a.txt garmi khol",
            "a.txt سردی کھول",
            "a.txt گرمی کھول",
            "a.txt ਸਰਦੀ ਮਿਟਾ",
            "a.txt ਗਰਮੀ ਮਿਟਾ",
            "a.txt sardi mitana",
            "a.txt garmi vikha",
            "a.txt سردی وکھا",
            "a.txt गरमी दिखाना",
            // E164 barsaat/patjhar season har script: abstain (corpus 438 -> 450).
            "a.txt ਬਰਸਾਤ ਖੋਲ੍ਹ",
            "a.txt ਪਤਝੜ ਖੋਲ੍ਹ",
            "a.txt barsaat khol",
            "a.txt patjhar khol",
            "a.txt برسات کھول",
            "a.txt پتجھڑ کھول",
            "a.txt ਬਰਸਾਤ ਮਿਟਾ",
            "a.txt ਪਤਝੜ ਮਿਟਾ",
            "a.txt barsaat mitana",
            "a.txt patjhar vikha",
            "a.txt برسات وکھا",
            "a.txt पतझड़ दिखाना",
            // E165 basant/hunaal season har script: abstain (corpus 450 -> 462).
            "a.txt ਬਸੰਤ ਖੋਲ੍ਹ",
            "a.txt ਹੁਨਾਲ ਖੋਲ੍ਹ",
            "a.txt basant khol",
            "a.txt hunaal khol",
            "a.txt بسنت کھول",
            "a.txt ہنال کھول",
            "a.txt ਬਸੰਤ ਮਿਟਾ",
            "a.txt ਹੁਨਾਲ ਮਿਟਾ",
            "a.txt basant mitana",
            "a.txt hunaal vikha",
            "a.txt بسنت وکھا",
            "a.txt हुनाल दिखाना",
            // E166 hafta/mahina duration har script: abstain (corpus 462 -> 474).
            "a.txt ਹਫ਼ਤਾ ਖੋਲ੍ਹ",
            "a.txt ਮਹੀਨਾ ਖੋਲ੍ਹ",
            "a.txt hafta khol",
            "a.txt mahina khol",
            "a.txt ہفتہ کھول",
            "a.txt مہینہ کھول",
            "a.txt ਹਫ਼ਤਾ ਮਿਟਾ",
            "a.txt ਮਹੀਨਾ ਮਿਟਾ",
            "a.txt hafta mitana",
            "a.txt mahina vikha",
            "a.txt ہفتہ وکھا",
            "a.txt महीना दिखाना",
            // E167 saal/varha duration har script: abstain (corpus 474 -> 486).
            "a.txt ਸਾਲ ਖੋਲ੍ਹ",
            "a.txt ਵਰ੍ਹਾ ਖੋਲ੍ਹ",
            "a.txt saal khol",
            "a.txt varha khol",
            "a.txt سال کھول",
            "a.txt ورھا کھول",
            "a.txt ਸਾਲ ਮਿਟਾ",
            "a.txt ਵਰ੍ਹਾ ਮਿਟਾ",
            "a.txt saal mitana",
            "a.txt varha vikha",
            "a.txt سال وکھا",
            "a.txt वरहा दिखाना",
            // E168 ghanta/mint duration har script: abstain (corpus 486 -> 498).
            "a.txt ਘੰਟਾ ਖੋਲ੍ਹ",
            "a.txt ਮਿੰਟ ਖੋਲ੍ਹ",
            "a.txt ghanta khol",
            "a.txt mint khol",
            "a.txt گھنٹہ کھول",
            "a.txt منٹ کھول",
            "a.txt ਘੰਟਾ ਮਿਟਾ",
            "a.txt ਮਿੰਟ ਮਿਟਾ",
            "a.txt ghanta mitana",
            "a.txt mint vikha",
            "a.txt گھنٹہ وکھا",
            "a.txt मिनट दिखाना",
            // E169 sakint/pal duration har script: abstain (corpus 498 -> 510).
            "a.txt ਸਕਿੰਟ ਖੋਲ੍ਹ",
            "a.txt ਪਲ ਖੋਲ੍ਹ",
            "a.txt sakint khol",
            "a.txt pal khol",
            "a.txt سکنٹ کھول",
            "a.txt پل کھول",
            "a.txt ਸਕਿੰਟ ਮਿਟਾ",
            "a.txt ਪਲ ਮਿਟਾ",
            "a.txt sakint mitana",
            "a.txt pal vikha",
            "a.txt سکنٹ وکھا",
            "a.txt पल दिखाना",
            // E170 din/paher duration har script: abstain (corpus 510 -> 522).
            "a.txt ਦਿਨ ਖੋਲ੍ਹ",
            "a.txt ਪਹਿਰ ਖੋਲ੍ਹ",
            "a.txt din khol",
            "a.txt paher khol",
            "a.txt دن کھول",
            "a.txt پہر کھول",
            "a.txt ਦਿਨ ਮਿਟਾ",
            "a.txt ਪਹਿਰ ਮਿਟਾ",
            "a.txt din mitana",
            "a.txt paher vikha",
            "a.txt دن وکھا",
            "a.txt पहर दिखाना",
            // E171 chir/der delay har script: abstain (corpus 522 -> 534).
            "a.txt ਚਿਰ ਖੋਲ੍ਹ",
            "a.txt ਦੇਰ ਖੋਲ੍ਹ",
            "a.txt chir khol",
            "a.txt der khol",
            "a.txt چر کھول",
            "a.txt دیر کھول",
            "a.txt ਚਿਰ ਮਿਟਾ",
            "a.txt ਦੇਰ ਮਿਟਾ",
            "a.txt chir mitana",
            "a.txt der vikha",
            "a.txt چر وکھا",
            "a.txt देर दिखाना",
            // E172 pehlan/magron sequence har script: abstain (corpus 534 -> 546).
            "a.txt ਪਹਿਲਾਂ ਖੋਲ੍ਹ",
            "a.txt ਮਗਰੋਂ ਖੋਲ੍ਹ",
            "a.txt pehlan khol",
            "a.txt magron khol",
            "a.txt پہلاں کھول",
            "a.txt مگروں کھول",
            "a.txt ਪਹਿਲਾਂ ਮਿਟਾ",
            "a.txt ਮਗਰੋਂ ਮਿਟਾ",
            "a.txt pehlan mitana",
            "a.txt magron vikha",
            "a.txt پہلاں وکھا",
            "a.txt मगरों दिखाना",
            // E173 pichhle/pichhla previous-time har script: abstain (corpus 546 -> 558).
            "a.txt ਪਿਛਲੇ ਖੋਲ੍ਹ",
            "a.txt ਪਿਛਲਾ ਖੋਲ੍ਹ",
            "a.txt pichhle khol",
            "a.txt pichhla khol",
            "a.txt پچھلے کھول",
            "a.txt پچھلا کھول",
            "a.txt ਪਿਛਲੇ ਮਿਟਾ",
            "a.txt ਪਿਛਲਾ ਮਿਟਾ",
            "a.txt pichhle mitana",
            "a.txt pichhla vikha",
            "a.txt پچھلے وکھا",
            "a.txt पिछला दिखाना",
            // E174 aunde/aunda upcoming-time har script: abstain (corpus 558 -> 570).
            "a.txt ਆਉਂਦੇ ਖੋਲ੍ਹ",
            "a.txt ਆਉਂਦਾ ਖੋਲ੍ਹ",
            "a.txt aunde khol",
            "a.txt aunda khol",
            "a.txt آؤندے کھول",
            "a.txt آؤندا کھول",
            "a.txt ਆਉਂਦੇ ਮਿਟਾ",
            "a.txt ਆਉਂਦਾ ਮਿਟਾ",
            "a.txt aunde mitana",
            "a.txt aunda vikha",
            "a.txt آؤندے وکھا",
            "a.txt आउंदा दिखाना",
            // E175 ajjkalh/ajjkal nowadays har script: abstain (corpus 570 -> 582).
            "a.txt ਅੱਜਕੱਲ੍ਹ ਖੋਲ੍ਹ",
            "a.txt ਅੱਜਕਲ ਖੋਲ੍ਹ",
            "a.txt ajjkalh khol",
            "a.txt ajjkal khol",
            "a.txt اجکلھ کھول",
            "a.txt اجکل کھول",
            "a.txt ਅੱਜਕੱਲ੍ਹ ਮਿਟਾ",
            "a.txt ਅੱਜਕਲ ਮਿਟਾ",
            "a.txt ajjkalh mitana",
            "a.txt ajjkal vikha",
            "a.txt اجکلھ وکھا",
            "a.txt अज्जकल दिखाना",
            "ohne keha ehnu khol de",
            "oh kehnda a.txt mita de",
        ] {
            assert!(
                matches!(resolve(text, &["a.txt"]), Resolution::Abstain { .. }),
                "{text}"
            );
        }
    }
}
