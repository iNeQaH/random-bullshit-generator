use std::collections::HashSet;

use crate::data::EMOJIS;
use crate::generator::{GenConfig, PovMode};
use crate::langs::{LanguageId, to_ascii_str};
use crate::rng::Rng;

#[derive(Clone, Copy)]
struct CountNoun {
    sg: &'static str,
    pl: &'static str,
    animate: bool,
    british: bool,
    doom: bool,
}

#[derive(Clone, Copy)]
struct MassNoun {
    word: &'static str,
    british: bool,
    doom: bool,
}

#[derive(Clone, Copy)]
struct AdjEntry {
    word: &'static str,
    british: bool,
    doom: bool,
}

#[derive(Clone, Copy)]
struct AdvEntry {
    word: &'static str,
    british: bool,
    doom: bool,
}

#[derive(Clone, Copy)]
struct VerbEntry {
    base: &'static str,
    pres_3sg: &'static str,
    past: &'static str,
    past_part: &'static str,
    pres_part: &'static str,
    british: bool,
    doom: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GramPerson {
    FirstSg,
    ThirdSg,
    PluralOrSecond,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tense {
    Present,
    Past,
    FutureModal,
    PastPerfect,
    PastProg,
}

const fn cn(sg: &'static str, pl: &'static str, animate: bool, british: bool, doom: bool) -> CountNoun {
    CountNoun { sg, pl, animate, british, doom }
}

const fn mn(word: &'static str, british: bool, doom: bool) -> MassNoun {
    MassNoun { word, british, doom }
}

const fn adj(word: &'static str, british: bool, doom: bool) -> AdjEntry {
    AdjEntry { word, british, doom }
}

const fn adv(word: &'static str, british: bool, doom: bool) -> AdvEntry {
    AdvEntry { word, british, doom }
}

const fn vb(
    base: &'static str,
    pres_3sg: &'static str,
    past: &'static str,
    past_part: &'static str,
    pres_part: &'static str,
    british: bool,
    doom: bool,
) -> VerbEntry {
    VerbEntry { base, pres_3sg, past, past_part, pres_part, british, doom }
}

const COUNT_NOUNS: &[CountNoun] = &[
    // Animate agents & creatures
    cn("wizard", "wizards", true, false, false),
    cn("dragon", "dragons", true, false, false),
    cn("penguin", "penguins", true, false, false),
    cn("knight", "knights", true, false, false),
    cn("philosopher", "philosophers", true, false, false),
    cn("goblin", "goblins", true, false, false),
    cn("raccoon", "raccoons", true, false, false),
    cn("detective", "detectives", true, false, false),
    cn("owl", "owls", true, false, false),
    cn("hamster", "hamsters", true, false, false),
    cn("physicist", "physicists", true, false, false),
    cn("squirrel", "squirrels", true, false, false),
    cn("emperor", "emperors", true, false, true),
    cn("alchemist", "alchemists", true, false, false),
    cn("librarian", "librarians", true, false, false),
    cn("capybara", "capybaras", true, false, false),
    cn("octopus", "octopuses", true, false, false),
    cn("goose", "geese", true, false, false),
    cn("mouse", "mice", true, false, false),
    cn("wolf", "wolves", true, false, false),
    cn("fox", "foxes", true, false, false),
    cn("badger", "badgers", true, false, false),
    cn("platypus", "platypuses", true, false, false),
    cn("sloth", "sloths", true, false, false),
    cn("hedgehog", "hedgehogs", true, false, false),
    cn("raven", "ravens", true, false, false),
    cn("phoenix", "phoenixes", true, false, false),
    cn("unicorn", "unicorns", true, false, false),
    cn("astronaut", "astronauts", true, false, false),
    cn("programmer", "programmers", true, false, false),
    cn("architect", "architects", true, false, false),
    cn("musician", "musicians", true, false, false),
    cn("inventor", "inventors", true, false, false),
    cn("pirate", "pirates", true, false, false),
    cn("ninja", "ninjas", true, false, false),
    cn("samurai", "samurai", true, false, false),
    cn("automaton", "automatons", true, false, false),
    cn("gargoyle", "gargoyles", true, false, false),
    cn("oracle", "oracles", true, false, false),
    cn("bard", "bards", true, false, false),
    cn("earl", "earls", true, true, false),
    cn("butler", "butlers", true, true, false),
    cn("solicitor", "solicitors", true, true, false),
    cn("barrister", "barristers", true, true, false),
    cn("duchess", "duchesses", true, true, false),
    cn("gentleman", "gentlemen", true, true, false),
    cn("traveller", "travellers", true, true, false),
    cn("monarch", "monarchs", true, false, true),
    cn("peasant", "peasants", true, false, true),
    cn("overlord", "overlords", true, false, true),
    cn("doombot", "doombots", true, false, true),
    cn("sorcerer", "sorcerers", true, false, true),
    cn("tyrant", "tyrants", true, false, true),
    cn("vassal", "vassals", true, false, true),
    cn("mortal", "mortals", true, false, true),
    // Inanimate objects, tech, science & abstract countables
    cn("algorithm", "algorithms", false, false, false),
    cn("compiler", "compilers", false, false, false),
    cn("server", "servers", false, false, false),
    cn("paradox", "paradoxes", false, false, false),
    cn("hypothesis", "hypotheses", false, false, false),
    cn("galaxy", "galaxies", false, false, false),
    cn("symphony", "symphonies", false, false, false),
    cn("anomaly", "anomalies", false, false, false),
    cn("labyrinth", "labyrinths", false, false, false),
    cn("phenomenon", "phenomena", false, false, false),
    cn("matrix", "matrices", false, false, false),
    cn("vortex", "vortices", false, false, false),
    cn("firewall", "firewalls", false, false, false),
    cn("semicolon", "semicolons", false, false, false),
    cn("toaster", "toasters", false, false, false),
    cn("refrigerator", "refrigerators", false, false, false),
    cn("pineapple", "pineapples", false, false, false),
    cn("umbrella", "umbrellas", false, false, false),
    cn("teacup", "teacups", false, true, false),
    cn("waffle", "waffles", false, false, false),
    cn("turnip", "turnips", false, false, false),
    cn("marshmallow", "marshmallows", false, false, false),
    cn("chandelier", "chandeliers", false, false, false),
    cn("typewriter", "typewriters", false, false, false),
    cn("briefcase", "briefcases", false, false, false),
    cn("kettle", "kettles", false, true, false),
    cn("cactus", "cacti", false, false, false),
    cn("potato", "potatoes", false, false, false),
    cn("dumpling", "dumplings", false, false, false),
    cn("cathedral", "cathedrals", false, false, false),
    cn("lighthouse", "lighthouses", false, false, false),
    cn("telescope", "telescopes", false, false, false),
    cn("heirloom", "heirlooms", false, true, false),
    cn("hourglass", "hourglasses", false, false, false),
    cn("monocle", "monocles", false, true, false),
    cn("crumpet", "crumpets", false, true, false),
    cn("scone", "scones", false, true, false),
    cn("carriage", "carriages", false, true, false),
    cn("biscuit", "biscuits", false, true, false),
    cn("manor", "manors", false, true, false),
    cn("catalogue", "catalogues", false, true, false),
    cn("citadel", "citadels", false, false, true),
    cn("gauntlet", "gauntlets", false, false, true),
    cn("throne", "thrones", false, false, true),
    cn("fortress", "fortresses", false, false, true),
    cn("scepter", "scepters", false, false, true),
    cn("edict", "edicts", false, false, true),
    cn("decree", "decrees", false, false, true),
    cn("chronicle", "chronicles", false, false, false),
    cn("pendulum", "pendulums", false, false, false),
    cn("prism", "prisms", false, false, false),
    cn("artifact", "artifacts", false, false, false),
    cn("blueprint", "blueprints", false, false, false),
    cn("compass", "compasses", false, false, false),
    cn("keyboard", "keyboards", false, false, false),
    cn("satellite", "satellites", false, false, false),
    cn("observatory", "observatories", false, false, false),
    cn("lantern", "lanterns", false, false, false),
    cn("accordion", "accordions", false, false, false),
    cn("escalator", "escalators", false, false, false),
    cn("avocado", "avocados", false, false, false),
    cn("croissant", "croissants", false, false, false),
    cn("teapot", "teapots", false, true, false),
    cn("monolith", "monoliths", false, false, false),
    cn("hologram", "holograms", false, false, false),
    cn("equation", "equations", false, false, false),
    cn("cipher", "ciphers", false, false, false),
    cn("mirage", "mirages", false, false, false),
    cn("constellation", "constellations", false, false, false),
    cn("meteor", "meteors", false, false, false),
    cn("windmill", "windmills", false, false, false),
    cn("submarine", "submarines", false, false, false),
    cn("zeppelin", "zeppelins", false, false, false),
    cn("violin", "violins", false, false, false),
    cn("encyclopedia", "encyclopedias", false, false, false),
    cn("dictionary", "dictionaries", false, false, false),
    cn("backpack", "backpacks", false, false, false),
    cn("suitcase", "suitcases", false, false, false),
    cn("envelope", "envelopes", false, false, false),
    cn("statue", "statues", false, false, false),
    cn("mirror", "mirrors", false, false, false),
    cn("crown", "crowns", false, false, true),
    cn("banner", "banners", false, false, false),
    cn("tapestry", "tapestries", false, false, false),
    cn("portal", "portals", false, false, false),
    cn("nebula", "nebulae", false, false, false),
    cn("asteroid", "asteroids", false, false, false),
    cn("spoon", "spoons", false, false, false),
    cn("fork", "forks", false, false, false),
    cn("pillow", "pillows", false, false, false),
    cn("blanket", "blankets", false, false, false),
    cn("chimney", "chimneys", false, false, false),
    cn("bridge", "bridges", false, false, false),
    cn("tower", "towers", false, false, false),
    cn("library", "libraries", false, false, false),
];

const MASS_NOUNS: &[MassNoun] = &[
    mn("chaos", false, false),
    mn("entropy", false, false),
    mn("gravity", false, false),
    mn("starlight", false, false),
    mn("marmalade", true, false),
    mn("porridge", true, false),
    mn("tea", true, false),
    mn("coffee", false, false),
    mn("thunder", false, false),
    mn("oblivion", false, true),
    mn("serenity", false, false),
    mn("nonsense", false, false),
    mn("spaghetti", false, false),
    mn("thermodynamics", false, false),
    mn("cybernetics", false, false),
    mn("sorcery", false, true),
    mn("silence", false, false),
    mn("darkness", false, false),
    mn("electricity", false, false),
    mn("velvet", false, false),
    mn("diplomacy", true, true),
    mn("destiny", false, true),
    mn("perfection", false, true),
    mn("vengeance", false, true),
    mn("moonlight", false, false),
    mn("custard", true, false),
    mn("champagne", true, false),
    mn("etiquette", true, false),
    mn("alchemy", false, false),
    mn("nostalgia", false, false),
    mn("stardust", false, false),
    mn("logic", false, false),
    mn("bureaucracy", false, false),
    mn("curiosity", false, false),
    mn("wisdom", false, false),
    mn("courage", false, false),
    mn("magic", false, false),
    mn("fog", false, false),
    mn("frost", false, false),
    mn("music", false, false),
    mn("static", false, false),
    mn("propaganda", false, true),
    mn("supremacy", false, true),
    mn("glory", false, true),
    mn("butter", false, false),
    mn("honey", false, false),
];

const ADJECTIVES: &[AdjEntry] = &[
    adj("ancient", false, false),
    adj("honest", false, false),
    adj("ubiquitous", false, false),
    adj("euphonious", true, false),
    adj("iridescent", false, false),
    adj("invisible", false, false),
    adj("audacious", false, false),
    adj("enchanted", false, false),
    adj("unassuming", false, false),
    adj("one-eyed", false, false),
    adj("sleepy", false, false),
    adj("caffeinated", false, false),
    adj("quantum", false, false),
    adj("translucent", false, false),
    adj("crimson", false, false),
    adj("velvet", false, false),
    adj("bewildered", false, false),
    adj("philosophical", false, false),
    adj("chaotic", false, false),
    adj("polite", false, false),
    adj("stubborn", false, false),
    adj("luminous", false, false),
    adj("melancholy", false, false),
    adj("mysterious", false, false),
    adj("cosmic", false, false),
    adj("fragile", false, false),
    adj("nocturnal", false, false),
    adj("solemn", false, false),
    adj("whimsical", false, false),
    adj("soggy", false, false),
    adj("obsidian", false, false),
    adj("clockwork", false, false),
    adj("splendid", true, false),
    adj("marvellous", true, false),
    adj("impeccable", true, false),
    adj("dignified", true, false),
    adj("distinguished", true, false),
    adj("jolly", true, false),
    adj("exquisite", true, false),
    adj("chivalrous", true, false),
    adj("imperious", false, true),
    adj("pathetic", false, true),
    adj("insolent", false, true),
    adj("supreme", false, true),
    adj("merciless", false, true),
    adj("arcane", false, true),
    adj("invincible", false, true),
    adj("unrivaled", false, true),
    adj("emerald", false, true),
    adj("titanium", false, true),
    adj("flawless", false, true),
    adj("eternal", false, true),
    adj("reckless", false, false),
    adj("curious", false, false),
    adj("eccentric", false, false),
    adj("ephemeral", false, false),
    adj("radiant", false, false),
    adj("crystalline", false, false),
    adj("eloquent", false, false),
    adj("turbulent", false, false),
    adj("harmonious", false, false),
    adj("enigmatic", false, false),
    adj("restless", false, false),
    adj("ambitious", false, false),
    adj("peculiar", false, false),
    adj("ferocious", false, false),
    adj("gentle", false, false),
    adj("tiny", false, false),
    adj("gigantic", false, false),
    adj("hollow", false, false),
    adj("golden", false, false),
    adj("silver", false, false),
    adj("electric", false, false),
    adj("magnetic", false, false),
    adj("hypnotic", false, false),
    adj("dramatic", false, false),
    adj("suspicious", false, false),
    adj("overconfident", false, false),
    adj("underpaid", false, false),
    adj("unpredictable", false, false),
    adj("honourable", true, false),
    adj("delightful", true, false),
    adj("peculiarly-shaped", false, false),
    adj("rusty", false, false),
    adj("polished", false, false),
    adj("ancient", false, false),
    adj("ornate", false, false),
    adj("subterranean", false, false),
    adj("celestial", false, false),
    adj("interdimensional", false, false),
    adj("unstoppable", false, false),
    adj("forgettable", false, false),
    adj("unruly", false, false),
    adj("courageous", false, false),
    adj("clumsy", false, false),
    adj("clever", false, false),
    adj("wise", false, false),
    adj("vivid", false, false),
    adj("somber", false, false),
    adj("furious", false, false),
    adj("serene", false, false),
    adj("absurd", false, false),
    adj("elaborate", false, false),
    adj("improvised", false, false),
    adj("forgotten", false, false),
    adj("haunted", false, false),
    adj("whispering", false, false),
    adj("glowing", false, false),
    adj("wandering", false, false),
    adj("floating", false, false),
    adj("spinning", false, false),
    adj("trembling", false, false),
    adj("heroic", false, false),
    adj("unfortunate", false, false),
    adj("resourceful", false, false),
    adj("meticulous", false, false),
    adj("spontaneous", false, false),
    adj("unlicensed", false, false),
    adj("ornamental", false, false),
    adj("telepathic", false, false),
];

const MANNER_ADVS: &[AdvEntry] = &[
    adv("quietly", false, false),
    adv("suddenly", false, false),
    adv("gracefully", false, false),
    adv("reluctantly", false, false),
    adv("effortlessly", false, false),
    adv("secretly", false, false),
    adv("frantically", false, false),
    adv("meticulously", false, false),
    adv("accidentally", false, false),
    adv("boldly", false, false),
    adv("solemnly", false, false),
    adv("cheerfully", false, false),
    adv("awkwardly", false, false),
    adv("dramatically", false, false),
    adv("silently", false, false),
    adv("calmly", false, false),
    adv("gleefully", false, false),
    adv("suspiciously", false, false),
    adv("impeccably", true, false),
    adv("splendidly", true, false),
    adv("marvellously", true, false),
    adv("mercilessly", false, true),
    adv("imperiously", false, true),
    adv("triumphantly", false, true),
    adv("recklessly", false, false),
    adv("cautiously", false, false),
    adv("heroically", false, false),
    adv("mystically", false, false),
    adv("methodically", false, false),
    adv("unexpectedly", false, false),
];

const DEGREE_ADVS: &[&str] = &[
    "remarkably",
    "utterly",
    "surprisingly",
    "mildly",
    "extraordinarily",
    "unreasonably",
    "delightfully",
    "frightfully",
    "impossibly",
    "oddly",
    "genuinely",
    "absurdly",
];

const DISCOURSE_OPENERS: &[&str] = &[
    "oddly enough",
    "against all odds",
    "without any warning",
    "to everyone's astonishment",
    "in retrospect",
    "curiously",
    "for no apparent reason",
    "by pure coincidence",
    "miraculously",
    "quite frankly",
    "undoubtedly",
    "alas",
    "without hesitation",
    "strangely enough",
    "as fate would have it",
];

const TRANS_VERBS: &[VerbEntry] = &[
    vb("steal", "steals", "stole", "stolen", "stealing", false, false),
    vb("weave", "weaves", "wove", "woven", "weaving", false, false),
    vb("overthrow", "overthrows", "overthrew", "overthrown", "overthrowing", false, true),
    vb("rewrite", "rewrites", "rewrote", "rewritten", "rewriting", false, false),
    vb("forget", "forgets", "forgot", "forgotten", "forgetting", false, false),
    vb("hide", "hides", "hid", "hidden", "hiding", false, false),
    vb("choose", "chooses", "chose", "chosen", "choosing", false, false),
    vb("freeze", "freezes", "froze", "frozen", "freezing", false, false),
    vb("break", "breaks", "broke", "broken", "breaking", false, false),
    vb("build", "builds", "built", "built", "building", false, false),
    vb("find", "finds", "found", "found", "finding", false, false),
    vb("keep", "keeps", "kept", "kept", "keeping", false, false),
    vb("draw", "draws", "drew", "drawn", "drawing", false, false),
    vb("catch", "catches", "caught", "caught", "catching", false, false),
    vb("seek", "seeks", "sought", "sought", "seeking", false, false),
    vb("throw", "throws", "threw", "thrown", "throwing", false, false),
    vb("compile", "compiles", "compiled", "compiled", "compiling", false, false),
    vb("debug", "debugs", "debugged", "debugged", "debugging", false, false),
    vb("refactor", "refactors", "refactored", "refactored", "refactoring", false, false),
    vb("encrypt", "encrypts", "encrypted", "encrypted", "encrypting", false, false),
    vb("decode", "decodes", "decoded", "decoded", "decoding", false, false),
    vb("devour", "devours", "devoured", "devoured", "devouring", false, false),
    vb("summon", "summons", "summoned", "summoned", "summoning", false, true),
    vb("banish", "banishes", "banished", "banished", "banishing", false, true),
    vb("calibrate", "calibrates", "calibrated", "calibrated", "calibrating", false, false),
    vb("obliterate", "obliterates", "obliterated", "obliterated", "obliterating", false, true),
    vb("interrogate", "interrogates", "interrogated", "interrogated", "interrogating", false, false),
    vb("outsmart", "outsmarts", "outsmarted", "outsmarted", "outsmarting", false, false),
    vb("cherish", "cherishes", "cherished", "cherished", "cherishing", true, false),
    vb("contemplate", "contemplates", "contemplated", "contemplated", "contemplating", false, false),
    vb("assemble", "assembles", "assembled", "assembled", "assembling", false, false),
    vb("dismantle", "dismantles", "dismantled", "dismantled", "dismantling", false, false),
    vb("launch", "launches", "launched", "launched", "launching", false, false),
    vb("polish", "polishes", "polished", "polished", "polishing", true, false),
    vb("rescue", "rescues", "rescued", "rescued", "rescuing", false, false),
    vb("unravel", "unravels", "unravelled", "unravelled", "unravelling", true, false),
    vb("bewilder", "bewilders", "bewildered", "bewildered", "bewildering", false, false),
    vb("forge", "forges", "forged", "forged", "forging", false, true),
    vb("shatter", "shatters", "shattered", "shattered", "shattering", false, true),
    vb("defy", "defies", "defied", "defied", "defying", false, true),
    vb("subjugate", "subjugates", "subjugated", "subjugated", "subjugating", false, true),
    vb("annihilate", "annihilates", "annihilated", "annihilated", "annihilating", false, true),
    vb("conquer", "conquers", "conquered", "conquered", "conquering", false, true),
    vb("vanquish", "vanquishes", "vanquished", "vanquished", "vanquishing", false, true),
    vb("unlock", "unlocks", "unlocked", "unlocked", "unlocking", false, false),
    vb("ignite", "ignites", "ignited", "ignited", "igniting", false, false),
    vb("colonize", "colonizes", "colonized", "colonized", "colonizing", false, false),
    vb("persuade", "persuades", "persuaded", "persuaded", "persuading", false, false),
    vb("baffle", "baffles", "baffled", "baffled", "baffling", false, false),
    vb("applaud", "applauds", "applauded", "applauded", "applauding", false, false),
    vb("juggle", "juggles", "juggled", "juggled", "juggling", false, false),
    vb("serenade", "serenades", "serenaded", "serenaded", "serenading", false, false),
    vb("inspect", "inspects", "inspected", "inspected", "inspecting", false, false),
    vb("guard", "guards", "guarded", "guarded", "guarding", false, false),
    vb("pursue", "pursues", "pursued", "pursued", "pursuing", false, false),
    vb("sketch", "sketches", "sketched", "sketched", "sketching", false, false),
    vb("memorize", "memorizes", "memorized", "memorized", "memorizing", false, false),
    vb("archive", "archives", "archived", "archived", "archiving", false, false),
    vb("enchant", "enchants", "enchanted", "enchanted", "enchanting", false, false),
    vb("command", "commands", "commanded", "commanded", "commanding", false, true),
    vb("admire", "admires", "admired", "admired", "admiring", true, false),
    vb("measure", "measures", "measured", "measured", "measuring", false, false),
    vb("reclaim", "reclaims", "reclaimed", "reclaimed", "reclaiming", false, false),
    vb("disguise", "disguises", "disguised", "disguised", "disguising", false, false),
    vb("summon", "summons", "summoned", "summoned", "summoning", false, false),
];

const INTRANS_VERBS: &[VerbEntry] = &[
    vb("vanish", "vanishes", "vanished", "vanished", "vanishing", false, false),
    vb("hesitate", "hesitates", "hesitated", "hesitated", "hesitating", false, false),
    vb("weep", "weeps", "wept", "wept", "weeping", false, false),
    vb("tremble", "trembles", "trembled", "trembled", "trembling", false, true),
    vb("glow", "glows", "glowed", "glowed", "glowing", false, false),
    vb("collapse", "collapses", "collapsed", "collapsed", "collapsing", false, false),
    vb("meditate", "meditates", "meditated", "meditated", "meditating", false, false),
    vb("erupt", "erupts", "erupted", "erupted", "erupting", false, false),
    vb("levitate", "levitates", "levitated", "levitated", "levitating", false, false),
    vb("shiver", "shivers", "shivered", "shivered", "shivering", false, false),
    vb("prosper", "prospers", "prospered", "prospered", "prospering", false, false),
    vb("wander", "wanders", "wandered", "wandered", "wandering", false, false),
    vb("flicker", "flickers", "flickered", "flickered", "flickering", false, false),
    vb("rejoice", "rejoices", "rejoiced", "rejoiced", "rejoicing", false, false),
    vb("sigh", "sighs", "sighed", "sighed", "sighing", false, false),
    vb("daydream", "daydreams", "daydreamed", "daydreamed", "daydreaming", false, false),
    vb("waltz", "waltzes", "waltzed", "waltzed", "waltzing", true, false),
    vb("conspire", "conspires", "conspired", "conspired", "conspiring", false, true),
    vb("sparkle", "sparkles", "sparkled", "sparkled", "sparkling", false, false),
    vb("kneel", "kneels", "knelt", "knelt", "kneeling", false, true),
    vb("grovel", "grovels", "grovelled", "grovelled", "grovelling", true, true),
    vb("triumph", "triumphs", "triumphed", "triumphed", "triumphing", false, true),
    vb("slumber", "slumbers", "slumbered", "slumbered", "slumbering", false, false),
    vb("ponder", "ponders", "pondered", "pondered", "pondering", false, false),
    vb("accelerate", "accelerates", "accelerated", "accelerated", "accelerating", false, false),
    vb("improvise", "improvises", "improvised", "improvised", "improvising", false, false),
    vb("applaud", "applauds", "applauded", "applauded", "applauding", false, false),
    vb("celebrate", "celebrates", "celebrated", "celebrated", "celebrating", false, false),
];

const LOCATIVE_VERBS: &[VerbEntry] = &[
    vb("sit", "sits", "sat", "sat", "sitting", false, false),
    vb("stand", "stands", "stood", "stood", "standing", false, false),
    vb("lie", "lies", "lay", "lain", "lying", false, false),
    vb("sleep", "sleeps", "slept", "slept", "sleeping", false, false),
    vb("lurk", "lurks", "lurked", "lurked", "lurking", false, true),
    vb("rest", "rests", "rested", "rested", "resting", false, false),
    vb("wait", "waits", "waited", "waited", "waiting", false, false),
    vb("gleam", "gleams", "gleamed", "gleamed", "gleaming", false, false),
    vb("hover", "hovers", "hovered", "hovered", "hovering", false, false),
    vb("dwell", "dwells", "dwelt", "dwelt", "dwelling", false, false),
    vb("echo", "echoes", "echoed", "echoed", "echoing", false, false),
    vb("bloom", "blooms", "bloomed", "bloomed", "blooming", false, false),
];

const DITRANS_VERBS: &[VerbEntry] = &[
    vb("give", "gives", "gave", "given", "giving", false, false),
    vb("offer", "offers", "offered", "offered", "offering", true, false),
    vb("send", "sends", "sent", "sent", "sending", false, false),
    vb("teach", "teaches", "taught", "taught", "teaching", false, false),
    vb("promise", "promises", "promised", "promised", "promising", false, false),
    vb("show", "shows", "showed", "shown", "showing", false, false),
    vb("grant", "grants", "granted", "granted", "granting", false, true),
    vb("bring", "brings", "brought", "brought", "bringing", false, false),
    vb("lend", "lends", "lent", "lent", "lending", false, false),
    vb("hand", "hands", "handed", "handed", "handing", false, false),
    vb("serve", "serves", "served", "served", "serving", true, false),
    vb("feed", "feeds", "fed", "fed", "feeding", false, false),
    vb("award", "awards", "awarded", "awarded", "awarding", false, false),
    vb("write", "writes", "wrote", "written", "writing", false, false),
];

const LINKING_ADJ_VERBS: &[VerbEntry] = &[
    vb("seem", "seems", "seemed", "seemed", "seeming", false, false),
    vb("appear", "appears", "appeared", "appeared", "appearing", false, false),
    vb("become", "becomes", "became", "become", "becoming", false, false),
    vb("remain", "remains", "remained", "remained", "remaining", false, false),
    vb("grow", "grows", "grew", "grown", "growing", false, false),
    vb("sound", "sounds", "sounded", "sounded", "sounding", false, false),
    vb("look", "looks", "looked", "looked", "looking", false, false),
    vb("feel", "feels", "felt", "felt", "feeling", false, false),
];

const CLAUSE_VERBS: &[VerbEntry] = &[
    vb("believe", "believes", "believed", "believed", "believing", false, false),
    vb("suspect", "suspects", "suspected", "suspected", "suspecting", false, false),
    vb("realize", "realizes", "realized", "realized", "realizing", false, false),
    vb("announce", "announces", "announced", "announced", "announcing", false, false),
    vb("discover", "discovers", "discovered", "discovered", "discovering", false, false),
    vb("claim", "claims", "claimed", "claimed", "claiming", false, false),
    vb("doubt", "doubts", "doubted", "doubted", "doubting", false, false),
    vb("insist", "insists", "insisted", "insisted", "insisting", false, false),
    vb("pretend", "pretends", "pretended", "pretended", "pretending", false, false),
    vb("confess", "confesses", "confessed", "confessed", "confessing", false, false),
    vb("proclaim", "proclaims", "proclaimed", "proclaimed", "proclaiming", false, true),
    vb("decree", "decrees", "decreed", "decreed", "decreeing", false, true),
    vb("predict", "predicts", "predicted", "predicted", "predicting", false, false),
];

const PAST_TIMES: &[&str] = &[
    "yesterday at midnight",
    "long before sunrise",
    "three centuries ago",
    "during the last eclipse",
    "last Tuesday evening",
    "in the middle of the storm",
    "shortly after dawn",
    "just moments ago",
];

const PRES_TIMES: &[&str] = &[
    "every Tuesday at dawn",
    "on quiet evenings",
    "during every thunderstorm",
    "whenever the moon rises",
    "at the stroke of midnight",
    "every single morning",
    "between meetings",
];

const FUT_TIMES: &[&str] = &[
    "before tomorrow morning",
    "by midnight",
    "before the next solstice",
    "soon enough",
    "before the week ends",
    "at the break of dawn",
];

const LOCATIVE_PREPS: &[&str] = &[
    "beneath",
    "behind",
    "beside",
    "inside",
    "above",
    "beyond",
    "upon",
    "across",
    "near",
    "within",
];

const MODALS: &[&str] = &["will", "can", "might", "must", "should"];

const HYPHEN_PREFIXES: &[&str] = &[
    "quantum", "velvet", "over", "half", "hyper", "clockwork", "moon", "star", "iron", "frost",
];

const NUMERIC_QUANTIFIERS: &[&str] = &["3", "7", "12", "42", "99"];

/// Returns `"a"` or `"an"` based on the phonetic onset of the immediately following word.
pub fn indefinite_article(next_word: &str) -> &'static str {
    let trimmed = next_word.trim_start_matches(|c: char| !c.is_alphanumeric());
    if trimmed.is_empty() {
        return "a";
    }
    if trimmed.starts_with(|c: char| c.is_ascii_digit()) {
        let num_part: String = trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
        if matches!(num_part.as_str(), "8" | "11" | "18" | "80" | "800") {
            return "an";
        }
        return "a";
    }
    let lower: String = trimmed
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .flat_map(|c| c.to_lowercase())
        .collect();
    if lower.is_empty() {
        return "a";
    }
    for prefix in ["honest", "hour", "heir", "honour", "honor"] {
        if lower.starts_with(prefix) {
            return "an";
        }
    }
    if lower == "one" {
        return "a";
    }
    for prefix in [
        "uni", "ubi", "use", "usu", "uto", "euph", "euro", "eul", "ewe",
    ] {
        if lower.starts_with(prefix) {
            return "a";
        }
    }
    if matches!(lower.as_bytes()[0], b'a' | b'e' | b'i' | b'o' | b'u') {
        "an"
    } else {
        "a"
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NpRole {
    Subject,
    Object,
    FullNounOnly,
    FullIndefOnly,
    AnimateSubject,
    AnimateObject,
}

struct BuiltNp {
    text: String,
    person: GramPerson,
    animate: bool,
}

struct SmartCtx<'a> {
    config: &'a GenConfig,
    rng: &'a mut Rng,
    british_boost: bool,
    used_roots: HashSet<&'static str>,
    used_first_person: bool,
    used_custom_name: bool,
}

impl<'a> SmartCtx<'a> {
    fn new(config: &'a GenConfig, rng: &'a mut Rng) -> Self {
        let british_boost = (config.lang_mask & LanguageId::British.bit()) != 0;
        Self {
            config,
            rng,
            british_boost,
            used_roots: HashSet::new(),
            used_first_person: false,
            used_custom_name: false,
        }
    }

    fn reset_clause(&mut self) {
        self.used_first_person = false;
        self.used_custom_name = false;
    }

    fn track_root(&mut self, root: &'static str) {
        if self.used_roots.len() > 140 {
            self.used_roots.clear();
        }
        self.used_roots.insert(root);
    }

    fn custom_name(&self) -> Option<String> {
        let raw = self.config.third_person_name.trim();
        let clean = if self.config.to_ascii {
            to_ascii_str(raw)
        } else {
            raw.to_string()
        };
        if clean.is_empty() { None } else { Some(clean) }
    }

    fn pick_count_noun(&mut self, animate_only: bool) -> CountNoun {
        for _ in 0..16 {
            let candidate = *self.rng.choose(COUNT_NOUNS);
            if animate_only && !candidate.animate {
                continue;
            }
            if self.used_roots.contains(candidate.sg) {
                continue;
            }
            if candidate.doom && !self.config.dr_doom && self.rng.chance(3, 4) {
                continue;
            }
            if candidate.british && !self.british_boost && self.rng.chance(2, 3) {
                continue;
            }
            self.track_root(candidate.sg);
            return candidate;
        }
        loop {
            let c = *self.rng.choose(COUNT_NOUNS);
            if !animate_only || c.animate {
                self.track_root(c.sg);
                return c;
            }
        }
    }

    fn pick_mass_noun(&mut self) -> MassNoun {
        for _ in 0..12 {
            let c = *self.rng.choose(MASS_NOUNS);
            if self.used_roots.contains(c.word) {
                continue;
            }
            if c.doom && !self.config.dr_doom && self.rng.chance(3, 4) {
                continue;
            }
            if c.british && !self.british_boost && self.rng.chance(2, 3) {
                continue;
            }
            self.track_root(c.word);
            return c;
        }
        let c = *self.rng.choose(MASS_NOUNS);
        self.track_root(c.word);
        c
    }

    fn pick_adj(&mut self) -> &'static str {
        for _ in 0..14 {
            let c = *self.rng.choose(ADJECTIVES);
            if self.used_roots.contains(c.word) {
                continue;
            }
            if c.doom && !self.config.dr_doom && self.rng.chance(3, 4) {
                continue;
            }
            if c.british && !self.british_boost && self.rng.chance(2, 3) {
                continue;
            }
            self.track_root(c.word);
            return c.word;
        }
        let c = *self.rng.choose(ADJECTIVES);
        self.track_root(c.word);
        c.word
    }

    fn pick_manner_adv(&mut self) -> &'static str {
        for _ in 0..10 {
            let c = *self.rng.choose(MANNER_ADVS);
            if c.doom && !self.config.dr_doom && self.rng.chance(3, 4) {
                continue;
            }
            if c.british && !self.british_boost && self.rng.chance(2, 3) {
                continue;
            }
            return c.word;
        }
        self.rng.choose(MANNER_ADVS).word
    }

