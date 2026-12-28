//! Multi-language word banks, Dr. Doom vocabulary, POV pronouns, and ASCII transliteration.

use crate::data::strip_vi_char;

/// Individual generator languages selectable as a bitmask in Settings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum LanguageId {
    English = 0,
    Vietnamese = 1,
    British = 2,
    Japanese = 3,
    Korean = 4,
    Chinese = 5,
    French = 6,
    German = 7,
    Spanish = 8,
    Italian = 9,
    Portuguese = 10,
    Russian = 11,
    Greek = 12,
    Arabic = 13,
    Hindi = 14,
    Thai = 15,
    Latin = 16,
    Polish = 17,
}

impl LanguageId {
    pub const COUNT: usize = 18;

    pub const ALL: [LanguageId; Self::COUNT] = [
        Self::English,
        Self::Vietnamese,
        Self::British,
        Self::Japanese,
        Self::Korean,
        Self::Chinese,
        Self::French,
        Self::German,
        Self::Spanish,
        Self::Italian,
        Self::Portuguese,
        Self::Russian,
        Self::Greek,
        Self::Arabic,
        Self::Hindi,
        Self::Thai,
        Self::Latin,
        Self::Polish,
    ];

    pub const DEFAULT_MASK: u32 = 1u32 << (Self::English as u8);

    #[inline]
    pub const fn bit(self) -> u32 {
        1u32 << (self as u8)
    }

    pub const fn all_mask() -> u32 {
        (1u32 << Self::COUNT) - 1
    }

    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Vietnamese => "vi",
            Self::British => "uk",
            Self::Japanese => "ja",
            Self::Korean => "ko",
            Self::Chinese => "zh",
            Self::French => "fr",
            Self::German => "de",
            Self::Spanish => "es",
            Self::Italian => "it",
            Self::Portuguese => "pt",
            Self::Russian => "ru",
            Self::Greek => "el",
            Self::Arabic => "ar",
            Self::Hindi => "hi",
            Self::Thai => "th",
            Self::Latin => "la",
            Self::Polish => "pl",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Vietnamese => "Vietnamese",
            Self::British => "British (Posh)",
            Self::Japanese => "Japanese",
            Self::Korean => "Korean",
            Self::Chinese => "Chinese",
            Self::French => "French",
            Self::German => "German",
            Self::Spanish => "Spanish",
            Self::Italian => "Italian",
            Self::Portuguese => "Portuguese",
            Self::Russian => "Russian",
            Self::Greek => "Greek",
            Self::Arabic => "Arabic",
            Self::Hindi => "Hindi",
            Self::Thai => "Thai",
            Self::Latin => "Latin",
            Self::Polish => "Polish",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_ascii_lowercase().as_str() {
            "en" | "eng" | "english" => Some(Self::English),
            "vi" | "vn" | "viet" | "vietnamese" => Some(Self::Vietnamese),
            "uk" | "gb" | "british" | "posh" => Some(Self::British),
            "ja" | "jp" | "japanese" => Some(Self::Japanese),
            "ko" | "kr" | "korean" => Some(Self::Korean),
            "zh" | "cn" | "chinese" | "mandarin" => Some(Self::Chinese),
            "fr" | "french" => Some(Self::French),
            "de" | "german" => Some(Self::German),
            "es" | "spanish" => Some(Self::Spanish),
            "it" | "italian" => Some(Self::Italian),
            "pt" | "portuguese" => Some(Self::Portuguese),
            "ru" | "russian" => Some(Self::Russian),
            "el" | "gr" | "greek" => Some(Self::Greek),
            "ar" | "arabic" => Some(Self::Arabic),
            "hi" | "hindi" => Some(Self::Hindi),
            "th" | "thai" => Some(Self::Thai),
            "la" | "latin" => Some(Self::Latin),
            "pl" | "polish" => Some(Self::Polish),
            _ => None,
        }
    }

    pub fn first_person_pronouns(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::English | Self::British => &[
                ("I", "I"), ("me", "me"), ("my", "my"), ("mine", "mine"), ("myself", "myself"),
            ],
            Self::Vietnamese => &[
                ("tôi", "toi"), ("mình", "minh"), ("tớ", "to"), ("ta", "ta"), ("bản thân", "ban than"),
            ],
            Self::Japanese => &[
                ("私", "watashi"), ("俺", "ore"), ("僕", "boku"), ("我", "ware"), ("自分", "jibun"),
            ],
            Self::Korean => &[
                ("나", "na"), ("저", "jeo"), ("내", "nae"), ("제", "je"), ("자신", "jasin"),
            ],
            Self::Chinese => &[
                ("我", "wo"), ("我的", "wo de"), ("本人", "benren"), ("咱", "zan"), ("自己", "ziji"),
            ],
            Self::French => &[
                ("je", "je"), ("moi", "moi"), ("mon", "mon"), ("ma", "ma"), ("mes", "mes"),
            ],
            Self::German => &[
                ("ich", "ich"), ("mir", "mir"), ("mich", "mich"), ("mein", "mein"), ("meine", "meine"),
            ],
            Self::Spanish => &[
                ("yo", "yo"), ("mí", "mi"), ("mi", "mi"), ("mío", "mio"), ("me", "me"),
            ],
            Self::Italian => &[
                ("io", "io"), ("me", "me"), ("mio", "mio"), ("mia", "mia"), ("miei", "miei"),
            ],
            Self::Portuguese => &[
                ("eu", "eu"), ("meu", "meu"), ("minha", "minha"), ("mim", "mim"), ("comigo", "comigo"),
            ],
            Self::Russian => &[
                ("я", "ya"), ("меня", "menya"), ("мне", "mne"), ("мой", "moy"), ("моя", "moya"),
            ],
            Self::Greek => &[
                ("εγώ", "ego"), ("μου", "mou"), ("με", "me"), ("εμένα", "emena"), ("δικό", "diko"),
            ],
            Self::Arabic => &[
                ("أنا", "ana"), ("لي", "li"), ("نفسي", "nafsi"), ("خاصتي", "khasati"),
            ],
            Self::Hindi => &[
                ("मैं", "main"), ("मेरा", "mera"), ("मुझे", "mujhe"), ("मेरी", "meri"),
            ],
            Self::Thai => &[
                ("ฉัน", "chan"), ("ผม", "phom"), ("ของฉัน", "khong chan"), ("ข้า", "kha"),
            ],
            Self::Latin => &[
                ("ego", "ego"), ("me", "me"), ("mihi", "mihi"), ("meus", "meus"), ("mei", "mei"),
            ],
            Self::Polish => &[
                ("ja", "ja"), ("mnie", "mnie"), ("mi", "mi"), ("mój", "moj"), ("moja", "moja"),
            ],
        }
    }

    pub fn third_person_fallbacks(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::English | Self::British => &[("he", "he"), ("she", "she"), ("they", "they"), ("them", "them")],
            Self::Vietnamese => &[("hắn", "han"), ("y", "y"), ("họ", "ho"), ("người đó", "nguoi do")],
            Self::Japanese => &[("彼", "kare"), ("彼女", "kanojo"), ("あの人", "ano hito")],
            Self::Korean => &[("그", "geu"), ("그녀", "geunyeo"), ("그들", "geudeul")],
            Self::Chinese => &[("他", "ta"), ("她", "ta"), ("他们", "tamen")],
            Self::French => &[("il", "il"), ("elle", "elle"), ("lui", "lui"), ("eux", "eux")],
            Self::German => &[("er", "er"), ("sie", "sie"), ("ihm", "ihm"), ("ihr", "ihr")],
            Self::Spanish => &[("él", "el"), ("ella", "ella"), ("ellos", "ellos")],
            Self::Italian => &[("lui", "lui"), ("lei", "lei"), ("loro", "loro")],
            Self::Portuguese => &[("ele", "ele"), ("ela", "ela"), ("eles", "eles")],
            Self::Russian => &[("он", "on"), ("она", "ona"), ("они", "oni")],
            Self::Greek => &[("αυτός", "aftos"), ("αυτή", "afti"), ("αυτοί", "aftoi")],
            Self::Arabic => &[("هو", "huwa"), ("هي", "hiya"), ("هم", "hum")],
            Self::Hindi => &[("वह", "vah"), ("वे", "ve"), ("उसने", "usne")],
            Self::Thai => &[("เขา", "khao"), ("เธอ", "thoe"), ("พวกเขา", "phuak khao")],
            Self::Latin => &[("ille", "ille"), ("illa", "illa"), ("is", "is"), ("ei", "ei")],
            Self::Polish => &[("on", "on"), ("ona", "ona"), ("oni", "oni")],
        }
    }
}

