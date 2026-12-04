# python shadow/gen_random_tape.py <inflection source folder> OUT.jsonl [--coverage]
# --coverage also writes OUT.coverage.json: branch coverage of inflection inside the calls
# (and its import), measured by the PGchangeling recorder's probe. The tape is unchanged.
import sys, json, random
probe = None
if "--coverage" in sys.argv:
    sys.argv.remove("--coverage")
    try:
        from pgchangeling import cover
    except ImportError:
        from pgoblin.changeling import cover
    probe = cover.CoverageProbe(["inflection"])
sys.path.insert(0, sys.argv[1])
if probe:
    with probe.during():
        import inflection
    def _measured(f):
        def g(*a, **k):
            with probe.during():
                return f(*a, **k)
        return g
    for _n in ["camelize","dasherize","humanize","pluralize","singularize","tableize","titleize","transliterate","underscore","parameterize","ordinal","ordinalize"]:
        setattr(inflection, _n, _measured(getattr(inflection, _n)))
import inflection
random.seed(7)
alpha = list("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ") * 4 + list("_- '0129\n.!") + ["İ", "ı", "ſ", "K", "ß", "Σ", "ǆ", "é", "é", "ﬁ", "Æ", "日", "½", "٣"]
words = ["person","man","cow","kine","Octopus","matrix","quiz","ox","oxen","mouse","bus","status","sheep","fish","news","analysis","DataBase","zombie","Move","Human","child","halves","wife","axis","testis","series","movie","hive","potato","sex","passerby","Child","PERSON","CamelCase","HTMLParser","x-men: the last stand", "o'neil's code", "employee_id", "sales_person", "goldfish", "jellyfish"]
fns = ["camelize","dasherize","humanize","pluralize","singularize","tableize","titleize","transliterate","underscore","parameterize","ordinal","ordinalize"]
out = []
def rec(fn, args, kwargs={}):
    try:
        r = getattr(inflection, fn)(*args, **kwargs); e = None
    except Exception as ex:
        r = None; e = type(ex).__name__
    out.append({"fn": "inflection:" + fn, "args": args, "kwargs": kwargs, "result": r, "error": e})
for i in range(4000):
    fn = random.choice(fns)
    if fn in ("ordinal", "ordinalize"):
        a = random.choice([random.randint(-10**6, 10**6), 10**30 + random.randint(0, 99), random.uniform(-1e3, 1e3), 1e17, 1e-7, True, " 1_2 ", "x", None, [], "13"])
        rec(fn, [a]); continue
    if random.random() < 0.5:
        w = random.choice(words)
        if random.random() < 0.5: w = "".join(random.choice(alpha) for _ in range(random.randint(0, 3))) + w
        if random.random() < 0.2: w += "\n"
    else:
        w = "".join(random.choice(alpha) for _ in range(random.randint(0, 12)))
    if random.random() < 0.02: w = random.choice([None, 5, [], ["ab"], {}])
    if fn == "camelize":
        rec(fn, [w], {"uppercase_first_letter": random.random() < 0.5})
    elif fn == "parameterize":
        rec(fn, [w, random.choice(["-", "_", "", "__sep__", "--", "\\n", "\\q", "\\g<0>", "I", "x.", "İ"])])
    else:
        rec(fn, [w])
with open(sys.argv[2], "w") as f:
    for c in out: f.write(json.dumps(c) + "\n")
if probe:
    cover.write_report(cover.coverage_path(sys.argv[2]), probe.report())