    fn pick_verb(&mut self, pool: &[VerbEntry]) -> VerbEntry {
        for _ in 0..14 {
            let v = *self.rng.choose(pool);
            if self.used_roots.contains(v.base) {
                continue;
            }
            if v.doom && !self.config.dr_doom && self.rng.chance(3, 4) {
                continue;
            }
            if v.british && !self.british_boost && self.rng.chance(2, 3) {
                continue;
            }
            self.track_root(v.base);
            return v;
        }
        let v = *self.rng.choose(pool);
        self.track_root(v.base);
        v
    }

    fn build_adj_phrase(&mut self) -> String {
        let adj = self.pick_adj();
        if self.config.include_special && self.rng.chance(1, 5) && !adj.contains('-') {
            let prefix = *self.rng.choose(HYPHEN_PREFIXES);
            return format!("{prefix}-{adj}");
        }
        if self.rng.chance(1, 5) {
            let deg = *self.rng.choose(DEGREE_ADVS);
            return format!("{deg} {adj}");
        }
        adj.to_string()
    }

    fn maybe_pov_np(&mut self, role: NpRole) -> Option<BuiltNp> {
        if matches!(role, NpRole::FullNounOnly | NpRole::FullIndefOnly) {
            return None;
        }
        if self.config.pov_mode == PovMode::Off || self.config.pov_rate == 0 {
            return None;
        }
        let rate = self.config.pov_rate.min(100) as usize;
        if !self.rng.chance(rate, 100) {
            return None;
        }

        match self.config.pov_mode {
            PovMode::Off => None,
            PovMode::FirstPerson => {
                if self.used_first_person {
                    return None;
                }
                self.used_first_person = true;
                let is_subj = matches!(role, NpRole::Subject | NpRole::AnimateSubject);
                if self.rng.chance(3, 4) {
                    Some(BuiltNp {
                        text: if is_subj { "I" } else { "me" }.to_string(),
                        person: GramPerson::FirstSg,
                        animate: true,
                    })
                } else {
                    Some(BuiltNp {
                        text: if is_subj { "we" } else { "us" }.to_string(),
                        person: GramPerson::PluralOrSecond,
                        animate: true,
                    })
                }
            }
            PovMode::ThirdPerson => {
                if let Some(name) = self.custom_name() {
                    if self.used_custom_name {
                        return None;
                    }
                    self.used_custom_name = true;
                    return Some(BuiltNp {
                        text: name,
                        person: GramPerson::ThirdSg,
                        animate: true,
                    });
                }
                if self.config.dr_doom {
                    if self.used_custom_name {
                        return None;
                    }
                    self.used_custom_name = true;
                    return Some(BuiltNp {
                        text: "DOOM".to_string(),
                        person: GramPerson::ThirdSg,
                        animate: true,
                    });
                }
                let is_subj = matches!(role, NpRole::Subject | NpRole::AnimateSubject);
                match self.rng.next_usize(3) {
                    0 => Some(BuiltNp {
                        text: if is_subj { "he" } else { "him" }.to_string(),
                        person: GramPerson::ThirdSg,
                        animate: true,
                    }),
                    1 => Some(BuiltNp {
                        text: if is_subj { "she" } else { "her" }.to_string(),
                        person: GramPerson::ThirdSg,
                        animate: true,
                    }),
                    _ => Some(BuiltNp {
                        text: if is_subj { "they" } else { "them" }.to_string(),
                        person: GramPerson::PluralOrSecond,
                        animate: true,
                    }),
                }
            }
        }
    }