/// Dr. Doom vocabulary pool used when the "Dr. Doom Style" option is enabled.
pub const DR_DOOM_WORDS: &[&str] = &[
    "DOOM", "Doom", "Latveria", "Latverian", "monarch", "sovereign", "imperious", "sorcery",
    "titanium", "gauntlet", "armor", "citadel", "throne", "decree", "edict", "subjugate",
    "annihilate", "obliterate", "conquer", "vanquish", "dominion", "supremacy", "absolute",
    "inevitable", "foolish", "pathetic", "insolent", "peasant", "mortal", "insect", "tremble",
    "kneel", "grovel", "bow", "submit", "unrivaled", "supreme", "genius", "intellect",
    "perfection", "destiny", "doombot", "fortress", "iron", "mask", "cloak", "emerald", "mystic",
    "arcane", "dimension", "cosmos", "reality", "temporal", "machine", "plasma", "energy",
    "shield", "beneath", "worthy", "unworthy", "wrath", "vengeance", "merciless", "tyrant",
    "ruler", "emperor", "overlord", "dynasty", "castle", "crown", "scepter", "glory", "triumph",
    "cataclysm", "oblivion", "eternal", "immortal", "invincible", "flawless", "brilliant",
    "majesty", "command", "obey", "defy", "dare", "silence", "enough", "ridiculous", "trivial",
    "childish", "feeble", "weak", "pitiful", "Richards", "Reed", "Fool", "Bah", "Hmph",
    "incompetent", "inferior", "mediocre", "unmatched", "unyielding", "inexorable", "ascendant",
    "omnipotent", "legion", "empire", "diplomatic", "immunity", "will", "fate", "judgment",
    "verdict", "execution", "crushed", "shattered", "conquered", "reign", "thrall", "vassal",
    "pity", "scorn", "contempt", "magnificence", "brilliance", "craft", "science", "magic",
    "mastery", "beyond", "mere", "trifle", "presume", "audacity", "hubris", "witness", "behold",
];

/// Japanese words paired with Hepburn Romaji: (native, romaji).
pub const JA_WORDS: &[(&str, &str)] = &[
    ("世界", "sekai"), ("未来", "mirai"), ("希望", "kibou"), ("記憶", "kioku"), ("夢", "yume"),
    ("光", "hikari"), ("影", "kage"), ("風", "kaze"), ("空", "sora"), ("海", "umi"),
    ("山", "yama"), ("川", "kawa"), ("森", "mori"), ("花", "hana"), ("雪", "yuki"),
    ("雨", "ame"), ("星", "hoshi"), ("月", "tsuki"), ("太陽", "taiyou"), ("夜", "yoru"),
    ("朝", "asa"), ("時間", "jikan"), ("永遠", "eien"), ("運命", "unmei"), ("自由", "jiyuu"),
    ("平和", "heiwa"), ("勇気", "yuuki"), ("力", "chikara"), ("心", "kokoro"), ("魂", "tamashii"),
    ("剣", "ken"), ("盾", "tate"), ("城", "shiro"), ("王", "ou"), ("騎士", "kishi"),
    ("忍者", "ninja"), ("侍", "samurai"), ("魔法", "mahou"), ("伝説", "densetsu"), ("竜", "ryuu"),
    ("猫", "neko"), ("犬", "inu"), ("狐", "kitsune"), ("狼", "ookami"), ("鳥", "tori"),
    ("桜", "sakura"), ("炎", "honoo"), ("雷", "kaminari"), ("氷", "koori"), ("大地", "daichi"),
    ("音楽", "ongaku"), ("物語", "monogatari"), ("冒険", "bouken"), ("秘密", "himitsu"), ("真実", "shinjitsu"),
    ("幻想", "gensou"), ("奇跡", "kiseki"), ("約束", "yakusoku"), ("絆", "kizuna"), ("笑顔", "egao"),
    ("涙", "namida"), ("静寂", "seijaku"), ("嵐", "arashi"), ("虹", "niji"), ("霧", "kiri"),
    ("食べる", "taberu"), ("飲む", "nomu"), ("走る", "hashiru"), ("飛ぶ", "tobu"), ("見る", "miru"),
    ("聞く", "kiku"), ("話す", "hanasu"), ("書く", "kaku"), ("読む", "yomu"), ("作る", "tsukuru"),
    ("守る", "mamoru"), ("戦う", "tatakau"), ("笑う", "warau"), ("泣く", "naku"), ("歌う", "utau"),
    ("美しい", "utsukushii"), ("強い", "tsuyoi"), ("速い", "hayai"), ("静か", "shizuka"), ("熱い", "atsui"),
    ("冷たい", "tsumetai"), ("新しい", "atarashii"), ("古い", "furui"), ("大きい", "ookii"), ("小さい", "chiisai"),
    ("不思議", "fushigi"), ("最強", "saikyou"), ("天才", "tensai"), ("革命", "kakumei"), ("宇宙", "uchuu"),
    ("科学", "kagaku"), ("電子", "denshi"), ("回路", "kairo"), ("仮想", "kasou"), ("暗号", "angou"),
    ("ラーメン", "ramen"), ("寿司", "sushi"), ("お茶", "ocha"), ("東京", "toukyou"), ("京都", "kyouto"),
    ("すごい", "sugoi"), ("やばい", "yabai"), ("かわいい", "kawaii"), ("かっこいい", "kakkoii"), ("ありがとう", "arigatou"),
    ("こんにちは", "konnichiwa"), ("さようなら", "sayounara"), ("おはよう", "ohayou"), ("なるほど", "naruhodo"),
];

