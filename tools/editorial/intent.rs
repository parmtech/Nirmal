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