    fn build_np(&mut self, role: NpRole) -> BuiltNp {
        if let Some(pov) = self.maybe_pov_np(role) {
            return pov;
        }
        if self.config.dr_doom
            && !self.used_custom_name
            && !matches!(role, NpRole::FullIndefOnly)
            && self.rng.chance(1, 5)
        {
            self.used_custom_name = true;
            if self.rng.chance(3, 4) {
                return BuiltNp {
                    text: "DOOM".to_string(),
                    person: GramPerson::ThirdSg,
                    animate: true,
                };
            } else {
                let adj = self.pick_adj();
                let noun = self.pick_count_noun(false);
                return BuiltNp {
                    text: format!("Latveria's {adj} {}", noun.sg),
                    person: GramPerson::ThirdSg,
                    animate: noun.animate,
                };
            }
        }

        let animate_only = matches!(role, NpRole::AnimateSubject | NpRole::AnimateObject);
        let indef_only = role == NpRole::FullIndefOnly;

        // Occasionally use a mass noun when inanimate is allowed
        if !animate_only && self.rng.chance(1, 7) {
            let mn = self.pick_mass_noun();
            let adj_part = if self.rng.chance(2, 3) {
                format!("{} ", self.pick_adj())
            } else {
                String::new()
            };
            let det = if indef_only {
                if self.rng.chance(1, 2) { "some " } else { "" }
            } else {
                match self.rng.next_usize(4) {
                    0 => "",
                    1 => "the ",
                    2 => "such ",
                    _ => "endless ",
                }
            };
            return BuiltNp {
                text: format!("{det}{adj_part}{}", mn.word),
                person: GramPerson::ThirdSg,
                animate: false,
            };
        }

        let noun = self.pick_count_noun(animate_only);
        let plural = self.rng.chance(1, 3);
        let adj_part = if self.rng.chance(3, 4) {
            let a = self.pick_adj();
            if self.config.include_special && self.rng.chance(1, 6) && !a.contains('-') {
                format!("{}-{} ", *self.rng.choose(HYPHEN_PREFIXES), a)
            } else {
                format!("{a} ")
            }
        } else {
            String::new()
        };

        if plural {
            let det = if self.config.include_numbers && self.rng.chance(1, 3) {
                *self.rng.choose(NUMERIC_QUANTIFIERS)
            } else if indef_only {
                *self.rng.choose(&["several", "many", "countless", "some", "two"])
            } else {
                *self.rng.choose(&["the", "several", "many", "these", "three", "countless"])
            };
            BuiltNp {
                text: format!("{det} {adj_part}{}", noun.pl),
                person: GramPerson::PluralOrSecond,
                animate: noun.animate,
            }
        } else {
            let rest = format!("{adj_part}{}", noun.sg);
            let det = if indef_only {
                indefinite_article(&rest).to_string()
            } else {
                match self.rng.next_usize(6) {
                    0..=2 => indefinite_article(&rest).to_string(),
                    3..=4 => "the".to_string(),
                    _ => (*self.rng.choose(&["this", "that", "every", "one"])).to_string(),
                }
            };
            BuiltNp {
                text: format!("{det} {rest}"),
                person: GramPerson::ThirdSg,
                animate: noun.animate,
            }
        }
    }