/// Korean words paired with Revised Romanization: (native, romanized).
pub const KO_WORDS: &[(&str, &str)] = &[
    ("세계", "segye"), ("미래", "mirae"), ("희망", "huimang"), ("기억", "gieok"), ("꿈", "kkum"),
    ("빛", "bit"), ("그림자", "geurimja"), ("바람", "baram"), ("하늘", "haneul"), ("바다", "bada"),
    ("산", "san"), ("강", "gang"), ("숲", "sup"), ("꽃", "kkot"), ("눈", "nun"),
    ("비", "bi"), ("별", "byeol"), ("달", "dal"), ("태양", "taeyang"), ("밤", "bam"),
    ("아침", "achim"), ("시간", "sigan"), ("영원", "yeongwon"), ("운명", "unmyeong"), ("자유", "jayu"),
    ("평화", "pyeonghwa"), ("용기", "yonggi"), ("힘", "him"), ("마음", "maeum"), ("영혼", "yeonghon"),
    ("사랑", "sarang"), ("행복", "haengbok"), ("미소", "miso"), ("눈물", "nunmul"), ("약속", "yaksok"),
    ("전설", "jeonseol"), ("비밀", "bimil"), ("진실", "jinsil"), ("기적", "gijeok"), ("여행", "yeohaeng"),
    ("음악", "eumak"), ("이야기", "iyagi"), ("노래", "norae"), ("별빛", "byeolbit"), ("폭풍", "pokpung"),
    ("불꽃", "bulkkot"), ("번개", "beongae"), ("얼음", "eoreum"), ("안개", "angae"), ("무지개", "mujigae"),
    ("고양이", "goyangi"), ("강아지", "gangaji"), ("호랑이", "horangi"), ("여우", "yeou"), ("늑대", "neukdae"),
    ("용", "yong"), ("왕", "wang"), ("성", "seong"), ("기사", "gisa"), ("마법", "mabeop"),
    ("우주", "uju"), ("과학", "gwahak"), ("기술", "gisul"), ("컴퓨터", "keompyuteo"), ("코드", "kodeu"),
    ("김치", "gimchi"), ("비빔밥", "bibimbap"), ("커피", "keopi"), ("서울", "seoul"), ("부산", "busan"),
    ("친구", "chingu"), ("가족", "gajok"), ("학교", "hakgyo"), ("도시", "dosi"), ("길", "gil"),
    ("먹다", "meokda"), ("마시다", "masida"), ("달리다", "dallida"), ("보다", "boda"), ("듣다", "deutda"),
    ("말하다", "malhada"), ("쓰다", "sseuda"), ("읽다", "ikda"), ("웃다", "utda"), ("자다", "jada"),
    ("아름답다", "areumdapda"), ("강하다", "ganghada"), ("빠르다", "ppareuda"), ("조용하다", "joyonghada"),
    ("새롭다", "saeropda"), ("대박", "daebak"), ("최고", "choego"), ("천재", "cheonjae"), ("감사", "gamsa"),
    ("안녕", "annyeong"), ("진짜", "jinjja"), ("완전", "wanjeon"), ("멋지다", "meotjida"), ("신기하다", "singihada"),
];

/// Chinese (Mandarin) words paired with Pinyin: (native, pinyin).
pub const ZH_WORDS: &[(&str, &str)] = &[
    ("世界", "shijie"), ("未来", "weilai"), ("希望", "xiwang"), ("记忆", "jiyi"), ("梦想", "mengxiang"),
    ("光明", "guangming"), ("阴影", "yinying"), ("风", "feng"), ("天空", "tiankong"), ("海洋", "haiyang"),
    ("山", "shan"), ("河流", "heliu"), ("森林", "senlin"), ("花", "hua"), ("雪", "xue"),
    ("雨", "yu"), ("星星", "xingxing"), ("月亮", "yueliang"), ("太阳", "taiyang"), ("夜晚", "yewan"),
    ("早晨", "zaochen"), ("时间", "shijian"), ("永恒", "yongheng"), ("命运", "mingyun"), ("自由", "ziyou"),
    ("和平", "heping"), ("勇气", "yongqi"), ("力量", "liliang"), ("心灵", "xinling"), ("灵魂", "linghun"),
    ("龙", "long"), ("凤凰", "fenghuang"), ("皇帝", "huangdi"), ("城堡", "chengbao"), ("利剑", "lijian"),
    ("魔法", "mofa"), ("传说", "chuanshuo"), ("秘密", "mimi"), ("真理", "zhenli"), ("奇迹", "qiji"),
    ("宇宙", "yuzhou"), ("星辰", "xingchen"), ("银河", "yinhe"), ("风暴", "fengbao"), ("闪电", "shandian"),
    ("火焰", "huoyan"), ("冰霜", "bingshuang"), ("彩虹", "caihong"), ("迷雾", "miwu"), ("沉默", "chenmo"),
    ("音乐", "yinyue"), ("故事", "gushi"), ("冒险", "maoxian"), ("旅程", "lvcheng"), ("微笑", "weixiao"),
    ("猫", "mao"), ("狗", "gou"), ("老虎", "laohu"), ("狼", "lang"), ("狐狸", "huli"),
    ("熊猫", "xiongmao"), ("茶", "cha"), ("面条", "miantiao"), ("米饭", "mifan"), ("北京", "beijing"),
    ("上海", "shanghai"), ("城市", "chengshi"), ("道路", "daolu"), ("朋友", "pengyou"), ("家庭", "jiating"),
    ("科学", "kexue"), ("技术", "jishu"), ("电脑", "diannao"), ("代码", "daima"), ("网络", "wangluo"),
    ("算法", "suanfa"), ("密码", "mima"), ("能量", "nengliang"), ("速度", "sudu"), ("智慧", "zhihui"),
    ("天才", "tiancai"), ("完美", "wanmei"), ("强大", "qiangda"), ("神秘", "shenmi"), ("美丽", "meili"),
    ("你好", "nihao"), ("谢谢", "xiexie"), ("再见", "zaijian"), ("厉害", "lihai"), ("非常", "feichang"),
    ("当然", "dangran"), ("可能", "keneng"), ("虽然", "suiran"), ("因为", "yinwei"), ("所以", "suoyi"),
];

/// French vocabulary.
pub const FR_WORDS: &[&str] = &[
    "bonjour", "merci", "beaucoup", "monde", "avenir", "espoir", "rêve", "lumière", "ombre",
    "vent", "ciel", "mer", "montagne", "forêt", "fleur", "neige", "pluie", "étoile", "lune",
    "soleil", "nuit", "matin", "temps", "éternité", "destin", "liberté", "paix", "courage",
    "force", "cœur", "âme", "amour", "bonheur", "sourire", "secret", "vérité", "miracle",
    "légende", "voyage", "musique", "histoire", "aventure", "château", "couronne", "royaume",
    "chevalier", "magie", "dragon", "chat", "chien", "loup", "renard", "oiseau", "café",
    "croissant", "fromage", "baguette", "chocolat", "ville", "rue", "pont", "jardin", "palais",
    "magnifique", "splendide", "élégant", "mystérieux", "incroyable", "extraordinaire", "rapide",
    "silencieux", "puissant", "brillant", "éclatant", "parfait", "absurde", "formidable",
    "déjà", "jamais", "toujours", "encore", "parce", "mais", "avec", "sans", "dans", "pour",
    "être", "avoir", "faire", "dire", "aller", "voir", "savoir", "pouvoir", "vouloir", "venir",
    "écrire", "lire", "chanter", "danser", "rêver", "penser", "parler", "créer", "découvrir",
    "révolution", "philosophie", "système", "énergie", "galaxie", "infini", "paradoxe", "chaos",
    "génie", "victoire", "gloire", "empire", "trône", "épée", "flamme", "orage", "brume",
    "lumineux", "français", "paris", "voilà", "franchement", "vraiment", "peut-être", "alors",
];

/// German vocabulary.
pub const DE_WORDS: &[&str] = &[
    "welt", "zukunft", "hoffnung", "traum", "licht", "schatten", "wind", "himmel", "meer",
    "berg", "wald", "blume", "schnee", "regen", "stern", "mond", "sonne", "nacht", "morgen",
    "zeit", "ewigkeit", "schicksal", "freiheit", "frieden", "mut", "kraft", "herz", "seele",
    "liebe", "glück", "lächeln", "geheimnis", "wahrheit", "wunder", "legende", "reise", "musik",
    "geschichte", "abenteuer", "schloss", "krone", "königreich", "ritter", "magie", "drache",
    "katze", "hund", "wolf", "fuchs", "vogel", "kaffee", "brot", "käse", "stadt", "straße",
    "brücke", "garten", "palast", "wunderbar", "großartig", "schön", "stark", "schnell", "leise",
    "laut", "heiß", "kalt", "neu", "alt", "groß", "klein", "dunkel", "hell", "perfekt", "verrückt",
    "unglaublich", "geheimnisvoll", "mächtig", "ewig", "absolut", "genie", "sieg", "ruhm",
    "imperium", "thron", "schwert", "flamme", "sturm", "nebel", "donner", "blitz", "feuer",
    "wasser", "erde", "luft", "raum", "kosmos", "wissenschaft", "technik", "rechner", "system",
    "maschine", "straße", "größe", "spaß", "überhaupt", "natürlich", "vielleicht", "immer",
    "niemals", "schon", "noch", "aber", "oder", "und", "weil", "wenn", "mit", "ohne", "durch",
    "gehen", "sehen", "denken", "machen", "wissen", "können", "wollen", "kommen", "bleiben",
    "schreiben", "lesen", "spielen", "singen", "tanzen", "schlafen", "träumen", "kämpfen",
    "schmetterling", "kummerspeck", "fernweh", "zeitgeist", "wanderlust", "schadenfreude",
    "weltanschauung", "doppelgänger", "blitzkrieg", "götterdämmerung", "überraschung", "fröhlich",
];

/// Spanish vocabulary.
pub const ES_WORDS: &[&str] = &[
    "hola", "gracias", "mundo", "futuro", "esperanza", "sueño", "luz", "sombra", "viento",
    "cielo", "mar", "montaña", "bosque", "flor", "nieve", "lluvia", "estrella", "luna", "sol",
    "noche", "mañana", "tiempo", "eternidad", "destino", "libertad", "paz", "coraje", "fuerza",
    "corazón", "alma", "amor", "alegría", "sonrisa", "secreto", "verdad", "milagro", "leyenda",
    "viaje", "música", "historia", "aventura", "castillo", "corona", "reino", "caballero",
    "magia", "dragón", "gato", "perro", "lobo", "zorro", "pájaro", "café", "pan", "queso",
    "ciudad", "calle", "puente", "jardín", "palacio", "hermoso", "fuerte", "rápido", "silencio",
    "oscuro", "brillante", "perfecto", "loco", "increíble", "misterioso", "poderoso", "eterno",
    "fuego", "agua", "tierra", "tormenta", "relámpago", "trueno", "niebla", "arcoíris", "espada",
    "escudo", "victoria", "gloria", "imperio", "trono", "genio", "revolución", "ciencia",
    "universo", "estrella", "energía", "código", "sistema", "máquina", "pensamiento", "recuerdo",
    "siempre", "nunca", "ahora", "después", "antes", "pero", "porque", "aunque", "con", "sin",
    "vivir", "sentir", "mirar", "hablar", "escribir", "cantar", "bailar", "correr", "volar",
    "soñar", "crear", "luchar", "ganar", "amar", "descubrir", "cambiar", "recordar", "imaginar",
    "niño", "año", "españa", "corazón", "canción", "pasión", "emoción", "ilusión", "razón",
    "fantástico", "espectacular", "maravilloso", "extraño", "valiente", "sabio", "libre",
];

/// Italian vocabulary.
pub const IT_WORDS: &[&str] = &[
    "ciao", "grazie", "mondo", "futuro", "speranza", "sogno", "luce", "ombra", "vento", "cielo",
    "mare", "montagna", "foresta", "fiore", "neve", "pioggia", "stella", "luna", "sole", "notte",
    "mattina", "tempo", "eternità", "destino", "libertà", "pace", "coraggio", "forza", "cuore",
    "anima", "amore", "gioia", "sorriso", "segreto", "verità", "miracolo", "leggenda", "viaggio",
    "musica", "storia", "avventura", "castello", "corona", "regno", "cavaliere", "magia", "drago",
    "gatto", "cane", "lupo", "volpe", "uccello", "caffè", "pizza", "pasta", "gelato", "città",
    "strada", "ponte", "giardino", "palazzo", "bellissimo", "meraviglioso", "forte", "veloce",
    "silenzioso", "oscuro", "brillante", "perfetto", "pazzo", "incredibile", "misterioso",
    "potente", "eterno", "fuoco", "acqua", "terra", "tempesta", "fulmine", "tuono", "nebbia",
    "arcobaleno", "spada", "scudo", "vittoria", "gloria", "impero", "trono", "genio", "scienza",
    "universo", "energia", "codice", "sistema", "pensiero", "ricordo", "sempre", "mai", "adesso",
    "perché", "sempre", "vivere", "sentire", "guardare", "parlare", "scrivere", "cantare",
    "ballare", "correre", "volare", "sognare", "creare", "amare", "scoprire", "roma", "venezia",
    "firenze", "magnifico", "splendido", "fantastico", "passione", "emozione", "virtù", "libertà",
];