    fn build_indef_sg_np(&mut self, animate_only: bool) -> BuiltNp {
        let noun = self.pick_count_noun(animate_only);
        let adj = self.pick_adj();
        let rest = format!("{adj} {}", noun.sg);
        let art = indefinite_article(&rest);
        BuiltNp {
            text: format!("{art} {rest}"),
            person: GramPerson::ThirdSg,
            animate: noun.animate,
        }
    }

    fn build_pp(&mut self) -> String {
        let prep = *self.rng.choose(LOCATIVE_PREPS);
        let np = self.build_np(NpRole::FullNounOnly);
        format!("{prep} {}", np.text)
    }

    fn conj_be(&self, person: GramPerson, past: bool) -> &'static str {
        match (person, past) {
            (GramPerson::FirstSg, false) => "am",
            (GramPerson::FirstSg, true) => "was",
            (GramPerson::ThirdSg, false) => "is",
            (GramPerson::ThirdSg, true) => "was",
            (GramPerson::PluralOrSecond, false) => "are",
            (GramPerson::PluralOrSecond, true) => "were",
        }
    }

    fn conj_have(&self, person: GramPerson) -> &'static str {
        match person {
            GramPerson::ThirdSg => "has",
            GramPerson::FirstSg | GramPerson::PluralOrSecond => "have",
        }
    }

    fn conj_do(&self, person: GramPerson) -> &'static str {
        match person {
            GramPerson::ThirdSg => "does",
            GramPerson::FirstSg | GramPerson::PluralOrSecond => "do",
        }
    }

    fn conj_verb(&self, v: VerbEntry, person: GramPerson, tense: Tense, modal: &'static str) -> String {
        match tense {
            Tense::Present => match person {
                GramPerson::ThirdSg => v.pres_3sg.to_string(),
                GramPerson::FirstSg | GramPerson::PluralOrSecond => v.base.to_string(),
            },
            Tense::Past => v.past.to_string(),
            Tense::FutureModal => format!("{modal} {}", v.base),
            Tense::PastPerfect => format!("had {}", v.past_part),
            Tense::PastProg => format!("{} {}", self.conj_be(person, true), v.pres_part),
        }
    }

    fn pick_tense(&mut self) -> (Tense, &'static str) {
        let modal = *self.rng.choose(MODALS);
        match self.rng.next_usize(10) {
            0..=3 => (Tense::Past, modal),
            4..=6 => (Tense::Present, modal),
            7 => (Tense::FutureModal, modal),
            8 => (Tense::PastPerfect, modal),
            _ => (Tense::PastProg, modal),
        }
    }

    fn pick_time_for_tense(&mut self, tense: Tense) -> &'static str {
        match tense {
            Tense::Past | Tense::PastPerfect | Tense::PastProg => *self.rng.choose(PAST_TIMES),
            Tense::Present => *self.rng.choose(PRES_TIMES),
            Tense::FutureModal => *self.rng.choose(FUT_TIMES),
        }
    }

    fn build_vp(&mut self, person: GramPerson, tense: Tense, modal: &'static str, compact: bool) -> String {
        let adv = if !compact && self.rng.chance(1, 3) {
            format!("{} ", self.pick_manner_adv())
        } else {
            String::new()
        };
        let pp = if !compact && self.rng.chance(1, 3) {
            format!(" {}", self.build_pp())
        } else {
            String::new()
        };

        match self.rng.next_usize(5) {
            0..=2 => {
                let v = self.pick_verb(TRANS_VERBS);
                let vf = self.conj_verb(v, person, tense, modal);
                let obj = self.build_np(NpRole::Object);
                format!("{adv}{vf} {}{pp}", obj.text)
            }
            3 => {
                let v = self.pick_verb(INTRANS_VERBS);
                let vf = self.conj_verb(v, person, tense, modal);
                format!("{vf} {}{pp}", self.pick_manner_adv())
            }
            _ => {
                let adj = self.build_adj_phrase();
                match tense {
                    Tense::Past => {
                        let v = self.pick_verb(LINKING_ADJ_VERBS);
                        format!("{} {adj}{pp}", v.past)
                    }
                    Tense::Present => {
                        let v = self.pick_verb(LINKING_ADJ_VERBS);
                        let vf = if person == GramPerson::ThirdSg { v.pres_3sg } else { v.base };
                        format!("{vf} {adj}{pp}")
                    }
                    Tense::FutureModal => format!("{modal} become {adj}{pp}"),
                    Tense::PastPerfect => format!("had become {adj}{pp}"),
                    Tense::PastProg => format!("{} {adj}{pp}", self.conj_be(person, true)),
                }
            }
        }
    }

    // --- Template Builders ---

    // 1. Fronted Locative PP + , + S + VP.
    fn tmpl_fronted_pp(&mut self) -> String {
        self.reset_clause();
        let pp = self.build_pp();
        let subj = self.build_np(NpRole::Subject);
        let (tense, modal) = self.pick_tense();
        let vp = self.build_vp(subj.person, tense, modal, false);
        format!("{pp}, {} {vp}.", subj.text)
    }

    // 2. Fronted Tense-Matched Time Phrase + , + S + VP.
    fn tmpl_fronted_time(&mut self) -> String {
        self.reset_clause();
        let (tense, modal) = self.pick_tense();
        let time = self.pick_time_for_tense(tense);
        let subj = self.build_np(NpRole::Subject);
        let vp = self.build_vp(subj.person, tense, modal, false);
        format!("{time}, {} {vp}.", subj.text)
    }

    // 3. Fronted Discourse Adverbial + , + S + VP.
    fn tmpl_discourse_opener(&mut self) -> String {
        self.reset_clause();
        let opener = *self.rng.choose(DISCOURSE_OPENERS);
        let subj = self.build_np(NpRole::Subject);
        let (tense, modal) = self.pick_tense();
        let vp = self.build_vp(subj.person, tense, modal, false);
        format!("{opener}, {} {vp}.", subj.text)
    }

    // 4. Gerundive Prepositional Opener + , + S_anim + VP.
    fn tmpl_gerund_opener(&mut self) -> String {
        self.reset_clause();
        let prep = *self.rng.choose(&["after", "before", "without", "instead of", "despite"]);
        let v1 = self.pick_verb(TRANS_VERBS);
        let obj1 = self.build_np(NpRole::Object);
        let subj = self.build_np(NpRole::AnimateSubject);
        let (tense, modal) = self.pick_tense();
        let vp = self.build_vp(subj.person, tense, modal, true);
        format!("{prep} {} {}, {} {vp}.", v1.pres_part, obj1.text, subj.text)
    }

    // 5. First Conditional: If/Unless + S1 + VP1_pres, S2 + modal + VP2_base.
    fn tmpl_first_conditional(&mut self) -> String {
        self.reset_clause();
        let conj = if self.rng.chance(3, 4) { "if" } else { "unless" };
        let s1 = self.build_np(NpRole::Subject);
        let vp1 = self.build_vp(s1.person, Tense::Present, "will", true);
        self.reset_clause();
        let s2 = self.build_np(NpRole::Subject);
        let modal = *self.rng.choose(&["will", "can", "might", "must"]);
        let vp2 = self.build_vp(s2.person, Tense::FutureModal, modal, true);
        format!("{conj} {} {vp1}, {} {vp2}.", s1.text, s2.text)
    }

    // 6. Second Conditional: If + S1 + were + AdjP / V_past + DO, S2 + would/could/might + VP2_base.
    fn tmpl_second_conditional(&mut self) -> String {
        self.reset_clause();
        let s1 = self.build_np(NpRole::Subject);
        let cond_vp = if self.rng.chance(1, 2) {
            format!("were {}", self.build_adj_phrase())
        } else {
            let v = self.pick_verb(TRANS_VERBS);
            let obj = self.build_np(NpRole::Object);
            format!("{} {}", v.past, obj.text)
        };
        self.reset_clause();
        let s2 = self.build_np(NpRole::Subject);
        let modal = *self.rng.choose(&["would", "could", "might"]);
        let vp2 = self.build_vp(s2.person, Tense::FutureModal, modal, true);
        format!("if {} {cond_vp}, {} {vp2}.", s1.text, s2.text)
    }

    // 7. Concessive Fronted Clause: Although/Even though/While + S1 + VP1, S2 + VP2.
    fn tmpl_concessive_clause(&mut self) -> String {
        self.reset_clause();
        let conj = *self.rng.choose(&["although", "even though", "while"]);
        let (tense, modal) = self.pick_tense();
        let s1 = self.build_np(NpRole::Subject);
        let vp1 = self.build_vp(s1.person, tense, modal, true);
        self.reset_clause();
        let s2 = self.build_np(NpRole::Subject);
        let vp2 = self.build_vp(s2.person, tense, modal, true);
        format!("{conj} {} {vp1}, {} {vp2}.", s1.text, s2.text)
    }

    // 8. Temporal / Causal Fronted Clause: Whenever/When/Because/Since/Until + S1 + VP1, S2 + VP2.
    fn tmpl_temporal_causal_clause(&mut self) -> String {
        self.reset_clause();
        let conj = *self.rng.choose(&["whenever", "when", "because", "since", "until"]);
        let tense = if conj == "whenever" { Tense::Present } else { Tense::Past };
        let s1 = self.build_np(NpRole::Subject);
        let vp1 = self.build_vp(s1.person, tense, "will", true);
        self.reset_clause();
        let s2 = self.build_np(NpRole::Subject);
        let vp2 = self.build_vp(s2.person, tense, "will", true);
        format!("{conj} {} {vp1}, {} {vp2}.", s1.text, s2.text)
    }

    // 9. Present Participial Opener: V-ing + DO, S_anim + VP.
    fn tmpl_present_participle_opener(&mut self) -> String {
        self.reset_clause();
        let v1 = self.pick_verb(TRANS_VERBS);
        let obj1 = self.build_np(NpRole::Object);
        let subj = self.build_np(NpRole::AnimateSubject);
        let vp = self.build_vp(subj.person, Tense::Past, "will", true);
        format!("{} {}, {} {vp}.", v1.pres_part, obj1.text, subj.text)
    }

    // 10. Past Participial Opener: V_past_part + by/within + NP, S + VP.
    fn tmpl_past_participle_opener(&mut self) -> String {
        self.reset_clause();
        let v1 = self.pick_verb(TRANS_VERBS);
        let prep = *self.rng.choose(&["by", "within", "beneath"]);
        let agent = self.build_np(NpRole::FullNounOnly);
        let subj = self.build_np(NpRole::Subject);
        let vp = self.build_vp(subj.person, Tense::Past, "will", true);
        format!("{} {prep} {}, {} {vp}.", v1.past_part, agent.text, subj.text)
    }

    // 11. Purpose Infinitive Opener: To + V_base + DO, S_anim + VP.
    fn tmpl_purpose_infinitive(&mut self) -> String {
        self.reset_clause();
        let v1 = self.pick_verb(TRANS_VERBS);
        let obj1 = self.build_np(NpRole::Object);
        let subj = self.build_np(NpRole::AnimateSubject);
        let (tense, modal) = self.pick_tense();
        let vp = self.build_vp(subj.person, tense, modal, true);
        format!("to {} {}, {} {vp}.", v1.base, obj1.text, subj.text)
    }

    // 12. Negative / Restrictive Inversion
    fn tmpl_negative_inversion(&mut self) -> String {
        self.reset_clause();
        let subj = self.build_np(NpRole::Subject);
        let v = self.pick_verb(TRANS_VERBS);
        let obj = self.build_np(NpRole::Object);
        if self.rng.chance(1, 3) {
            format!("never before had {} {} {}.", subj.text, v.past_part, obj.text)
        } else {
            let neg = *self.rng.choose(&["never", "rarely", "seldom", "little"]);
            let aux = if self.rng.chance(1, 2) {
                "did"
            } else {
                self.conj_do(subj.person)
            };
            format!("{neg} {aux} {} {} {}.", subj.text, v.base, obj.text)
        }
    }

    // 13. Correlative Inversion: Not only + did/does + S1 + V_base + DO, but + S2 + also + VP2.
    fn tmpl_correlative_inversion(&mut self) -> String {
        self.reset_clause();
        let s1 = self.build_np(NpRole::Subject);
        let v1 = self.pick_verb(TRANS_VERBS);
        let o1 = self.build_np(NpRole::Object);
        let past = self.rng.chance(2, 3);
        let aux = if past { "did" } else { self.conj_do(s1.person) };
        self.reset_clause();
        let s2 = self.build_np(NpRole::Subject);
        let vp2 = self.build_vp(s2.person, if past { Tense::Past } else { Tense::Present }, "will", true);
        format!("not only {aux} {} {} {}, but {} also {vp2}.", s1.text, v1.base, o1.text, s2.text)
    }

    // 14. Locative Inversion: Loc_PP + V_locative + FullIndefNP.
    fn tmpl_locative_inversion(&mut self) -> String {
        self.reset_clause();
        let pp = self.build_pp();
        let np = self.build_np(NpRole::FullIndefOnly);
        let v = self.pick_verb(LOCATIVE_VERBS);
        let vf = if self.rng.chance(2, 3) {
            v.past
        } else if np.person == GramPerson::ThirdSg {
            v.pres_3sg
        } else {
            v.base
        };
        format!("{pp} {vf} {}.", np.text)
    }

    // 15. So + Adj Inversion: So + Adj + was/were + FullNP + that + S2 + VP2_past.
    fn tmpl_so_adj_inversion(&mut self) -> String {
        self.reset_clause();
        let adj = self.pick_adj();
        let np = self.build_np(NpRole::FullNounOnly);
        let be = self.conj_be(np.person, true);
        self.reset_clause();
        let s2 = self.build_np(NpRole::Subject);
        let vp2 = self.build_vp(s2.person, Tense::Past, "will", true);
        format!("so {adj} {be} {} that {} {vp2}.", np.text, s2.text)
    }

    // 16. Imperative & Hortative
    fn tmpl_imperative(&mut self) -> String {
        self.reset_clause();
        let v = self.pick_verb(TRANS_VERBS);
        let obj = self.build_np(NpRole::Object);
        if self.rng.chance(1, 5) {
            let noun = self.pick_count_noun(true);
            let adj = self.pick_adj();
            return format!("let no {adj} {} {} {}!", noun.sg, v.base, obj.text);
        }
        let opener = *self.rng.choose(&["", "never ", "always ", "please ", "carefully ", "boldly "]);
        let punct = if self.rng.chance(1, 2) { "!" } else { "." };
        format!("{opener}{} {}{punct}", v.base, obj.text)
    }

    // 17. Wh-Interrogative
    fn tmpl_wh_question(&mut self) -> String {
        self.reset_clause();
        let wh = *self.rng.choose(&["why", "how", "where", "when"]);
        let subj = self.build_np(NpRole::Subject);
        let aux = match self.rng.next_usize(4) {
            0 => "did",
            1 => self.conj_do(subj.person),
            2 => "could",
            _ => "would",
        };
        if self.rng.chance(2, 3) {
            let v = self.pick_verb(TRANS_VERBS);
            let obj = self.build_np(NpRole::Object);
            format!("{wh} {aux} {} {} {}?", subj.text, v.base, obj.text)
        } else {
            let v = self.pick_verb(INTRANS_VERBS);
            format!("{wh} {aux} {} {}?", subj.text, v.base)
        }
    }

    // 18. Yes/No Interrogative
    fn tmpl_yesno_question(&mut self) -> String {
        self.reset_clause();
        let subj = self.build_np(NpRole::Subject);
        let v = self.pick_verb(TRANS_VERBS);
        let obj = self.build_np(NpRole::Object);
        if self.rng.chance(1, 3) {
            let have = self.conj_have(subj.person);
            let ever = if self.rng.chance(1, 2) { "ever " } else { "" };
            format!("{have} {} {ever}{} {}?", subj.text, v.past_part, obj.text)
        } else {
            let aux = match self.rng.next_usize(3) {
                0 => "did",
                1 => self.conj_do(subj.person),
                _ => "could",
            };
            format!("{aux} {} {} {}?", subj.text, v.base, obj.text)
        }
    }

    // 19. Existential There
    fn tmpl_existential_there(&mut self) -> String {
        self.reset_clause();
        let np = self.build_np(NpRole::FullIndefOnly);
        let pp = self.build_pp();
        let verb = match (np.person, self.rng.next_usize(4)) {
            (GramPerson::ThirdSg, 0) => "is",
            (GramPerson::ThirdSg, 1) => "was",
            (GramPerson::ThirdSg, 2) => "lurks",
            (GramPerson::ThirdSg, _) => "remains",
            (_, 0) => "are",
            (_, 1) => "were",
            (_, 2) => "lurk",
            (_, _) => "remain",
        };
        format!("there {verb} {} {pp}.", np.text)
    }

    // 20. It-Extraposition & It-Cleft
    fn tmpl_it_extraposition_or_cleft(&mut self) -> String {
        self.reset_clause();
        if self.rng.chance(1, 2) {
            let be = if self.rng.chance(1, 2) { "is" } else { "was" };
            let adj = self.build_adj_phrase();
            let v = self.pick_verb(TRANS_VERBS);
            let obj = self.build_np(NpRole::Object);
            format!("it {be} {adj} to {} {}.", v.base, obj.text)
        } else {
            let np = self.build_np(NpRole::FullNounOnly);
            let rel = if np.animate { "who" } else { "that" };
            let v = self.pick_verb(TRANS_VERBS);
            let obj = self.build_np(NpRole::Object);
            format!("it was {} {rel} {} {}.", np.text, v.past, obj.text)
        }
    }

    // 21. Exclamative
    fn tmpl_exclamative(&mut self) -> String {
        self.reset_clause();
        let subj = self.build_np(NpRole::Subject);
        if self.rng.chance(1, 2) {
            let np = self.build_indef_sg_np(false);
            let v = self.pick_verb(TRANS_VERBS);
            format!("what {} {} {}!", np.text, subj.text, v.past)
        } else {
            let adv = self.pick_manner_adv();
            let v = self.pick_verb(INTRANS_VERBS);
            format!("how {adv} {} {}!", subj.text, v.past)
        }
    }

    // 22. Classic S + V_trans + DO (+ PP).
    fn tmpl_svo(&mut self, compact: bool) -> String {
        self.reset_clause();
        let subj = self.build_np(NpRole::Subject);
        let (tense, modal) = self.pick_tense();
        let v = self.pick_verb(TRANS_VERBS);
        let vf = self.conj_verb(v, subj.person, tense, modal);
        let obj = self.build_np(NpRole::Object);
        let pp = if !compact && self.rng.chance(1, 3) {
            format!(" {}", self.build_pp())
        } else {
            String::new()
        };
        format!("{} {vf} {}{pp}.", subj.text, obj.text)
    }

    // 23. Classic S + V_intrans (+ MannerAdv) (+ PP).
    fn tmpl_sv_intrans(&mut self, compact: bool) -> String {
        self.reset_clause();
        let subj = self.build_np(NpRole::Subject);
        let (tense, modal) = self.pick_tense();
        let v = self.pick_verb(INTRANS_VERBS);
        let vf = self.conj_verb(v, subj.person, tense, modal);
        let adv = if !compact && self.rng.chance(2, 3) {
            format!(" {}", self.pick_manner_adv())
        } else {
            String::new()
        };
        format!("{} {vf}{adv}.", subj.text)
    }

    // 24. S + Copula/Linking + AdjP / PredNP.
    fn tmpl_copula(&mut self) -> String {
        self.reset_clause();
        let subj = self.build_np(NpRole::Subject);
        let past = self.rng.chance(1, 2);
        let be = self.conj_be(subj.person, past);
        if self.rng.chance(2, 3) {
            let adj = self.build_adj_phrase();
            format!("{} {be} {adj}.", subj.text)
        } else {
            let pred = self.build_indef_sg_np(subj.animate);
            format!("{} {be} {}.", subj.text, pred.text)
        }
    }

    // 25. S + V_ditrans + IO_anim + DO.
    fn tmpl_ditransitive(&mut self) -> String {
        self.reset_clause();
        let subj = self.build_np(NpRole::AnimateSubject);
        let (tense, modal) = self.pick_tense();
        let v = self.pick_verb(DITRANS_VERBS);
        let vf = self.conj_verb(v, subj.person, tense, modal);
        let io = self.build_np(NpRole::AnimateObject);
        let do_np = self.build_np(NpRole::Object);
        format!("{} {vf} {} {}.", subj.text, io.text, do_np.text)
    }

    // 26. S + who/which/that + RelVP + MatrixVP.
    fn tmpl_relative_clause(&mut self) -> String {
        self.reset_clause();
        let subj = self.build_np(NpRole::FullNounOnly);
        let rel = if subj.animate { "who" } else { "which" };
        let v1 = self.pick_verb(TRANS_VERBS);
        let o1 = self.build_np(NpRole::Object);
        let vp2 = self.build_vp(subj.person, Tense::Past, "will", true);
        format!("{} {rel} {} {}, {vp2}.", subj.text, v1.past, o1.text)
    }

    // 27. S + Passive VP (+ by AgentNP).
    fn tmpl_passive(&mut self) -> String {
        self.reset_clause();
        let subj = self.build_np(NpRole::Subject);
        let past = self.rng.chance(2, 3);
        let be = self.conj_be(subj.person, past);
        let v = self.pick_verb(TRANS_VERBS);
        let adv = if self.rng.chance(1, 2) {
            format!("{} ", self.pick_manner_adv())
        } else {
            String::new()
        };
        if self.rng.chance(2, 3) {
            let agent = self.build_np(NpRole::FullNounOnly);
            format!("{} {be} {adv}{} by {}.", subj.text, v.past_part, agent.text)
        } else {
            format!("{} {be} {adv}{}.", subj.text, v.past_part)
        }
    }

    // 28. S + V_clause + that + S2 + VP2.
    fn tmpl_that_clause(&mut self) -> String {
        self.reset_clause();
        let s1 = self.build_np(NpRole::AnimateSubject);
        let v1 = self.pick_verb(CLAUSE_VERBS);
        let vf1 = if self.rng.chance(1, 2) {
            v1.past
        } else if s1.person == GramPerson::ThirdSg {
            v1.pres_3sg
        } else {
            v1.base
        };
        self.reset_clause();
        let s2 = self.build_np(NpRole::Subject);
        let (tense, modal) = self.pick_tense();
        let vp2 = self.build_vp(s2.person, tense, modal, true);
        format!("{} {vf1} that {} {vp2}.", s1.text, s2.text)
    }

    // 29. Compound S1 + VP1, and/but/yet/so + S2 + VP2.
    fn tmpl_compound(&mut self) -> String {
        self.reset_clause();
        let s1 = self.build_np(NpRole::Subject);
        let (tense, modal) = self.pick_tense();
        let vp1 = self.build_vp(s1.person, tense, modal, true);
        self.reset_clause();
        let s2 = self.build_np(NpRole::Subject);
        let vp2 = self.build_vp(s2.person, tense, modal, true);
        let conj = *self.rng.choose(&["and", "but", "yet", "so"]);
        format!("{} {vp1}, {conj} {} {vp2}.", s1.text, s2.text)
    }

    fn generate_micro_sentence(&mut self, exact_words: usize) -> String {
        self.reset_clause();
        match exact_words {
            1 => (*self.rng.choose(&["Behold!", "Wait.", "Listen!", "Run!", "Silence."])).to_string(),
            2 => {
                let noun = self.pick_count_noun(true);
                let v = self.pick_verb(INTRANS_VERBS);
                if self.rng.chance(1, 2) {
                    format!("{} {}.", noun.pl, v.past)
                } else {
                    format!("{} {}.", noun.pl, v.base)
                }
            }
            3 => {
                let subj = self.build_np(NpRole::AnimateSubject);
                let v = self.pick_verb(INTRANS_VERBS);
                format!("{} {}.", subj.text, v.past)
            }
            _ => {
                let wh = *self.rng.choose(&["why", "how", "when"]);
                let noun = self.pick_count_noun(true);
                let v = self.pick_verb(INTRANS_VERBS);
                format!("{wh} do {} {}?", noun.pl, v.base)
            }
        }
    }

    fn generate_sentence_by_id(&mut self, id: usize, compact: bool) -> String {
        match id {
            0 => self.tmpl_fronted_pp(),
            1 => self.tmpl_fronted_time(),
            2 => self.tmpl_discourse_opener(),
            3 => self.tmpl_gerund_opener(),
            4 => self.tmpl_first_conditional(),
            5 => self.tmpl_second_conditional(),
            6 => self.tmpl_concessive_clause(),
            7 => self.tmpl_temporal_causal_clause(),
            8 => self.tmpl_present_participle_opener(),
            9 => self.tmpl_past_participle_opener(),
            10 => self.tmpl_purpose_infinitive(),
            11 => self.tmpl_negative_inversion(),
            12 => self.tmpl_correlative_inversion(),
            13 => self.tmpl_locative_inversion(),
            14 => self.tmpl_so_adj_inversion(),
            15 => self.tmpl_imperative(),
            16 => self.tmpl_wh_question(),
            17 => self.tmpl_yesno_question(),
            18 => self.tmpl_existential_there(),
            19 => self.tmpl_it_extraposition_or_cleft(),
            20 => self.tmpl_exclamative(),
            21 => self.tmpl_svo(compact),
            22 => self.tmpl_sv_intrans(compact),
            23 => self.tmpl_copula(),
            24 => self.tmpl_ditransitive(),
            25 => self.tmpl_relative_clause(),
            26 => self.tmpl_passive(),
            27 => self.tmpl_that_clause(),
            _ => self.tmpl_compound(),
        }
    }
}