/// Portuguese vocabulary.
pub const PT_WORDS: &[&str] = &[
    "olá", "obrigado", "mundo", "futuro", "esperança", "sonho", "luz", "sombra", "vento", "céu",
    "mar", "montanha", "floresta", "flor", "neve", "chuva", "estrela", "lua", "sol", "noite",
    "manhã", "tempo", "eternidade", "destino", "liberdade", "paz", "coragem", "força", "coração",
    "alma", "amor", "alegria", "sorriso", "segredo", "verdade", "milagre", "lenda", "viagem",
    "música", "história", "aventura", "castelo", "coroa", "reino", "cavaleiro", "magia", "dragão",
    "gato", "cachorro", "lobo", "raposa", "pássaro", "café", "pão", "queijo", "cidade", "rua",
    "ponte", "jardim", "palácio", "bonito", "maravilhoso", "forte", "rápido", "silencioso",
    "escuro", "brilhante", "perfeito", "louco", "incrível", "misterioso", "poderoso", "eterno",
    "fogo", "água", "terra", "tempestade", "relâmpago", "trovão", "névoa", "saudade", "paixão",
    "emoção", "razão", "coração", "canção", "revolução", "informação", "vitória", "glória",
    "império", "trono", "gênio", "ciência", "universo", "energia", "código", "sistema", "sempre",
    "nunca", "agora", "porque", "mas", "com", "sem", "viver", "sentir", "olhar", "falar",
    "escrever", "cantar", "dançar", "correr", "voar", "sonhar", "criar", "amar", "descobrir",
    "lisboa", "brasil", "samba", "alegria", "felicidade", "mistério", "infinito", "fantástico",
];

/// Russian vocabulary (Cyrillic).
pub const RU_WORDS: &[&str] = &[
    "привет", "спасибо", "мир", "будущее", "надежда", "мечта", "свет", "тень", "ветер", "небо",
    "море", "гора", "лес", "цветок", "снег", "дождь", "звезда", "луна", "солнце", "ночь",
    "утро", "время", "вечность", "судьба", "свобода", "покой", "мужество", "сила", "сердце",
    "душа", "любовь", "радость", "улыбка", "секрет", "правда", "чудо", "легенда", "дорога",
    "музыка", "история", "город", "замок", "корона", "король", "рыцарь", "магия", "дракон",
    "кошка", "собака", "волк", "лиса", "птица", "медведь", "кофе", "хлеб", "чай", "огонь",
    "вода", "земля", "буря", "молния", "гром", "туман", "радуга", "меч", "щит", "победа",
    "слава", "империя", "трон", "гений", "наука", "космос", "звезда", "энергия", "код", "система",
    "машина", "мысль", "память", "красивый", "сильный", "быстрый", "тихий", "тёмный", "яркий",
    "вечный", "великий", "тайна", "жизнь", "всегда", "никогда", "сейчас", "потому", "однако",
    "идти", "видеть", "думать", "знать", "делать", "говорить", "писать", "читать", "петь",
    "летать", "создавать", "любить", "искать", "москва", "север", "восток", "зима", "лето",
];

/// Greek vocabulary.
pub const EL_WORDS: &[&str] = &[
    "κόσμος", "μέλλον", "ελπίδα", "όνειρο", "φως", "σκιά", "άνεμος", "ουρανός", "θάλασσα",
    "βουνό", "δάσος", "λουλούδι", "χιόνι", "βροχή", "αστέρι", "φεγγάρι", "ήλιος", "νύχτα",
    "πρωί", "χρόνος", "αιωνιότητα", "μοίρα", "ελευθερία", "ειρήνη", "θάρρος", "δύναμη",
    "καρδιά", "ψυχή", "αγάπη", "χαρά", "μυστικό", "αλήθεια", "θαύμα", "θρύλος", "ταξίδι",
    "μουσική", "ιστορία", "πόλη", "κάστρο", "στέμμα", "βασιλιάς", "μαγεία", "δράκος",
    "φωτιά", "νερό", "γη", "καταιγίδα", "αστραπή", "κεραυνός", "ομίχλη", "ξίφος", "ασπίδα",
    "νίκη", "δόξα", "αυτοκρατορία", "θρόνος", "φιλοσοφία", "επιστήμη", "σύμπαν", "ενέργεια",
    "σοφία", "λόγος", "αρχή", "τέλος", "άπειρο", "χάος", "τάξη", "μύθος", "ήρωας", "θεός",
    "αθήνα", "ελλάδα", "όμορφος", "δυνατός", "γρήγορος", "σιωπηλός", "σκοτεινός", "λαμπρός",
];

/// Arabic vocabulary paired with Latin transliteration: (native, translit).
pub const AR_WORDS: &[(&str, &str)] = &[
    ("سلام", "salam"), ("مرحبا", "marhaba"), ("شكرا", "shukran"), ("عالم", "alam"),
    ("مستقبل", "mustaqbal"), ("أمل", "amal"), ("حلم", "hulm"), ("نور", "nur"), ("ظل", "zill"),
    ("ريح", "rih"), ("سماء", "sama"), ("بحر", "bahr"), ("جبل", "jabal"), ("غابة", "ghaba"),
    ("وردة", "warda"), ("ثلج", "thalj"), ("مطر", "matar"), ("نجمة", "najma"), ("قمر", "qamar"),
    ("شمس", "shams"), ("ليل", "layl"), ("صباح", "sabah"), ("وقت", "waqt"), ("قدر", "qadar"),
    ("حرية", "hurriya"), ("شجاعة", "shaja'a"), ("قوة", "quwwa"), ("قلب", "qalb"), ("روح", "ruh"),
    ("حب", "hubb"), ("فرح", "farah"), ("سر", "sirr"), ("حقيقة", "haqiqa"), ("معجزة", "mu'jiza"),
    ("أسطورة", "ustura"), ("سفر", "safar"), ("موسيقى", "musiqa"), ("تاريخ", "tarikh"),
    ("مدينة", "madina"), ("قلعة", "qal'a"), ("تاج", "taj"), ("ملك", "malik"), ("سحر", "sihr"),
    ("نار", "nar"), ("ماء", "ma"), ("أرض", "ard"), ("عاصفة", "asifa"), ("سيف", "sayf"),
    ("نصر", "nasr"), ("مجد", "majd"), ("حكمة", "hikma"), ("علم", "ilm"), ("كون", "kawn"),
    ("طاقة", "taqa"), ("جميل", "jamil"), ("قوي", "qawi"), ("سريع", "sari"), ("عظيم", "azim"),
];

/// Hindi vocabulary paired with Latin transliteration: (native, translit).
pub const HI_WORDS: &[(&str, &str)] = &[
    ("नमस्ते", "namaste"), ("धन्यवाद", "dhanyavad"), ("दुनिया", "duniya"), ("भविष्य", "bhavishya"),
    ("आशा", "asha"), ("सपना", "sapna"), ("रोशनी", "roshni"), ("छाया", "chhaya"), ("हवा", "hawa"),
    ("आकाश", "akash"), ("समुद्र", "samudra"), ("पर्वत", "parvat"), ("जंगल", "jungle"), ("फूल", "phool"),
    ("बर्फ", "barf"), ("बारिश", "barish"), ("तारा", "tara"), ("चाँद", "chand"), ("सूरज", "suraj"),
    ("रात", "raat"), ("सुबह", "subah"), ("समय", "samay"), ("भाग्य", "bhagya"), ("आज़ादी", "azadi"),
    ("शांति", "shanti"), ("साहस", "sahas"), ("शक्ति", "shakti"), ("दिल", "dil"), ("आत्मा", "atma"),
    ("प्यार", "pyar"), ("खुशी", "khushi"), ("मुस्कान", "muskan"), ("रहस्य", "rahasya"), ("सत्य", "satya"),
    ("चमत्कार", "chamatkar"), ("कहानी", "kahani"), ("संगीत", "sangeet"), ("यात्रा", "yatra"),
    ("शहर", "shahar"), ("महल", "mahal"), ("राजा", "raja"), ("जादू", "jadu"), ("अग्नि", "agni"),
    ("पानी", "pani"), ("धरती", "dharti"), ("तूफान", "toofan"), ("विजय", "vijay"), ("ज्ञान", "gyan"),
    ("विज्ञान", "vigyan"), ("ब्रह्मांड", "brahmand"), ("ऊर्जा", "urja"), ("सुंदर", "sundar"),
    ("महान", "mahan"), ("अद्भुत", "adbhut"), ("मित्र", "mitra"), ("सपने", "sapne"),
];

/// Thai vocabulary paired with Latin transliteration: (native, translit).
pub const TH_WORDS: &[(&str, &str)] = &[
    ("สวัสดี", "sawasdee"), ("ขอบคุณ", "khobkhun"), ("โลก", "lok"), ("อนาคต", "anakhot"),
    ("ความหวัง", "khwamwang"), ("ความฝัน", "khwamfan"), ("แสง", "saeng"), ("เงา", "ngao"),
    ("ลม", "lom"), ("ท้องฟ้า", "thongfa"), ("ทะเล", "thale"), ("ภูเขา", "phukhao"),
    ("ป่า", "pa"), ("ดอกไม้", "dokmai"), ("หิมะ", "hima"), ("ฝน", "fon"), ("ดาว", "dao"),
    ("พระจันทร์", "phrachan"), ("ดวงอาทิตย์", "duangathit"), ("กลางคืน", "klangkhuen"),
    ("เช้า", "chao"), ("เวลา", "wela"), ("โชคชะตา", "chokchata"), ("เสรีภาพ", "seriphap"),
    ("สันติภาพ", "santiphap"), ("พลัง", "phalang"), ("หัวใจ", "huachai"), ("ความรัก", "khwamrak"),
    ("ความสุข", "khwamsuk"), ("รอยยิ้ม", "roiyim"), ("ความลับ", "khwamlab"), ("ความจริง", "khwamching"),
    ("ปาฏิหาริย์", "patihan"), ("ตำนาน", "tamnan"), ("ดนตรี", "dontri"), ("เมือง", "mueang"),
    ("ปราสาท", "prasat"), ("ราชา", "racha"), ("เวทมนตร์", "wetmon"), ("มังกร", "mangkon"),
    ("ไฟ", "fai"), ("น้ำ", "nam"), ("แผ่นดิน", "phaendin"), ("พายุ", "phayu"), ("สายฟ้า", "saifa"),
    ("ชัยชนะ", "chaichana"), ("ปัญญา", "panya"), ("จักรวาล", "chakkrawan"), ("สวย", "suay"),
    ("แข็งแกร่ง", "khaengkraeng"), ("เร็ว", "reo"), ("เงียบ", "ngiap"), ("เพื่อน", "phuean"),
];

/// Classical Latin vocabulary.
pub const LA_WORDS: &[&str] = &[
    "mundus", "futurum", "spes", "somnium", "lux", "umbra", "ventus", "caelum", "mare", "mons",
    "silva", "flos", "nix", "pluvia", "stella", "luna", "sol", "nox", "dies", "tempus",
    "aeternitas", "fatum", "libertas", "pax", "virtus", "fortitudo", "cor", "anima", "amor",
    "gaudium", "arcanum", "veritas", "miraculum", "fabula", "iter", "musica", "historia",
    "urbs", "arx", "corona", "rex", "imperator", "eques", "magia", "draco", "ignis", "aqua",
    "terra", "tempestas", "fulmen", "tonitrus", "nebula", "gladius", "scutum", "victoria",
    "gloria", "imperium", "solium", "ingenium", "scientia", "universum", "potentia", "sapientia",
    "ratio", "chaos", "ordo", "logos", "spiritus", "natura", "forma", "materia", "vita", "mors",
    "corpus", "mens", "vox", "nomen", "lex", "regula", "causa", "effectus", "initium", "finis",
    "magnum", "summum", "infinitum", "invictus", "immortalis", "superbus", "ferox", "audax",
    "sapienter", "semper", "numquam", "nunc", "igitur", "ergo", "tamen", "quoque", "autem",
    "carpe", "diem", "veni", "vidi", "vici", "memento", "mori", "fiat", "excelsior", "aliquid",
];

/// Polish vocabulary.
pub const PL_WORDS: &[&str] = &[
    "cześć", "dziękuję", "świat", "przyszłość", "nadzieja", "sen", "światło", "cień", "wiatr",
    "niebo", "morze", "góra", "las", "kwiat", "śnieg", "deszcz", "gwiazda", "księżyc", "słońce",
    "noc", "ranek", "czas", "wieczność", "los", "wolność", "pokój", "odwaga", "siła", "serce",
    "dusza", "miłość", "radość", "uśmiech", "tajemnica", "prawda", "cud", "legenda", "podróż",
    "muzyka", "historia", "miasto", "zamek", "korona", "król", "rycerz", "magia", "smok",
    "ogień", "woda", "ziemia", "burza", "błyskawica", "grzmot", "mgła", "tęcza", "miecz",
    "tarcza", "zwycięstwo", "chwała", "imperium", "tron", "geniusz", "nauka", "kosmos", "energia",
    "kod", "system", "myśl", "pamięć", "piękny", "silny", "szybki", "cichy", "ciemny", "jasny",
    "wieczny", "wielki", "życie", "zawsze", "nigdy", "teraz", "ponieważ", "jednak", "bardzo",
    "kot", "pies", "wilk", "lis", "ptak", "kawa", "chleb", "szczęście", "życzenie", "dłoń",
    "łódź", "źródło", "żołnierz", "żółć", "śpiew", "ćma", "gęś", "kąt", "wąż", "królik",
];

// Character pools for Random Chars mode
pub const JA_CHARS: &[char] = &[
    'あ', 'い', 'う', 'え', 'お', 'か', 'き', 'く', 'け', 'こ', 'さ', 'し', 'す', 'せ', 'そ',
    'た', 'ち', 'つ', 'て', 'と', 'な', 'に', 'ぬ', 'ね', 'の', 'は', 'ひ', 'ふ', 'へ', 'ほ',
    'ま', 'み', 'む', 'め', 'も', 'や', 'ゆ', 'よ', 'ら', 'り', 'る', 'れ', 'ろ', 'わ', 'を', 'ん',
    'ア', 'イ', 'ウ', 'エ', 'オ', 'カ', 'キ', 'ク', 'ケ', 'コ', 'サ', 'シ', 'ス', 'セ', 'ソ',
    'タ', 'チ', 'ツ', 'テ', 'ト', 'ナ', 'ニ', 'ヌ', 'ネ', 'ノ', 'ハ', 'ヒ', 'フ', 'ヘ', 'ホ',
    'マ', 'ミ', 'ム', 'メ', 'モ', 'ヤ', 'ユ', 'ヨ', 'ラ', 'リ', 'ル', 'レ', 'ロ', 'ワ', 'ヲ', 'ン',
];