fn capitalize_first_alpha(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut done = false;
    for ch in s.chars() {
        if !done && ch.is_alphabetic() {
            for up in ch.to_uppercase() {
                out.push(up);
            }
            done = true;
        } else {
            out.push(ch);
        }
    }
    out
}

fn apply_sentence_case_and_options(
    raw_sentences: &[String],
    config: &GenConfig,
    rng: &mut Rng,
) -> String {
    let mut formatted = Vec::with_capacity(raw_sentences.len());

    for s in raw_sentences {
        let mut sent = if config.capitalize_sentence {
            capitalize_first_alpha(s)
        } else if !config.capitalize_words {
            s.to_lowercase()
        } else {
            let rate = config.cap_rate.min(100) as usize;
            s.split(' ')
                .map(|w| {
                    if rng.chance(rate, 100) {
                        capitalize_first_alpha(w)
                    } else {
                        w.to_lowercase()
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        };

        if config.to_ascii {
            sent = to_ascii_str(&sent);
        }

        if config.include_emoji && config.emoji_rate > 0 {
            let rate = config.emoji_rate.min(100) as usize;
            if rng.chance(rate, 100) {
                let em = *rng.choose(EMOJIS);
                if config.no_spaces {
                    sent.push(em);
                } else {
                    sent.push(' ');
                    sent.push(em);
                }
            }
        }

        formatted.push(sent);
    }

    if config.no_spaces {
        formatted.concat().replace(' ', "")
    } else {
        formatted.join(" ")
    }
}

/// Generates grammatically accurate English sentences using random vocabulary
/// and a mix of `S + V + ...` and non-subject-initial structures.
pub fn generate_smart(config: &GenConfig, count: usize, rng: &mut Rng) -> String {
    let mut ctx = SmartCtx::new(config, rng);
    let mut sentences = Vec::new();

    if count <= 4 {
        sentences.push(ctx.generate_micro_sentence(count));
        return apply_sentence_case_and_options(&sentences, config, rng);
    }

    // Compact templates (3-7 words), Medium (6-12 words), Rich/Multi-clause (10-18 words)
    const COMPACT_NON_SUBJ: &[usize] = &[15, 16, 17, 18, 19, 20];
    const COMPACT_SUBJ: &[usize] = &[21, 22, 23];
    const MED_NON_SUBJ: &[usize] = &[0, 1, 2, 11, 13, 15, 16, 17, 18, 19, 20];
    const MED_SUBJ: &[usize] = &[21, 22, 23, 24, 26];
    const RICH_NON_SUBJ: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20];
    const RICH_SUBJ: &[usize] = &[21, 22, 23, 24, 25, 26, 27, 28];

    let mut total_words = 0usize;
    let mut last_tmpl: Option<usize> = None;

    while total_words + 2 < count {
        let remaining = count.saturating_sub(total_words);
        let non_subj = ctx.rng.chance(68, 100);
        let (pool, compact) = if remaining <= 7 {
            (if non_subj { COMPACT_NON_SUBJ } else { COMPACT_SUBJ }, true)
        } else if remaining <= 12 {
            (if non_subj { MED_NON_SUBJ } else { MED_SUBJ }, false)
        } else {
            (if non_subj { RICH_NON_SUBJ } else { RICH_SUBJ }, false)
        };

        let mut tmpl = *ctx.rng.choose(pool);
        if Some(tmpl) == last_tmpl && pool.len() > 1 {
            tmpl = *ctx.rng.choose(pool);
        }
        last_tmpl = Some(tmpl);

        let sent = ctx.generate_sentence_by_id(tmpl, compact);
        total_words += sent.split_whitespace().count();
        sentences.push(sent);
    }

    apply_sentence_case_and_options(&sentences, config, rng)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indefinite_article_handles_phonetic_exceptions() {
        assert_eq!(indefinite_article("apple"), "an");
        assert_eq!(indefinite_article("ancient"), "an");
        assert_eq!(indefinite_article("honest"), "an");
        assert_eq!(indefinite_article("hour"), "an");
        assert_eq!(indefinite_article("unicorn"), "a");
        assert_eq!(indefinite_article("ubiquitous"), "a");
        assert_eq!(indefinite_article("euphonious"), "a");
        assert_eq!(indefinite_article("one-eyed"), "a");
        assert_eq!(indefinite_article("dragon"), "a");
        assert_eq!(indefinite_article("8"), "an");
        assert_eq!(indefinite_article("7"), "a");
    }

    #[test]
    fn lexicon_entries_valid() {
        for n in COUNT_NOUNS {
            assert!(!n.sg.is_empty() && !n.pl.is_empty());
        }
        for m in MASS_NOUNS {
            assert!(!m.word.is_empty());
        }
        for a in ADJECTIVES {
            assert!(!a.word.is_empty());
        }
        for adv in MANNER_ADVS {
            assert!(!adv.word.is_empty());
        }
        for pool in [TRANS_VERBS, INTRANS_VERBS, LOCATIVE_VERBS, DITRANS_VERBS, LINKING_ADJ_VERBS, CLAUSE_VERBS] {
            for v in pool {
                assert!(
                    !v.base.is_empty()
                        && !v.pres_3sg.is_empty()
                        && !v.past.is_empty()
                        && !v.past_part.is_empty()
                        && !v.pres_part.is_empty()
                );
            }
        }
    }

    #[test]
    fn smart_random_grammar_invariants_across_seeds() {
        let mut saw_question = false;
        let mut saw_exclamation = false;
        let mut saw_fronted_comma = false;
        let mut saw_plain_sv = false;

        for seed in 1..=420u64 {
            let mut rng = Rng::from_seed(seed * 17 + 3);
            let count = match seed % 8 {
                0 => 1,
                1 => 2,
                2 => 3,
                3 => 4,
                4 => 8,
                5 => 15,
                6 => 40,
                _ => 100,
            };
            let pov_mode = match seed % 4 {
                0 => PovMode::Off,
                1 => PovMode::FirstPerson,
                _ => PovMode::ThirdPerson,
            };
            let cfg = GenConfig {
                lang_mask: if seed % 3 == 0 {
                    LanguageId::British.bit()
                } else {
                    LanguageId::English.bit()
                },
                count,
                dr_doom: seed % 5 == 0,
                pov_mode,
                pov_rate: 30,
                third_person_name: if seed % 2 == 0 {
                    "Nguyễn".to_string()
                } else {
                    String::new()
                },
                include_numbers: seed % 2 == 0,
                include_special: seed % 3 == 0,
                to_ascii: seed % 2 == 0,
                include_emoji: seed % 7 == 0,
                emoji_rate: 25,
                ..Default::default()
            };

            let out = generate_smart(&cfg, count, &mut rng);
            assert!(!out.is_empty(), "empty output for seed {seed}");
            assert!(!out.contains("  "), "double space in seed {seed}: {out}");

            if cfg.to_ascii && !cfg.include_emoji {
                assert!(out.is_ascii(), "non-ascii for seed {seed}: {out}");
            }

            let last_char = out.chars().last().unwrap();
            let valid_end = matches!(last_char, '.' | '?' | '!') || EMOJIS.contains(&last_char);
            assert!(valid_end, "invalid terminal char in seed {seed}: {out}");

            if out.contains('?') {
                saw_question = true;
            }
            if out.contains('!') {
                saw_exclamation = true;
            }
            if out.contains(',') {
                saw_fronted_comma = true;
            } else if count >= 8 && !out.contains('?') && !out.contains('!') {
                saw_plain_sv = true;
            }

            // Check every standalone "a" or "an" before an alphabetical word matches indefinite_article
            let words: Vec<&str> = out.split_whitespace().collect();
            for pair in words.windows(2) {
                let art = pair[0].to_ascii_lowercase();
                if art == "a" || art == "an" {
                    let next_clean = pair[1].trim_matches(|c: char| !c.is_alphanumeric());
                    if next_clean.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
                        let expected = indefinite_article(next_clean);
                        assert_eq!(
                            art, expected,
                            "article mismatch in seed {seed}: `{} {}` in `{out}`",
                            pair[0], pair[1]
                        );
                    }
                }
            }
        }

        assert!(saw_question, "expected questions among generated outputs");
        assert!(saw_exclamation, "expected exclamations among generated outputs");
        assert!(saw_fronted_comma, "expected fronted clauses/phrases with commas");
        assert!(saw_plain_sv, "expected plain S + V sentences");
    }
}