pub const KO_CHARS: &[char] = &[
    '가', '나', '다', '라', '마', '바', '사', '아', '자', '차', '카', '타', '파', '하',
    '고', '노', '도', '로', '모', '보', '소', '오', '조', '초', '코', '토', '포', '호',
    '구', '누', '두', '루', '무', '부', '수', '우', '주', '추', '쿠', '투', '푸', '후',
    '기', '니', '디', '리', '미', '비', '시', '이', '지', '치', '키', '티', '피', '히',
    '한', '글', '빛', '별', '달', '꿈', '힘', '꽃', '눈', '바', '람', '산', '강', '숲', '밤',
];

pub const RU_CHARS: &[char] = &[
    'а', 'б', 'в', 'г', 'д', 'е', 'ё', 'ж', 'з', 'и', 'й', 'к', 'л', 'м', 'н', 'о', 'п', 'р',
    'с', 'т', 'у', 'ф', 'х', 'ц', 'ч', 'ш', 'щ', 'ы', 'э', 'ю', 'я',
    'А', 'Б', 'В', 'Г', 'Д', 'Е', 'Ё', 'Ж', 'З', 'И', 'Й', 'К', 'Л', 'М', 'Н', 'О', 'П', 'Р',
    'С', 'Т', 'У', 'Ф', 'Х', 'Ц', 'Ч', 'Ш', 'Щ', 'Ы', 'Э', 'Ю', 'Я',
];

pub const EL_CHARS: &[char] = &[
    'α', 'β', 'γ', 'δ', 'ε', 'ζ', 'η', 'θ', 'ι', 'κ', 'λ', 'μ', 'ν', 'ξ', 'ο', 'π', 'ρ', 'σ',
    'τ', 'υ', 'φ', 'χ', 'ψ', 'ω',
    'Α', 'Β', 'Γ', 'Δ', 'Ε', 'Ζ', 'Η', 'Θ', 'Ι', 'Κ', 'Λ', 'Μ', 'Ν', 'Ξ', 'Ο', 'Π', 'Ρ', 'Σ',
    'Τ', 'Υ', 'Φ', 'Χ', 'Ψ', 'Ω',
];

pub const FR_CHARS: &[char] = &[
    'a', 'à', 'â', 'b', 'c', 'ç', 'd', 'e', 'é', 'è', 'ê', 'ë', 'f', 'g', 'h', 'i', 'î', 'ï',
    'j', 'k', 'l', 'm', 'n', 'o', 'ô', 'p', 'q', 'r', 's', 't', 'u', 'ù', 'û', 'ü', 'v', 'w',
    'x', 'y', 'z',
];

pub const DE_CHARS: &[char] = &[
    'a', 'ä', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'ö', 'p',
    'q', 'r', 's', 'ß', 't', 'u', 'ü', 'v', 'w', 'x', 'y', 'z',
];

pub const ES_CHARS: &[char] = &[
    'a', 'á', 'b', 'c', 'd', 'e', 'é', 'f', 'g', 'h', 'i', 'í', 'j', 'k', 'l', 'm', 'n', 'ñ',
    'o', 'ó', 'p', 'q', 'r', 's', 't', 'u', 'ú', 'ü', 'v', 'w', 'x', 'y', 'z',
];

pub const PL_CHARS: &[char] = &[
    'a', 'ą', 'b', 'c', 'ć', 'd', 'e', 'ę', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'ł', 'm', 'n',
    'ń', 'o', 'ó', 'p', 'r', 's', 'ś', 't', 'u', 'w', 'y', 'z', 'ź', 'ż',
];

/// Converts a single Hangul syllable (U+AC00..=U+D7A3) to Revised Romanization ASCII.
fn hangul_to_ascii(c: char) -> Option<String> {
    let code = c as u32;
    if !(0xAC00..=0xD7A3).contains(&code) {
        return None;
    }
    const INITIALS: &[&str] = &[
        "g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t",
        "p", "h",
    ];
    const MEDIALS: &[&str] = &[
        "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo",
        "we", "wi", "yu", "eu", "ui", "i",
    ];
    const FINALS: &[&str] = &[
        "", "k", "k", "k", "n", "n", "n", "t", "l", "l", "m", "l", "l", "l", "p", "l", "m", "p",
        "p", "t", "t", "ng", "t", "t", "k", "t", "p", "t",
    ];
    let idx = code - 0xAC00;
    let init = (idx / 588) as usize;
    let med = ((idx % 588) / 28) as usize;
    let fin = (idx % 28) as usize;
    let mut s = String::with_capacity(6);
    s.push_str(INITIALS[init]);
    s.push_str(MEDIALS[med]);
    s.push_str(FINALS[fin]);
    Some(s)
}

/// Converts a Japanese Hiragana or Katakana character to Hepburn Romaji ASCII.
fn kana_to_ascii(c: char) -> Option<&'static str> {
    // Normalize Katakana (U+30A1..=U+30F6) to Hiragana (U+3041..=U+3096)
    let h = if (0x30A1..=0x30F6).contains(&(c as u32)) {
        char::from_u32(c as u32 - 0x60)?
    } else {
        c
    };
    let s = match h {
        'あ' | 'ぁ' => "a", 'い' | 'ぃ' => "i", 'う' | 'ぅ' => "u", 'え' | 'ぇ' => "e", 'お' | 'ぉ' => "o",
        'か' => "ka", 'き' => "ki", 'く' => "ku", 'け' => "ke", 'こ' => "ko",
        'が' => "ga", 'ぎ' => "gi", 'ぐ' => "gu", 'げ' => "ge", 'ご' => "go",
        'さ' => "sa", 'し' => "shi", 'す' => "su", 'せ' => "se", 'そ' => "so",
        'ざ' => "za", 'じ' => "ji", 'ず' => "zu", 'ぜ' => "ze", 'ぞ' => "zo",
        'た' => "ta", 'ち' => "chi", 'つ' => "tsu", 'て' => "te", 'と' => "to",
        'だ' => "da", 'ぢ' => "ji", 'づ' => "zu", 'で' => "de", 'ど' => "do",
        'な' => "na", 'に' => "ni", 'ぬ' => "nu", 'ね' => "ne", 'の' => "no",
        'は' => "ha", 'ひ' => "hi", 'ふ' => "fu", 'へ' => "he", 'ほ' => "ho",
        'ば' => "ba", 'び' => "bi", 'ぶ' => "bu", 'べ' => "be", 'ぼ' => "bo",
        'ぱ' => "pa", 'ぴ' => "pi", 'ぷ' => "pu", 'ぺ' => "pe", 'ぽ' => "po",
        'ま' => "ma", 'み' => "mi", 'む' => "mu", 'め' => "me", 'も' => "mo",
        'や' | 'ゃ' => "ya", 'ゆ' | 'ゅ' => "yu", 'よ' | 'ょ' => "yo",
        'ら' => "ra", 'り' => "ri", 'る' => "ru", 'れ' => "re", 'ろ' => "ro",
        'わ' | 'ゎ' => "wa", 'ゐ' => "wi", 'ゑ' => "we", 'を' => "wo", 'ん' => "n",
        'っ' => "", 'ー' => "-",
        _ => return None,
    };
    Some(s)
}

/// Converts a single character to an ASCII transliteration string (empty if unmappable non-ASCII).
pub fn char_to_ascii(c: char, out: &mut String) {
    if c.is_ascii() {
        out.push(c);
        return;
    }
    // Check Vietnamese diacritics first
    let vi = strip_vi_char(c);
    if vi.is_ascii() {
        out.push(vi);
        return;
    }
    // Hangul algorithmic decomposition
    if let Some(rom) = hangul_to_ascii(c) {
        out.push_str(&rom);
        return;
    }
    // Kana -> Hepburn Romaji
    if let Some(rom) = kana_to_ascii(c) {
        out.push_str(rom);
        return;
    }
    let mapped = match c {
        // Extended Latin (French, German, Spanish, Italian, Portuguese, Polish, Nordic, etc.)
        'ä' | 'å' | 'æ' => "a", 'Ä' | 'Å' | 'Æ' => "A",
        'ç' | 'ć' | 'č' => "c", 'Ç' | 'Ć' | 'Č' => "C",
        'ë' | 'ę' | 'ě' => "e", 'Ë' | 'Ę' | 'Ě' => "E",
        'ï' | 'î' => "i", 'Ï' | 'Î' => "I",
        'ł' => "l", 'Ł' => "L",
        'ñ' | 'ń' | 'ň' => "n", 'Ñ' | 'Ń' | 'Ň' => "N",
        'ö' | 'ø' | 'œ' => "o", 'Ö' | 'Ø' | 'Œ' => "O",
        'ü' | 'û' | 'ù' | 'ů' => "u", 'Ü' | 'Û' | 'Ù' | 'Ů' => "U",
        'ÿ' => "y", 'Ÿ' => "Y",
        'ß' => "ss", 'ẞ' => "SS",
        'ś' | 'š' | 'ş' => "s", 'Ś' | 'Š' | 'Ş' => "S",
        'ź' | 'ż' | 'ž' => "z", 'Ź' | 'Ż' | 'Ž' => "Z",
        'ř' => "r", 'Ř' => "R",
        'ť' => "t", 'Ť' => "T",
        'ď' => "d", 'Ď' => "D",
        'ğ' => "g", 'Ğ' => "G",
        // Cyrillic (Russian)
        'а' => "a", 'А' => "A", 'б' => "b", 'Б' => "B", 'в' => "v", 'В' => "V",
        'г' => "g", 'Г' => "G", 'д' => "d", 'Д' => "D", 'е' => "e", 'Е' => "E",
        'ё' => "yo", 'Ё' => "Yo", 'ж' => "zh", 'Ж' => "Zh", 'з' => "z", 'З' => "Z",
        'и' => "i", 'И' => "I", 'й' => "y", 'Й' => "Y", 'к' => "k", 'К' => "K",
        'л' => "l", 'Л' => "L", 'м' => "m", 'М' => "M", 'н' => "n", 'Н' => "N",
        'о' => "o", 'О' => "O", 'п' => "p", 'П' => "P", 'р' => "r", 'Р' => "R",
        'с' => "s", 'С' => "S", 'т' => "t", 'Т' => "T", 'у' => "u", 'У' => "U",
        'ф' => "f", 'Ф' => "F", 'х' => "kh", 'Х' => "Kh", 'ц' => "ts", 'Ц' => "Ts",
        'ч' => "ch", 'Ч' => "Ch", 'ш' => "sh", 'Ш' => "Sh", 'щ' => "shch", 'Щ' => "Shch",
        'ъ' | 'Ъ' | 'ь' | 'Ь' => "",
        'ы' => "y", 'Ы' => "Y", 'э' => "e", 'Э' => "E", 'ю' => "yu", 'Ю' => "Yu",
        'я' => "ya", 'Я' => "Ya",
        // Greek
        'α' | 'ά' => "a", 'Α' | 'Ά' => "A", 'β' => "v", 'Β' => "V",
        'γ' => "g", 'Γ' => "G", 'δ' => "d", 'Δ' => "D",
        'ε' | 'έ' => "e", 'Ε' | 'Έ' => "E", 'ζ' => "z", 'Ζ' => "Z",
        'η' | 'ή' => "i", 'Η' | 'Ή' => "I", 'θ' => "th", 'Θ' => "Th",
        'ι' | 'ί' | 'ϊ' => "i", 'Ι' | 'Ί' => "I", 'κ' => "k", 'Κ' => "K",
        'λ' => "l", 'Λ' => "L", 'μ' => "m", 'Μ' => "M",
        'ν' => "n", 'Ν' => "N", 'ξ' => "x", 'Ξ' => "X",
        'ο' | 'ό' => "o", 'Ο' | 'Ό' => "O", 'π' => "p", 'Π' => "P",
        'ρ' => "r", 'Ρ' => "R", 'σ' | 'ς' => "s", 'Σ' => "S",
        'τ' => "t", 'Τ' => "T", 'υ' | 'ύ' | 'ϋ' => "y", 'Υ' | 'Ύ' => "Y",
        'φ' => "f", 'Φ' => "F", 'χ' => "ch", 'Χ' => "Ch",
        'ψ' => "ps", 'Ψ' => "Ps", 'ω' | 'ώ' => "o", 'Ω' | 'Ώ' => "O",
        // Smart punctuation
        '“' | '”' => "\"", '‘' | '’' => "'", '–' | '—' => "-", '…' => "...",
        _ => "",
    };
    out.push_str(mapped);
}

/// Converts any string to pure ASCII unaccented English alphabet characters.
pub fn to_ascii_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        char_to_ascii(c, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_vietnamese_and_european_to_ascii() {
        assert_eq!(to_ascii_str("Tiếng Việt đắt đỏ"), "Tieng Viet dat do");
        assert_eq!(to_ascii_str("café naïve über straße niño łódź"), "cafe naive uber strasse nino lodz");
    }

    #[test]
    fn converts_cyrillic_greek_kana_hangul_to_ascii() {
        assert_eq!(to_ascii_str("привет"), "privet");
        assert_eq!(to_ascii_str("κόσμος"), "kosmos");
        assert_eq!(to_ascii_str("ありがとう"), "arigatou");
        assert_eq!(to_ascii_str("한글"), "hangeul");
        assert!(to_ascii_str("привет мир κόσμος こんにちは 한글").is_ascii());
    }
}
