"""Port the original bot's rules from Python to Rust.

    PYTHONHASHSEED=0 python3 tools/py2rs.py PYBOT_CHECKOUT

Reads every module under `bot/` and writes one Rust module and one data file for each into
`crates/bot`. The original is also imported, so that a name such as `fallback.reply_for` can be
resolved to the function it ends up bound to and called directly.

What it relies on: the original uses a small, regular part of Python (no inheritance, no
`nonlocal`, no walrus, no `with`), and anything outside that part stops the port with an error.
"""
import ast
import builtins
import collections
import importlib
import json
import os
import shutil
import sys
import types

ROOT = os.path.abspath(sys.argv[1])
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(HERE, "crates", "bot")
sys.path.insert(0, ROOT)
sys.setrecursionlimit(10000)
import bot.runtime  # noqa: E402,F401

SKIP = {"bot.runtime", "bot.__main__"}
LIBS = {"re", "random", "datetime", "copy", "math", "string", "calendar", "unicodedata", "itertools", "functools",
        "importlib", "pkgutil", "difflib", "hashlib", "ast", "operator", "decimal", "fractions", "sys", "os"}
# Functions the port does not translate, and what stands in for them.
OVERRIDES = {
    ("bot.knowledge.lookup", "_key_names"): "crate::hot::key_names(&a[0], &a[1])",
    ("bot.knowledge.lookup", "_the_key_names_the_thing"): "crate::hot::the_key_names_the_thing(&a[0], &a[1])",
    ("bot.knowledge.maths", "_eval"): "rt::evaluate(&a[0])"}
# Answers that depend on nothing but the first argument, kept in front of the original's own cache. That
# one holds 4,000 of the other spellings and is asked about more every turn, so it never gets to help.
REMEMBERED = {("bot.knowledge.lookup", n) for n in ("_the_same_words", "_wanted", "_wanted_bare")}
DROPPED = {("bot.knowledge.maths", "_BIN_OPS"), ("bot.knowledge.maths", "_UNARY_OPS")}
LIB_CALLS = {
    "re.compile", "re.search", "re.match", "re.fullmatch", "re.findall", "re.finditer", "re.split", "re.sub", "re.subn",
    "re.escape", "random.choice", "random.Random", "random.seed", "random.getstate", "random.setstate", "copy.deepcopy",
    "datetime.date", "datetime.timedelta", "datetime.datetime", "math.log", "math.log10", "math.floor", "math.ceil",
    "math.sqrt", "math.sin", "math.cos", "math.asin", "math.radians", "calendar.monthrange", "unicodedata.normalize",
    "unicodedata.combining", "itertools.product", "fractions.Fraction", "decimal.Decimal", "hashlib.sha1",
    "difflib.SequenceMatcher", "ast.parse", "re.Pattern"}
LIB_ALIASES = {"datetime.date.today": "datetime_today", "datetime.datetime.now": "datetime_now"}
TYPE_METHODS = {"dict.fromkeys": "dict_fromkeys", "str.maketrans": "str_maketrans", "int.from_bytes": "int_from_bytes",
                "str.lower": "str_lower", "str.strip": "str_strip", "str.title": "str_title", "str.upper": "str_upper",
                "str.capitalize": "str_capitalize", "str.isdigit": "str_isdigit", "str.isalpha": "str_isalpha"}
BUILTINS = {
    "str", "int", "float", "bool", "list", "tuple", "dict", "set", "frozenset", "object", "len", "any", "all", "sorted",
    "reversed", "enumerate", "zip", "map", "range", "sum", "min", "max", "abs", "round", "divmod", "next", "iter", "id",
    "ord", "chr", "callable", "isinstance", "hasattr", "format", "repr", "print", "hash", "Exception", "ValueError",
    "TypeError", "KeyError", "IndexError", "AttributeError", "ImportError", "ZeroDivisionError"}
RENAMED = {"getattr": "getattr_", "type": "type_"}
KINDS = {"Exception", "ValueError", "TypeError", "KeyError", "IndexError", "AttributeError", "ImportError", "NameError",
         "ZeroDivisionError", "OverflowError", "SyntaxError", "StopIteration", "RuntimeError"}
BIN = {ast.Add: "add", ast.Sub: "sub", ast.Mult: "mul", ast.Div: "div", ast.FloorDiv: "floor_div", ast.Mod: "rem",
       ast.Pow: "pow", ast.BitOr: "bit_or", ast.BitAnd: "bit_and", ast.BitXor: "bit_xor"}
INPLACE = {ast.Add: "iadd", ast.BitOr: "ior", ast.BitAnd: "iand", ast.Sub: "isub"}
KEYWORDS = set("""as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub
ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do
final macro override priv typeof unsized virtual yield try gen rt""".split())
BIG = 24  # a display with more items than this that are not constants is built by pushing


class Unsupported(Exception):
    pass


def ident(name):
    return name + "_" if name in KEYWORDS else name


def rust_str(s):
    out = []
    for c in s:
        if c in "\"\\":
            out.append("\\" + c)
        elif c == "\n":
            out.append("\\n")
        elif c == "\t":
            out.append("\\t")
        elif c == "\r":
            out.append("\\r")
        elif ord(c) < 32 or 0x7f <= ord(c) < 0xa1 or ord(c) in (0xad, 0xfeff) or 0x200b <= ord(c) <= 0x200f \
                or 0x2028 <= ord(c) <= 0x202e or 0x2066 <= ord(c) <= 0x2069 or 0x300 <= ord(c) < 0x370:
            out.append("\\u{%x}" % ord(c))
        else:
            out.append(c)
    return '"' + "".join(out) + '"'


def literal_text(v):
    """A constant as the data files write it."""
    if isinstance(v, str):
        text = json.dumps(v, ensure_ascii=False)
        return "".join("\\u%04x" % ord(c) if c in "\x7f\x85\u2028\u2029\ufeff" else c for c in text)
    if v is None or isinstance(v, bool):
        return str(v)
    if isinstance(v, (int, float)):
        return repr(v)
    if isinstance(v, tuple):
        return "(" + ", ".join(map(literal_text, v)) + ")"
    if isinstance(v, list):
        return "[" + ", ".join(map(literal_text, v)) + "]"
    if isinstance(v, dict):
        return "{" + ", ".join(literal_text(a) + ": " + literal_text(b) for a, b in v.items()) + "}"
    raise Unsupported("literal %r" % (v,))


NOT_CONST = object()


def fold(e, mutable=False):
    """The value of a constant expression, or NOT_CONST. Lists and dicts only where asked for."""
    if isinstance(e, ast.Constant):
        return e.value if not isinstance(e.value, (bytes, complex, type(Ellipsis))) else NOT_CONST
    if isinstance(e, ast.UnaryOp) and isinstance(e.op, ast.USub):
        v = fold(e.operand)
        return -v if isinstance(v, (int, float)) and not isinstance(v, bool) else NOT_CONST
    if isinstance(e, ast.BinOp) and isinstance(e.op, ast.Add):
        a = fold(e.left)
        b = fold(e.right) if isinstance(a, str) else NOT_CONST
        return a + b if isinstance(b, str) else NOT_CONST
    if isinstance(e, ast.Tuple) or (mutable and isinstance(e, ast.List)):
        items = [fold(x, mutable) for x in e.elts]
        if any(x is NOT_CONST for x in items):
            return NOT_CONST
        return tuple(items) if isinstance(e, ast.Tuple) else items
    if mutable and isinstance(e, ast.Dict) and None not in e.keys:
        out = {}
        for k, v in zip(e.keys, e.values):
            k, v = fold(k), fold(v, mutable)
            if k is NOT_CONST or v is NOT_CONST:
                return NOT_CONST
            if k in out and type(k) is not type(next(x for x in out if x == k)):
                return NOT_CONST
            out[k] = v
        return out
    return NOT_CONST


class Module:
    def __init__(self, name, path, package):
        self.name, self.package = name, package
        self.source = open(path, encoding="utf-8").read()
        self.tree = ast.parse(self.source)
        # Some are only imported from inside a function, once a line asks for them.
        self.live = importlib.import_module(name)
        self.parts = name.split(".")[1:]
        self.rust = "crate" + "".join("::" + ident(p) for p in self.parts)
        self.pkg = name if package else name.rsplit(".", 1)[0]
        self.slots, self.unstable, self.defs, self.consts = {}, set(), {}, {}
        self.first_const = 0
        self.def_names = collections.Counter()


modules, order = {}, []
for folder, dirs, files in os.walk(os.path.join(ROOT, "bot")):
    dirs.sort()
    for f in sorted(files):
        if f.endswith(".py"):
            path = os.path.join(folder, f)
            parts = os.path.relpath(path, ROOT)[:-3].split(os.sep)
            package = parts[-1] == "__init__"
            name = ".".join(parts[:-1] if package else parts)
            if name not in SKIP:
                modules[name] = Module(name, path, package)
order = sorted(modules)
for i, name in enumerate(order):
    modules[name].id = i


def bound_names(node, into, comp=False):
    """Names a statement list binds in its own scope, in order of appearance."""
    def visit(n):
        if isinstance(n, (ast.FunctionDef, ast.ClassDef)):
            into.append((n.name, n))
            for d in n.decorator_list:
                visit(d)
            if isinstance(n, ast.FunctionDef):
                for d in n.args.defaults + [d for d in n.args.kw_defaults if d]:
                    visit(d)
            return
        if isinstance(n, (ast.Lambda, ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)):
            return
        if isinstance(n, (ast.Import, ast.ImportFrom)):
            for a in n.names:
                into.append(((a.asname or a.name).split(".")[0], n))
            return
        if isinstance(n, ast.Name) and isinstance(n.ctx, (ast.Store, ast.Del)):
            into.append((n.id, n))
        if isinstance(n, ast.ExceptHandler) and n.name:
            into.append((n.name, n))
        for c in ast.iter_child_nodes(n):
            visit(c)
    for n in node:
        visit(n)


def describe(value):
    """What a value found in the running original stands for: a module, a function, a library thing."""
    if isinstance(value, types.ModuleType):
        if value.__name__ in modules:
            return ("mod", modules[value.__name__])
        if value.__name__ in LIBS:
            return ("lib", value.__name__)
    if isinstance(value, types.FunctionType) and value.__module__ in modules:
        home = modules[value.__module__]
        d = home.defs.get(value.__code__.co_firstlineno)
        if d is not None and d.name == value.__code__.co_name and home.live.__dict__.get(d.name) is value \
                and d.name not in home.unstable:
            return ("fn", d)
    for lib in ("fractions.Fraction", "decimal.Decimal", "math.floor", "math.log10", "math.log", "math.ceil", "copy.deepcopy"):
        mod, attr = lib.split(".")
        if mod in sys.modules and getattr(sys.modules[mod], attr) is value:
            return ("lib", lib)
    return None


slot_count = 0
for name in order:
    m = modules[name]
    names = []
    bound_names(m.tree.body, names)
    for n, _ in names:
        if n not in m.slots:
            m.slots[n] = slot_count
            slot_count += 1
    # A name bound twice means whatever it was given last when it is read, so it is read then.
    bound = collections.defaultdict(set)
    for n, node in names:
        if isinstance(node, (ast.Import, ast.ImportFrom)):
            of = describe(m.live.__dict__.get(n))
            bound[n].add(of[1] if of and of[0] == "lib" else (getattr(node, "module", None), getattr(node, "level", 0)))
        else:
            bound[n].add(id(node))
    m.unstable.update(n for n, how in bound.items() if len(how) > 1)
    for n in ast.walk(m.tree):
        if isinstance(n, ast.Global):
            m.unstable.update(n.names)
            for g in n.names:
                if g not in m.slots:
                    m.slots[g] = slot_count
                    slot_count += 1
    for n in m.tree.body:
        for d in ast.walk(n) if not isinstance(n, (ast.FunctionDef, ast.ClassDef)) else [n]:
            if isinstance(d, ast.FunctionDef):
                m.def_names[d.name] += 1
                d.rust_name = ident(d.name) + ("_%d" % m.def_names[d.name] if m.def_names[d.name] > 1 else "")
                d.module = m
                first = d.decorator_list[0].lineno if d.decorator_list else d.lineno
                m.defs[first] = d
# An attribute set on a module from outside makes that name unstable too.
for m in modules.values():
    for n in ast.walk(m.tree):
        if isinstance(n, ast.Attribute) and isinstance(n.ctx, ast.Store) and isinstance(n.value, ast.Name):
            target = getattr(m.live, n.value.id, None) if m.live else None
            if isinstance(target, types.ModuleType) and target.__name__ in modules:
                modules[target.__name__].unstable.add(n.attr)


def global_ref(m, name):
    """What `name` at the top level of module `m` is."""
    if name in m.slots:
        if name not in m.unstable and m.live is not None and name in m.live.__dict__:
            d = describe(m.live.__dict__[name])
            if d:
                return d
        return ("glob", m, name)
    sub = m.name + "." + name
    if m.package and sub in modules:
        return ("mod", modules[sub])
    return None


class Scope:
    """A function's names: its own, and which of them inner functions share."""

    def __init__(self, node, parent, gen):
        self.node, self.parent = node, parent
        self.comps = []
        a = node.args
        self.params = [x.arg for x in a.posonlyargs + a.args + a.kwonlyargs]
        self.extra = [x.arg for x in (a.vararg, a.kwarg) if x]
        body = node.body if isinstance(node, ast.FunctionDef) else []
        found = []
        bound_names(body, found)
        self.globals = {g for n in self.own_nodes(body) if isinstance(n, ast.Global) for g in n.names}
        self.bindings = collections.defaultdict(list)
        for p in self.params + self.extra:
            self.bindings[p].append(None)
        for name, n in found:
            if name not in self.globals:
                self.bindings[name].append(n)
        self.locals = set(self.bindings)
        self.alias = {}
        handlers = {id(x) for n in self.own_nodes(body) if isinstance(n, ast.ExceptHandler) for x in ast.walk(n)}
        for name, nodes in self.bindings.items():
            real = [n for n in nodes if id(n) not in handlers]
            if real and all(isinstance(n, (ast.Import, ast.ImportFrom)) for n in real):
                found = [gen.imported(n, name) for n in real]
                if found[0] and all(f == found[0] for f in found):
                    self.alias[name] = found[0]
        # Names shared with an inner function: by value when they are settled before it is made.
        self.cells = set()
        loops = {id(x) for n in self.own_nodes(body) if isinstance(n, (ast.For, ast.While)) for x in ast.walk(n)}
        for inner in self.inner_functions(body if body else [node.body]):
            for name in free_names(inner):
                nodes = self.bindings.get(name)
                if not nodes or name in self.alias:
                    continue
                one = nodes[0]
                settled = len(nodes) == 1 and (one is None or (one.lineno < inner.lineno and id(one) not in loops
                                                              and not isinstance(one, ast.FunctionDef)))
                if not settled:
                    self.cells.add(name)
        self.is_generator = any(isinstance(n, (ast.Yield, ast.YieldFrom)) for n in self.own_nodes(body))

    def own_nodes(self, body):
        todo = list(body)
        while todo:
            n = todo.pop()
            yield n
            if not isinstance(n, (ast.FunctionDef, ast.Lambda)):
                todo.extend(ast.iter_child_nodes(n))

    def inner_functions(self, body):
        return [n for n in self.own_nodes(body) if isinstance(n, (ast.FunctionDef, ast.Lambda))]


def free_names(fn):
    """Names an inner function reads that it does not bind itself."""
    a = fn.args
    bound = {x.arg for x in a.posonlyargs + a.args + a.kwonlyargs + [y for y in (a.vararg, a.kwarg) if y]}
    body = fn.body if isinstance(fn, ast.FunctionDef) else [fn.body]
    if isinstance(fn, ast.FunctionDef):
        found = []
        bound_names(body, found)
        bound |= {n for n, _ in found}
    used = set()

    def visit(n, bound):
        if isinstance(n, (ast.FunctionDef, ast.Lambda)):
            used.update(free_names(n) - bound)
            for d in n.args.defaults + [d for d in n.args.kw_defaults if d]:
                visit(d, bound)
            return
        if isinstance(n, (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)):
            inner = set(bound)
            for g in n.generators:
                visit(g.iter, inner)
                inner |= {x.id for x in ast.walk(g.target) if isinstance(x, ast.Name)}
                for i in g.ifs:
                    visit(i, inner)
            for part in ([n.key, n.value] if isinstance(n, ast.DictComp) else [n.elt]):
                visit(part, inner)
            return
        if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Load) and n.id not in bound:
            used.add(n.id)
        for c in ast.iter_child_nodes(n):
            visit(c, bound)
    for n in body:
        visit(n, bound)
    return used


class Gen:
    """Writes the Rust for one module."""

    def __init__(self, m):
        self.m = m
        self.lines, self.depth = [], 0
        self.scope = None
        self.labels = 0
        self.attempt = None      # the label errors go to, inside a `try`
        self.fin = None          # the label a `return` goes to, inside a `try ... finally`
        self.loops = []
        self.assigned = set()
        self.once = False        # at the top level, outside any loop: code that runs one time
        self.comps = []          # names bound by the comprehensions being written

    # --- output

    def put(self, text):
        self.lines.append("    " * self.depth + text)

    def label(self):
        self.labels += 1
        return self.labels

    def captured(self, write):
        """Run `write`, and return what it wrote as one string."""
        saved, self.lines = self.lines, []
        write()
        out, self.lines = self.lines, saved
        return "\n".join(out)

    def tri(self, e):
        return "rt::tr!('t%d, %s)" % (self.attempt, e) if self.attempt else e + "?"

    def fail(self, e):
        self.put(("break 't%d Err(%s);" % (self.attempt, e)) if self.attempt else "return Err(%s);" % e)

    def ret(self, e):
        if self.fin:
            self.put("break 't%d Ok(Some(%s));" % (self.fin, e))
        else:
            self.put("return Ok(%s);" % e)

    # --- constants and names

    def const(self, v):
        text = literal_text(v)
        at = self.m.consts.setdefault(text, len(self.m.consts))
        note = ""
        if isinstance(v, str) and len(v) <= 60 and "*/" not in v and "/*" not in v:
            note = " /* %s */" % rust_str(v)[1:-1]
        return "rt::k(K + %d%s)" % (at, note)

    def imported(self, n, name):
        """What an import statement binds to `name`, resolved in the running original."""
        for a in n.names:
            if (a.asname or a.name).split(".")[0] != name:
                continue
            if isinstance(n, ast.Import):
                if a.name in LIBS:
                    return ("lib", a.name)
                if a.name in modules and a.asname:
                    return ("mod", modules[a.name])
                raise Unsupported("import " + a.name)
            source = self.import_source(n)
            if source in modules:
                return global_ref(modules[source], a.name)
            if source in LIBS:
                return ("lib", source + "." + a.name)
            raise Unsupported("from %s import" % source)
        return None

    def import_source(self, n):
        if not n.level:
            return n.module
        base = self.m.pkg
        for _ in range(n.level - 1):
            base = base.rsplit(".", 1)[0]
        return base + "." + n.module if n.module else base

    def find(self, name):
        """(kind, detail) for a name read here."""
        if any(name in c for c in self.comps):
            return ("local", None)
        s = self.scope
        while s:
            if name in s.alias:
                return s.alias[name]
            if name in s.locals:
                if name in s.cells:
                    return ("cell", s)
                return ("local", s)
            if any(name in c for c in s.comps):
                return ("local", None)
            s = s.parent
        g = global_ref(self.m, name)
        if g:
            return g
        if name in ("__name__", "__package__", "__path__"):
            return ("dunder", name)
        if hasattr(builtins, name):
            return ("bi", name)
        return ("missing", name)

    def static(self, e):
        """What an expression names, when that is settled before the program runs."""
        if isinstance(e, ast.Name):
            return self.find(e.id)
        if isinstance(e, ast.Attribute):
            base = self.static(e.value)
            if base and base[0] == "mod":
                return global_ref(base[1], e.attr) or ("noattr", base[1], e.attr)
            if base and base[0] == "lib":
                return ("lib", base[1] + "." + e.attr)
            if base and base[0] == "bi" and base[1] + "." + e.attr in TYPE_METHODS:
                return ("tm", base[1] + "." + e.attr)
        return None

    def slot(self, m, name):
        return ("n::" if m is self.m else m.rust + "::n::") + "G_" + name

    def fn_path(self, d):
        return ("self" if d.module is self.m else d.module.rust) + "::" + d.rust_name

    def lib_value(self, path):
        if path in ("re.I", "re.IGNORECASE", "re.X", "re.VERBOSE", "re.S", "re.DOTALL", "re.M", "re.MULTILINE"):
            import re
            return "V::Int(%d)" % int(getattr(re, path[3:]))
        if path in LIB_ALIASES:
            return "V::Builtin(B::%s)" % LIB_ALIASES[path]
        if path in LIB_CALLS:
            return "V::Builtin(B::%s)" % path.replace(".", "_")
        if path == "string.punctuation":
            import string
            return self.const(string.punctuation) + ".clone()"
        if path in ("datetime.timezone.utc", "decimal.ROUND_HALF_UP"):
            return "V::None"
        if path == "sys.argv":
            return "V::list(vec![])"  # only the modules' own self-checks read it
        raise Unsupported("library name " + path)

    def load(self, ref, e):
        kind = ref[0]
        if kind == "local":
            v = "v_" + e.id
            if ref[1] is self.scope and ref[1] is not None and e.id not in self.assigned:
                return self.tri("rt::bound(&%s, %s)" % (v, rust_str(e.id)))
            return v + ".clone()"
        if kind == "cell":
            if ref[1] is self.scope and e.id in self.assigned:
                return "v_%s.get()" % e.id
            return self.tri("rt::bound(&v_%s.get(), %s)" % (e.id, rust_str(e.id)))
        if kind == "mod":
            return "V::Module(%s::ID)" % ref[1].rust
        if kind == "fn":
            return "rt::g(%s)" % self.slot(ref[1].module, ref[1].name)
        if kind == "glob":
            if self.scope is None:
                return self.tri("rt::g_checked(%s, %s)" % (self.slot(ref[1], ref[2]), rust_str(ref[2])))
            return "rt::g(%s)" % self.slot(ref[1], ref[2])
        if kind == "bi":
            if ref[1] in BUILTINS or ref[1] in RENAMED:
                return "V::Builtin(B::%s)" % RENAMED.get(ref[1], ref[1])
            raise Unsupported("builtin " + ref[1])
        if kind == "lib":
            return self.lib_value(ref[1])
        if kind == "tm":
            return "V::Builtin(B::%s)" % TYPE_METHODS[ref[1]]
        if kind == "dunder":
            return self.const(self.m.pkg if ref[1] == "__package__" else self.m.name) + ".clone()"
        if kind == "missing":
            print("  name never bound: %s in %s" % (ref[1], self.m.name))
            return self.tri("rt::unbound(%s)" % rust_str(ref[1]))
        if kind == "noattr":
            return self.tri("rt::getattr(&V::Module(%s::ID), %s)" % (ref[1].rust, rust_str(ref[2])))
        raise Unsupported(str(ref))

    # --- expressions

    def ref(self, e):
        """An expression as `&V`."""
        v = fold(e)
        if v is not NOT_CONST and isinstance(v, (str, tuple)):
            return self.const(v)
        if isinstance(e, ast.Name):
            own = self.own(e)
            if own == "v_%s.clone()" % e.id:
                return "&v_" + e.id
            return "&" + own
        return "&" + self.own(e)

    def own(self, e):
        """An expression as `V`."""
        v = fold(e, self.once)
        if v is not NOT_CONST:
            if v is None:
                return "V::None"
            if isinstance(v, bool):
                return "V::Bool(%s)" % str(v).lower()
            if isinstance(v, int):
                return "V::Int(%d)" % v
            if isinstance(v, float):
                return "V::Float(%r)" % v if abs(v) < 1e300 else "V::Float(f64::INFINITY)"
            if isinstance(v, (str, tuple)) or v:
                return self.const(v) + ".clone()"
        return getattr(self, "x_" + type(e).__name__)(e)

    def x_Name(self, e):
        return self.load(self.find(e.id), e)

    def x_Attribute(self, e):
        ref = self.static(e)
        if ref:
            return self.load(ref, e)
        return self.tri("rt::getattr(%s, %s)" % (self.ref(e.value), rust_str(e.attr)))

    def is_test(self, e):
        if isinstance(e, (ast.Compare,)) or (isinstance(e, ast.UnaryOp) and isinstance(e.op, ast.Not)):
            return True
        if isinstance(e, ast.Call) and isinstance(e.func, ast.Name) and self.find(e.func.id)[0] == "bi":
            if e.func.id in ("isinstance", "bool") and len(e.args) == (2 if e.func.id == "isinstance" else 1):
                return True
            return e.func.id in ("any", "all") and isinstance(e.args[0], ast.GeneratorExp)
        return False

    def test(self, e):
        """An expression as a Rust `bool`: its truth."""
        if isinstance(e, ast.UnaryOp) and isinstance(e.op, ast.Not):
            return "!" + self.test(e.operand)
        if isinstance(e, ast.BoolOp):
            return "(" + (" && " if isinstance(e.op, ast.And) else " || ").join(self.test(v) for v in e.values) + ")"
        if isinstance(e, ast.Compare):
            return self.compare(e)
        if isinstance(e, ast.Constant):
            return "true" if e.value else "false"
        if self.is_test(e):
            if e.func.id == "bool":
                return self.test(e.args[0])
            if e.func.id == "isinstance":
                kinds = e.args[1].elts if isinstance(e.args[1], ast.Tuple) else [e.args[1]]
                names = []
                for k in kinds:
                    ref = self.static(k)
                    if ref and ref[0] == "bi" and ref[1] in BUILTINS:
                        names.append("B::" + ref[1])
                    elif ref and ref[0] == "lib" and ref[1] in LIB_CALLS:
                        names.append("B::" + ref[1].replace(".", "_"))
                if len(names) == len(kinds):
                    return "rt::isa(%s, &[%s])" % (self.ref(e.args[0]), ", ".join(names))
                return self.tri("rt::isinstance(%s, %s)" % (self.ref(e.args[0]), self.ref(e.args[1])))
            return self.any_all(e.args[0], e.func.id == "any")
        if isinstance(e, ast.BinOp) and isinstance(e.op, ast.BitAnd):
            return self.tri("rt::meets(%s, %s)" % (self.ref(e.left), self.ref(e.right)))
        return "rt::truthy(%s)" % self.ref(e)

    def any_all(self, gen, any_):
        n = self.label()

        def inner():
            test = self.test(gen.elt)
            self.put("if %s%s { r%d = %s; break 'g%d; }" % ("" if any_ else "!", test, n, "true" if any_ else "false", n))
        body = self.captured(lambda: self.nest(gen.generators, inner, "'g%d: " % n))
        return "{ let mut r%d = %s;\n%s\nr%d }" % (n, "false" if any_ else "true", body, n)

    def compare_one(self, op, a, b, left, right):
        def text(x):
            return x.value if isinstance(x, ast.Constant) and isinstance(x.value, str) else None
        if isinstance(op, (ast.Eq, ast.NotEq)):
            no = "!" if isinstance(op, ast.NotEq) else ""
            if right is not None and text(right) is not None:
                return "%srt::eq_str(%s, %s)" % (no, a, rust_str(text(right)))
            if left is not None and text(left) is not None:
                return "%srt::eq_str(%s, %s)" % (no, b, rust_str(text(left)))
            return "%srt::eq(%s, %s)" % (no, a, b)
        if isinstance(op, (ast.Is, ast.IsNot)):
            no = "!" if isinstance(op, ast.IsNot) else ""
            if b == "&V::None":
                return "%srt::is_none(%s)" % (no, a)
            return "%srt::is(%s, %s)" % (no, a, b)
        if isinstance(op, (ast.In, ast.NotIn)):
            no = "!" if isinstance(op, ast.NotIn) else ""
            return no + self.tri("rt::contains(%s, %s)" % (b, a))
        name = {ast.Lt: "lt", ast.LtE: "le", ast.Gt: "gt", ast.GtE: "ge"}[type(op)]
        return self.tri("rt::%s(%s, %s)" % (name, a, b))

    def container(self, e):
        """The right side of `in`: a display of constants is looked at as a tuple."""
        if isinstance(e, (ast.List, ast.Set)):
            v = fold(ast.Tuple(elts=e.elts, ctx=ast.Load()))
            if v is not NOT_CONST:
                return self.const(v)
        return self.ref(e)

    def compare(self, e):
        if len(e.ops) == 1:
            right = self.container(e.comparators[0]) if isinstance(e.ops[0], (ast.In, ast.NotIn)) else self.ref(e.comparators[0])
            return self.compare_one(e.ops[0], self.ref(e.left), right, e.left, e.comparators[0])
        n = self.label()
        items = [e.left] + e.comparators
        out = "{ let c%d_0 = %s; " % (n, self.own(items[0]))
        for i, op in enumerate(e.ops):
            right = self.container(items[i + 1]) if isinstance(op, (ast.In, ast.NotIn)) else None
            out += "let c%d_%d = %s; " % (n, i + 1, right[1:] if right and right[0] == "&" else
                                         (right + ".clone()" if right else self.own(items[i + 1])))
            test = self.compare_one(op, "&c%d_%d" % (n, i), "&c%d_%d" % (n, i + 1), None, None)
            out += "%s%s" % (test, " && { " if i + 1 < len(e.ops) else "")
        return out + " }" * len(e.ops)

    def x_Compare(self, e):
        return "V::Bool(%s)" % self.test(e)

    def x_UnaryOp(self, e):
        if isinstance(e.op, ast.Not):
            return "V::Bool(%s)" % self.test(e)
        if isinstance(e.op, ast.USub):
            return self.tri("rt::neg(%s)" % self.ref(e.operand))
        raise Unsupported("unary " + type(e.op).__name__)

    def x_BoolOp(self, e):
        stop = "" if isinstance(e.op, ast.Or) else "!"
        out = self.own(e.values[-1])
        if all(self.is_test(v) for v in e.values):
            return "V::Bool(%s)" % self.test(e)
        for v in reversed(e.values[:-1]):
            n = self.label()
            out = "{ let o%d = %s; if %srt::truthy(&o%d) { o%d } else { %s } }" % (n, self.own(v), stop, n, n, out)
        return out

    def x_BinOp(self, e):
        return self.tri("rt::%s(%s, %s)" % (BIN[type(e.op)], self.ref(e.left), self.ref(e.right)))

    def x_IfExp(self, e):
        return "if %s { %s } else { %s }" % (self.test(e.test), self.own(e.body), self.own(e.orelse))

    def x_Subscript(self, e):
        if isinstance(e.slice, ast.Slice):
            parts = [self.ref(x) if x else "&V::None" for x in (e.slice.lower, e.slice.upper, e.slice.step)]
            return self.tri("rt::slice(%s, %s)" % (self.ref(e.value), ", ".join(parts)))
        return self.tri("rt::index(%s, %s)" % (self.ref(e.value), self.ref(self.subscript(e))))

    @staticmethod
    def subscript(e):
        return e.slice.value if type(e.slice).__name__ == "Index" else e.slice

    def x_JoinedStr(self, e):
        n = self.label()
        out = "{ let mut s%d = String::new(); " % n
        for part in e.values:
            if isinstance(part, ast.Constant):
                out += "s%d.push_str(%s); " % (n, rust_str(part.value))
                continue
            if part.conversion in (ord("r"), ord("s")):
                raise Unsupported("conversion")
            if part.format_spec is None:
                out += "rt::push_str(&mut s%d, %s); " % (n, self.ref(part.value))
            else:
                out += self.tri("rt::push_format(&mut s%d, %s, %s)" % (n, self.ref(part.value), self.ref(part.format_spec))) + "; "
        return out + "V::from(s%d) }" % n

    def items(self, elts):
        """A display's items as a `Vec<V>`."""
        if not any(isinstance(x, ast.Starred) for x in elts) and len(elts) <= BIG:
            return "vec![%s]" % ", ".join(self.own(x) for x in elts)
        n = self.label()
        out = ["{ let mut i%d: Vec<V> = Vec::new();" % n]
        for x in elts:
            if isinstance(x, ast.Starred):
                out.append("i%d.extend(%s);" % (n, self.tri("rt::collect(%s)" % self.ref(x.value))))
            else:
                out.append("i%d.push(%s);" % (n, self.own(x)))
        return "\n".join(out) + " i%d }" % n

    def x_Tuple(self, e):
        return "V::tuple(%s)" % self.items(e.elts)

    def x_List(self, e):
        return "V::list(%s)" % self.items(e.elts)

    def x_Set(self, e):
        v = fold(ast.Tuple(elts=e.elts, ctx=ast.Load()))
        if v is not NOT_CONST:
            # CPython stores a set display of three or more constants as a frozenset.
            return "rt::const_set(%s, %s)" % (self.const(v), "true" if len(v) > 2 else "false")
        return self.tri("rt::set(%s)" % self.items(e.elts))

    def x_Dict(self, e):
        n = self.label()
        if not e.keys:
            return "V::dict(rt::Dict::default())"
        out = "{ let mut d%d = rt::Dict::default();\n" % n
        for k, v in zip(e.keys, e.values):
            if k is None:
                out += self.tri("rt::dict_update(&mut d%d, %s)" % (n, self.ref(v))) + ";\n"
            else:
                out += self.tri("rt::dict_put(&mut d%d, %s, %s)" % (n, self.own(k), self.own(v))) + ";\n"
        return out + "V::dict(d%d) }" % n

    # --- comprehensions

    def nest(self, generators, inner, label=""):
        """Write the loops of a comprehension around `inner`."""
        scopes = 0
        saved_once, self.once = self.once, False
        for i, g in enumerate(generators):
            n = self.label()
            source = self.iterate(g.iter)
            self.put("%sfor x%d in %s {" % (label if i == 0 else "", n, source))
            names = {x.id for x in ast.walk(g.target) if isinstance(x, ast.Name)}
            self.comps.append(names)
            scopes += 1
            self.bind_let(g.target, "x%d" % n)
            for test in g.ifs:
                self.put("if !%s { continue; }" % self.test(test))
        inner()
        for _ in generators:
            self.put("}")
        del self.comps[len(self.comps) - scopes:]
        self.once = saved_once

    def iterate(self, e):
        """An expression as a Rust iterator over `V`."""
        if isinstance(e, ast.GeneratorExp):
            return self.collected(e) + ".into_iter()"
        return self.tri("rt::iter(%s)" % self.ref(e))

    def bind_let(self, target, source):
        if isinstance(target, ast.Name):
            self.put("let v_%s = %s;" % (target.id, source))
            return
        n = self.label()
        self.unpack(target, source, n)
        for i, t in enumerate(target.elts):
            self.bind_let(t.value if isinstance(t, ast.Starred) else t, "u%d[%d].clone()" % (n, i))

    def unpack(self, target, source, n):
        stars = [i for i, t in enumerate(target.elts) if isinstance(t, ast.Starred)]
        source = source[:-8] if source.endswith(".clone()") and " " not in source else source
        source = source if source.startswith("rt::k(") else "&" + source
        if stars:
            call = "rt::unpack_star(%s, %d, %d)" % (source, stars[0], len(target.elts) - stars[0] - 1)
        else:
            call = "rt::unpack(%s, %d)" % (source, len(target.elts))
        self.put("let u%d = %s;" % (n, self.tri(call)))

    def collected(self, e):
        """The items of a comprehension as a `Vec<V>`."""
        n = self.label()
        body = self.captured(lambda: self.nest(e.generators, lambda: self.put("l%d.push(%s);" % (n, self.own(e.elt)))))
        return "{ let mut l%d: Vec<V> = Vec::new();\n%s\nl%d }" % (n, body, n)

    def x_ListComp(self, e):
        return "V::list(%s)" % self.collected(e)

    def x_GeneratorExp(self, e):
        return "rt::generator(%s)" % self.collected(e)

    def raw_set(self, e):
        n = self.label()

        def inner():
            self.put("let y%d = %s;" % (n, self.own(e.elt)))
            self.put(self.tri("rt::set_put(&mut t%d, y%d)" % (n, n)) + ";")
        body = self.captured(lambda: self.nest(e.generators, inner))
        return "{ let mut t%d = rt::Set::default();\n%s\nt%d }" % (n, body, n)

    def x_SetComp(self, e):
        return "V::set(%s)" % self.raw_set(e)

    def x_DictComp(self, e):
        n = self.label()

        def inner():
            self.put("let (a%d, b%d) = (%s, %s);" % (n, n, self.own(e.key), self.own(e.value)))
            self.put(self.tri("rt::dict_put(&mut d%d, a%d, b%d)" % (n, n, n)) + ";")
        body = self.captured(lambda: self.nest(e.generators, inner))
        return "{ let mut d%d = rt::Dict::default();\n%s\nV::dict(d%d) }" % (n, body, n)

    # --- calls

    def args(self, e):
        """(`&[V]`, `&[(&str, V)]`) for a call."""
        if any(isinstance(a, ast.Starred) for a in e.args):
            args = "&" + self.items(e.args)
        else:
            args = "&[%s]" % ", ".join(self.own(a) for a in e.args)
        if any(k.arg is None for k in e.keywords):
            n = self.label()
            kw = "&{ let mut w%d: Vec<(&'static str, V)> = Vec::new(); " % n
            for k in e.keywords:
                if k.arg is None:
                    kw += "w%d.extend(%s); " % (n, self.tri("rt::keywords(%s)" % self.ref(k.value)))
                else:
                    kw += "w%d.push((%s, %s)); " % (n, rust_str(k.arg), self.own(k.value))
            return args, kw + "w%d }" % n
        return args, "&[%s]" % ", ".join("(%s, %s)" % (rust_str(k.arg), self.own(k.value)) for k in e.keywords)

    def direct(self, d, e):
        """A call to a function known by name, with its arguments put in place; None if it cannot be."""
        a = d.args
        if any(isinstance(x, ast.Starred) for x in e.args) or any(k.arg is None for k in e.keywords) or a.kwarg:
            return None
        positional = a.posonlyargs + a.args
        params = [x.arg for x in positional + a.kwonlyargs]
        given = {}
        for name, v in zip(params, e.args[:len(positional)]):
            given[name] = v
        rest = e.args[len(positional):]
        if rest and not a.vararg:
            return None
        for k in e.keywords:
            if k.arg not in params or k.arg in given:
                return None
            given[k.arg] = k.value
        defaults = dict(zip([x.arg for x in positional][len(positional) - len(a.defaults):], a.defaults))
        defaults.update({x.arg: v for x, v in zip(a.kwonlyargs, a.kw_defaults) if v is not None})
        out = []
        for i, name in enumerate(params):
            if name in given:
                out.append(self.own(given[name]))
            elif name in defaults:
                v = fold(defaults[name])
                if v is None or isinstance(v, (bool, int, float)):
                    out.append(self.own(defaults[name]))
                else:
                    out.append("rt::default(%s, %d)" % (self.slot(d.module, d.name), i))
            else:
                return None
        if a.vararg:
            out.append("V::tuple(vec![%s])" % ", ".join(self.own(x) for x in rest))
        return self.tri("%s(&[%s])" % (self.fn_path(d), ", ".join(out)))

    def x_Call(self, e):
        ref = self.static(e.func)
        if ref:
            kind = ref[0]
            if kind == "fn":
                out = self.direct(ref[1], e)
                if out:
                    return out
            if kind == "bi":
                return self.builtin(ref[1], e)
            if kind == "tm":
                return self.tri("rt::b(B::%s, %s, %s)" % ((TYPE_METHODS[ref[1]],) + self.args(e)))
            if kind == "lib":
                return self.library(ref[1], e)
            return self.tri("rt::call(&%s, %s, %s)" % ((self.load(ref, e.func),) + self.args(e)))
        if isinstance(e.func, ast.Attribute):
            if e.func.attr == "ratio":
                return self.own(e.func.value)
            if e.func.attr == "join" and len(e.args) == 1 and isinstance(e.args[0], ast.GeneratorExp):
                return self.tri("rt::join(%s, %s)" % (self.ref(e.func.value), self.collected(e.args[0])))
            if not e.keywords and not any(isinstance(a, ast.Starred) for a in e.args):
                quick = {("lower", 0): "lower", ("split", 0): "split", ("get", 1): "get", ("strip", 0): "strip"}
                quick = quick.get((e.func.attr, len(e.args)))
                if quick:
                    return self.tri("rt::%s(%s)" % (quick, ", ".join([self.ref(e.func.value)] + [self.ref(a) for a in e.args])))
            return self.tri("rt::method(%s, %s, %s, %s)" % ((self.ref(e.func.value), rust_str(e.func.attr)) + self.args(e)))
        return self.tri("rt::call(%s, %s, %s)" % ((self.ref(e.func),) + self.args(e)))

    def builtin(self, name, e):
        if self.is_test(e):
            return "V::Bool(%s)" % self.test(e)
        if name == "globals":
            return self.tri("rt::namespace(ID)")
        if name == "vars":
            return self.tri("rt::namespace(%s::ID)" % self.static(e.args[0])[1].rust)
        gen = e.args[0] if e.args and isinstance(e.args[0], ast.GeneratorExp) else None
        if name == "len" and len(e.args) == 1:
            return "V::int(%s)" % self.tri("rt::len(%s)" % self.ref(e.args[0]))
        if name == "str" and len(e.args) == 1:
            return "rt::str(%s)" % self.ref(e.args[0])
        if gen and len(e.args) == 1 and not e.keywords:
            if name == "tuple":
                return "V::tuple(%s)" % self.collected(gen)
            if name == "list":
                return "V::list(%s)" % self.collected(gen)
            if name == "set":
                return "V::set(%s)" % self.raw_set(gen)
            if name == "frozenset":
                return "rt::freeze(%s)" % self.raw_set(gen)
        if gen and name == "next":
            n = self.label()
            body = self.captured(lambda: self.nest(gen.generators, lambda: self.put("break 'n%d %s;" % (n, self.own(gen.elt)))))
            if len(e.args) == 2:
                end = self.own(e.args[1])
            else:
                end = self.tri("rt::exhausted()")
            return "'n%d: { %s\n%s }" % (n, body, end)
        if name not in BUILTINS and name not in RENAMED:
            raise Unsupported("builtin " + name)
        return self.tri("rt::b(B::%s, %s, %s)" % ((RENAMED.get(name, name),) + self.args(e)))

    def library(self, path, e):
        if path == "importlib.import_module":
            return self.tri("rt::import_module(%s, %s)" % (self.ref(e.args[0]), rust_str(self.m.pkg)))
        if path == "pkgutil.iter_modules":
            return "rt::module_infos(ID)"
        if path == "functools.lru_cache":
            return "V::None"
        if path == "re.compile" and self.scope is None:
            flags = self.ref(e.args[1]) if len(e.args) > 1 else self.ref(e.keywords[0].value) if e.keywords else "&V::Int(0)"
            return self.tri("rt::pattern(%s, %s)" % (self.ref(e.args[0]), flags))
        name = LIB_ALIASES.get(path) or (path.replace(".", "_") if path in LIB_CALLS else None)
        if not name:
            raise Unsupported("library call " + path)
        return self.tri("rt::b(B::%s, %s, %s)" % ((name,) + self.args(e)))

    # --- functions

    def signature(self, node, name):
        a = node.args
        params = [x.arg for x in a.posonlyargs + a.args + a.kwonlyargs]
        return "rt::Sig { name: %s, params: &[%s], positional: %d, vararg: %s, kwarg: %s }" % (
            rust_str(name), ", ".join(map(rust_str, params)), len(a.posonlyargs + a.args),
            str(bool(a.vararg)).lower(), str(bool(a.kwarg)).lower())

    def defaults(self, node):
        a = node.args
        positional = a.posonlyargs + a.args
        out = ["V::Undef"] * (len(positional) - len(a.defaults)) + [self.own(d) for d in a.defaults]
        out += [self.own(d) if d is not None else "V::Undef" for d in a.kw_defaults]
        return "vec![%s]" % ", ".join(out) if a.defaults or any(a.kw_defaults) else "vec![]"

    def body(self, node, scope):
        """Write a function's body, up to and including what it returns."""
        saved = (self.scope, self.attempt, self.fin, self.loops, self.assigned, self.once, self.comps)
        scope.outer_comps = self.comps
        if self.scope:
            self.scope.comps = self.comps
        self.scope, self.attempt, self.fin, self.loops, self.once, self.comps = scope, None, None, [], False, []
        self.assigned = set(scope.params + scope.extra)
        self.put("let _depth = rt::enter()?;")
        for i, p in enumerate(scope.params + scope.extra):
            if p in scope.cells:
                self.put("let v_%s = rt::cell(a[%d].clone());" % (p, i))
            else:
                self.put("let mut v_%s = a[%d].clone();" % (p, i))
        for name in scope.bindings:
            if name in scope.params or name in scope.extra or name in scope.alias:
                continue
            self.put("let v_%s = rt::cell(V::Undef);" % name if name in scope.cells else "let mut v_%s = V::Undef;" % name)
        if scope.is_generator:
            self.put("let mut yielded: Vec<V> = Vec::new();")
        if isinstance(node, ast.Lambda):
            self.put("Ok(%s)" % self.own(node.body))
        else:
            ended = self.block(node.body)
            if not ended:
                self.put("Ok(rt::generator(yielded))" if scope.is_generator else "Ok(V::None)")
        self.scope, self.attempt, self.fin, self.loops, self.assigned, self.once, self.comps = saved
        if self.scope:
            self.scope.comps = []

    def closure(self, node, name):
        """An inner function or a lambda as a value."""
        scope = Scope(node, self.scope, self)
        defaults = self.defaults(node)
        shared = []
        for n in sorted(free_names(node)):
            kind, where = (self.find(n) + (None,))[:2]
            if kind in ("local", "cell"):
                shared.append(n)
        text = self.captured(lambda: self.body(node, scope))
        copies = " ".join("let v_%s = v_%s.clone();" % (n, n) for n in shared)
        return "{ static SIG: rt::Sig = %s; let defaults = %s; %s\nrt::def(&SIG, defaults, move |a: &[V]| -> R {\n%s\n}) }" % (
            self.signature(node, name), defaults, copies, text)

    def x_Lambda(self, e):
        return self.closure(e, "<lambda>")

    def top_function(self, node):
        """A module-level function."""
        doc = ast.get_docstring(node)
        self.put("")
        for line in (doc or "").split("\n") if doc else []:
            self.put(("/// " + line).rstrip())
        self.put("pub fn %s(a: &[V]) -> R {" % node.rust_name)
        self.depth += 1
        override = OVERRIDES.get((self.m.name, node.name))
        if override:
            self.put(override)
        elif (self.m.name, node.name) in REMEMBERED:
            self.put("thread_local! { static ANSWERS: rt::Answers = rt::Answers::default(); }")
            self.put("ANSWERS.with(|answers| answers.get(&a[0], || {")
            self.body(node, Scope(node, None, self))
            self.put("}))")
        else:
            self.body(node, Scope(node, None, self))
        self.depth -= 1
        self.put("}")
        self.put("static SIG_%s: rt::Sig = %s;" % (node.rust_name, self.signature(node, node.name)))

    def top_class(self, node):
        rows = []
        for item in node.body:
            if isinstance(item, ast.FunctionDef):
                item.rust_name = node.name + "_" + item.name
                self.top_function(item)
                self.put("fn %s_defaults() -> R<Vec<V>> { Ok(%s) }" % (item.rust_name, self.defaults(item)))
                rows.append("(%s, &SIG_%s, %s, %s_defaults)" % (rust_str(item.name), item.rust_name, item.rust_name, item.rust_name))
        self.put("static CLASS_%s: rt::Class = rt::Class { name: %s, methods: &[%s] };" % (
            node.name, rust_str(node.name), ", ".join(rows)))

    # --- statements

    def block(self, body):
        """Write statements. True when the end is never reached."""
        for s in body:
            if getattr(self, "s_" + type(s).__name__)(s):
                return True
        return False

    def s_Pass(self, s):
        pass

    def s_Global(self, s):
        pass

    def s_Expr(self, s):
        if isinstance(s.value, ast.Constant):
            return
        if isinstance(s.value, ast.Yield):
            self.put("yielded.push(%s);" % self.own(s.value.value))
            return
        self.put("let _ = %s;" % self.own(s.value))

    def s_Return(self, s):
        if self.scope.is_generator:
            self.ret("rt::generator(yielded)")
        else:
            self.ret(self.own(s.value) if s.value else "V::None")
        return True

    def s_Raise(self, s):
        name = s.exc.func.id if isinstance(s.exc, ast.Call) else s.exc.id
        self.fail("rt::Exc::new(rt::Kind::%s, %s)" % (name, rust_str(s.exc.args[0].value)))
        return True

    def assign(self, target, value):
        """Store a `V` expression in a target."""
        if isinstance(target, ast.Name):
            s = self.scope
            if s and target.id in s.locals:
                if target.id in s.alias:
                    return
                self.put(("v_%s.set(%s);" if target.id in s.cells else "v_%s = %s;") % (target.id, value))
                self.assigned.add(target.id)
            else:
                self.put("rt::gset(%s, %s);" % (self.slot(self.m, target.id), value))
        elif isinstance(target, (ast.Tuple, ast.List)):
            n = self.label()
            self.put("let w%d = %s;" % (n, value))
            self.unpack(target, "w%d" % n, n)
            for i, t in enumerate(target.elts):
                self.assign(t.value if isinstance(t, ast.Starred) else t, "u%d[%d].clone()" % (n, i))
        elif isinstance(target, ast.Subscript):
            n = self.label()
            self.put("let w%d = %s;" % (n, value))
            if isinstance(target.value, ast.Call) and isinstance(target.value.func, ast.Name) and target.value.func.id == "globals":
                self.put(self.tri("rt::set_global(ID, %s, w%d)" % (self.ref(self.subscript(target)), n)) + ";")
            elif isinstance(target.slice, ast.Slice):
                lo, hi = [self.ref(x) if x else "&V::None" for x in (target.slice.lower, target.slice.upper)]
                self.put(self.tri("rt::set_slice(%s, %s, %s, &w%d)" % (self.ref(target.value), lo, hi, n)) + ";")
            else:
                self.put(self.tri("rt::set_index(%s, %s, w%d)" % (self.ref(target.value), self.ref(self.subscript(target)), n)) + ";")
        elif isinstance(target, ast.Attribute):
            base = self.static(target.value)
            if base and base[0] == "lib":
                return  # `re._MAXCACHE`: the port keeps every pattern it compiles
            n = self.label()
            self.put("let w%d = %s;" % (n, value))
            self.put(self.tri("rt::setattr(%s, %s, w%d)" % (self.ref(target.value), rust_str(target.attr), n)) + ";")
        else:
            raise Unsupported("target " + type(target).__name__)

    def s_Assign(self, s):
        first = s.targets[0]
        if self.scope is None and isinstance(first, ast.Name) and (self.m.name, first.id) in DROPPED:
            return
        if isinstance(first, ast.Attribute):
            base = self.static(first.value)
            if base and base[0] == "lib":
                return
        if len(s.targets) == 1:
            if isinstance(first, (ast.Tuple, ast.List)) and isinstance(s.value, ast.Tuple) \
                    and len(first.elts) == len(s.value.elts) \
                    and not any(isinstance(x, ast.Starred) for x in first.elts + s.value.elts):
                n = self.label()
                for i, v in enumerate(s.value.elts):
                    self.put("let p%d_%d = %s;" % (n, i, self.own(v)))
                for i, t in enumerate(first.elts):
                    self.assign(t, "p%d_%d" % (n, i))
                return
            self.assign(first, self.own(s.value))
            return
        n = self.label()
        self.put("let q%d = %s;" % (n, self.own(s.value)))
        for t in s.targets:
            self.assign(t, "q%d.clone()" % n)

    def s_AugAssign(self, s):
        n = self.label()
        op = INPLACE.get(type(s.op))
        t = s.target
        load = ast.copy_location(type(t)(**{f: getattr(t, f) for f in t._fields if f != "ctx"}, ctx=ast.Load()), t)
        if op and isinstance(t, ast.Name) and self.find(t.id)[0] == "local" and t.id in self.assigned:
            self.put("let z%d = %s;" % (n, self.own(s.value)))
            self.put(self.tri("rt::%s(&mut v_%s, &z%d)" % (op, t.id, n)) + ";")
            return
        self.put("let mut y%d = %s;" % (n, self.own(load)))
        self.put("let z%d = %s;" % (n, self.own(s.value)))
        if op:
            self.put(self.tri("rt::%s(&mut y%d, &z%d)" % (op, n, n)) + ";")
        else:
            self.put("y%d = %s;" % (n, self.tri("rt::%s(&y%d, &z%d)" % (BIN[type(s.op)], n, n))))
        self.assign(t, "y%d" % n)

    def s_Delete(self, s):
        for t in s.targets:
            if isinstance(t, ast.Name):
                self.assign(t, "V::Undef")
                self.assigned.discard(t.id)
            elif isinstance(t.slice, ast.Slice):
                lo, hi = [self.ref(x) if x else "&V::None" for x in (t.slice.lower, t.slice.upper)]
                self.put(self.tri("rt::set_slice(%s, %s, %s, &V::tuple(vec![]))" % (self.ref(t.value), lo, hi)) + ";")
            else:
                self.put(self.tri("rt::del_index(%s, %s)" % (self.ref(t.value), self.ref(self.subscript(t)))) + ";")

    def branch(self, body, before):
        """Write one arm; the names bound at its end, or None when the end is never reached."""
        self.assigned = set(before)
        self.depth += 1
        ended = self.block(body)
        self.depth -= 1
        return None if ended else self.assigned

    def merge(self, *arms):
        """Go on with the names every arm that finishes has bound. True when none does."""
        live = [a for a in arms if a is not None]
        if not live:
            return True
        self.assigned = set.intersection(*live)
        return False

    def s_If(self, s):
        if self.scope is None and isinstance(s.test, ast.Compare) and isinstance(s.test.left, ast.Name) \
                and s.test.left.id == "__name__":
            return False
        before = self.assigned
        self.put("if %s {" % self.test(s.test))
        yes = self.branch(s.body, before)
        no = before
        if s.orelse:
            self.put("} else {")
            no = self.branch(s.orelse, before)
        self.put("}")
        return self.merge(yes, no)

    def looped(self, s, head, bind=None):
        n = self.label()
        before = set(self.assigned)
        if s.orelse:
            self.put("let mut else%d = true;" % n)
        self.put(head % n)
        self.loops.append((n, bool(s.orelse)))
        saved, self.once = self.once, False
        self.depth += 1
        if bind:
            bind()
        self.block(s.body)
        self.depth -= 1
        self.once = saved
        self.loops.pop()
        self.put("}")
        self.assigned = before
        if s.orelse:
            self.put("if else%d {" % n)
            self.branch(s.orelse, before)
            self.put("}")
            self.assigned = before
        return False

    def s_For(self, s):
        n = self.label()
        source = self.iterate(s.iter)
        return self.looped(s, "'l%d: for x" + "%d in " % n + source.replace("%", "%%") + " {",
                           lambda: self.assign(s.target, "x%d" % n))

    def s_While(self, s):
        def test():
            if not (isinstance(s.test, ast.Constant) and s.test.value):
                self.put("if !%s { break 'l%d; }" % (self.test(s.test), self.loops[-1][0]))
        self.looped(s, "'l%d: loop {", test)
        return isinstance(s.test, ast.Constant) and bool(s.test.value) and not any(
            isinstance(x, ast.Break) for x in ast.walk(s))

    def s_Break(self, s):
        n, has_else = self.loops[-1]
        if has_else:
            self.put("else%d = false;" % n)
        self.put("break 'l%d;" % n)
        return True

    def s_Continue(self, s):
        self.put("continue 'l%d;" % self.loops[-1][0])
        return True

    def s_Try(self, s):
        if s.finalbody:
            return self.finally_(s)
        n = self.label()
        before = set(self.assigned)
        self.put("let r%d: Result<(), rt::Exc> = 't%d: {" % (n, n))
        saved, self.attempt = self.attempt, n
        saved_fin = self.fin
        done = self.branch(s.body, before)
        self.attempt = saved
        self.put("    Ok(())")
        self.put("};")
        if s.orelse:
            self.put("if r%d.is_ok() {" % n)
            done = self.branch(s.orelse, done or before) if done is not None else None
            self.put("}")
        self.fin = saved_fin
        self.put("if let Err(e%d) = r%d {" % (n, n))
        arms = [done]
        self.depth += 1
        caught_all = False
        for i, h in enumerate(s.handlers):
            kinds = self.kinds(h.type)
            if "Exception" in kinds:
                caught_all = True
                self.put("{")
            else:
                self.put("if e%d.is(&[%s]) {" % (n, ", ".join("rt::Kind::" + k for k in kinds)))
            if h.name:
                self.assign(ast.Name(id=h.name, ctx=ast.Store()), "V::from(e%d.to_string())" % n)
            arms.append(self.branch(h.body, before))
            self.put("}" + ("" if caught_all else " else"))
            if caught_all:
                break
        if not caught_all:
            self.put("{")
            self.fail("e%d" % n)
            self.put("}")
        self.depth -= 1
        self.put("}")
        done = self.merge(*arms)
        if done:
            self.put("unreachable!();")
        return done

    def kinds(self, t):
        if t is None:
            return ["Exception"]
        out = []
        for x in t.elts if isinstance(t, ast.Tuple) else [t]:
            ref = self.static(x)
            if ref == ("lib", "re.error"):
                out.append("ReError")
            elif isinstance(x, ast.Name) and x.id in KINDS:
                out.append(x.id)
            else:
                raise Unsupported("except " + ast.dump(x))
        return out

    def finally_(self, s):
        n = self.label()
        before = set(self.assigned)
        self.put("let f%d: Result<Option<V>, rt::Exc> = 't%d: {" % (n, n))
        saved = self.attempt, self.fin
        self.attempt = self.fin = n
        body = [ast.copy_location(ast.Try(body=s.body, handlers=s.handlers, orelse=s.orelse, finalbody=[]), s)] if s.handlers else s.body
        done = self.branch(body, before)
        self.attempt, self.fin = saved
        self.put("    Ok(None)")
        self.put("};")
        self.assigned = set(before)
        self.block(s.finalbody)
        self.put("match f%d {" % n)
        self.put("Ok(None) => {}")
        self.put("Ok(Some(v)) => {")
        self.ret("v")
        self.put("}")
        self.put("Err(e) => {")
        self.fail("e")
        self.put("}")
        self.put("}")
        if done is None:
            self.put("unreachable!();")
            return True
        self.assigned = done
        return False

    def s_FunctionDef(self, s):
        if self.scope is None:
            value = "rt::def(&SIG_%s, %s, %s)" % (s.rust_name, self.defaults(s), "self::" + s.rust_name)
        else:
            value = self.closure(s, s.name)
        for d in reversed(s.decorator_list):
            if isinstance(d, ast.Call) and self.static(d.func) == ("lib", "functools.lru_cache"):
                value = "rt::cached(%s)" % value
            else:
                value = self.tri("rt::call(%s, &[%s], &[])" % (self.ref(d), value))
        self.assign(ast.Name(id=s.name, ctx=ast.Store()), value)

    def s_ClassDef(self, s):
        self.assign(ast.Name(id=s.name, ctx=ast.Store()), "V::Class(&CLASS_%s)" % s.name)

    def s_Import(self, s):
        for a in s.names:
            if a.name in modules:
                self.put("let _ = %s;" % self.tri("rt::import(%s::ID)" % modules[a.name].rust))
            elif a.name not in LIBS:
                raise Unsupported("import " + a.name)

    def s_ImportFrom(self, s):
        source = self.import_source(s)
        if source in LIBS or source == "__future__":
            return
        home = modules[source]
        for a in s.names:
            name = a.asname or a.name
            if (global_ref(home, a.name) or ("",))[0] == "lib":
                continue
            value = self.tri("rt::import_from(%s::ID, %s)" % (home.rust, rust_str(a.name)))
            if self.scope and name in self.scope.alias:
                self.put("let _ = %s;" % value)
                self.assigned.add(name)
            else:
                self.assign(ast.Name(id=name, ctx=ast.Store()), value)

    # --- the module

    def module(self):
        m = self.m
        for n in m.tree.body:
            for d in ast.walk(n) if not isinstance(n, (ast.FunctionDef, ast.ClassDef)) else [n]:
                if isinstance(d, ast.FunctionDef):
                    self.top_function(d)
            if isinstance(n, ast.ClassDef):
                self.top_class(n)
        functions, self.lines = self.lines, []
        parts, size = [], 0
        self.once = True

        def close():
            nonlocal size
            if self.lines:
                parts.append(self.lines)
            self.lines, size = [], 0
        self.depth = 1
        for n in m.tree.body:
            cost = sum(1 for x in ast.walk(n)) if not isinstance(n, (ast.FunctionDef, ast.ClassDef)) else 5
            if size and size + cost > 1500:
                close()
            self.block([n])
            size += cost
        close()
        out = ["//! Generated from `%s` by tools/py2rs.py." % os.path.relpath(m.live.__file__ if m.live else m.name, ROOT)]
        doc = ast.get_docstring(m.tree)
        if doc:
            out.append("//!")
            out += [("//! " + line).rstrip() for line in doc.split("\n")]
        out += ["", "use pyrt::rt::{self, B, R, V};", ""]
        if m.package:
            out += ["pub mod %s;" % ident(x.parts[-1]) for x in map(modules.get, order)
                    if x.name != m.name and x.name.rsplit(".", 1)[0] == m.name]
            out.append("")
        out += ["pub const ID: u16 = %d;" % m.id, "const K: u32 = @K@;", "",
                "/// Where this module keeps its names.", "pub mod n {"]
        out += ["    pub const G_%s: u32 = %d;" % (n, i) for n, i in m.slots.items()]
        out += ["}", ""]
        out += functions
        for i, part in enumerate(parts):
            out += ["", "fn init_%d() -> R<()> {" % i] + part + ["    Ok(())", "}"]
        out += ["", "/// The module's top level.", "pub fn init() -> R<()> {"]
        out += ["    init_%d()?;" % i for i in range(len(parts))] + ["    Ok(())", "}", ""]
        return "\n".join(out)


def main():
    src, data = os.path.join(OUT, "src"), os.path.join(OUT, "data")
    for part in sorted({m.parts[0] for m in modules.values() if m.parts}):
        shutil.rmtree(os.path.join(src, part), ignore_errors=True)
    shutil.rmtree(data, ignore_errors=True)
    texts = {}
    for name in order:
        m = modules[name]
        if not m.parts:
            continue
        g = Gen(m)
        try:
            texts[name] = g.module()
        except Unsupported as e:
            sys.exit("%s: %s" % (name, e))
    first = 0
    table = []
    for name in order:
        m = modules[name]
        m.first_const = first
        first += len(m.consts)
        parent = modules[name.rsplit(".", 1)[0]] if "." in name else m
        if not m.parts:
            table.append('    M { name: "bot", parent: %d, package: true, names: &[], first_const: 0, consts: "", init: || Ok(()) },' % m.id)
            continue
        rel = os.path.join(*m.parts)
        path = os.path.join(src, rel, "mod.rs") if m.package else os.path.join(src, rel + ".rs")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            f.write(texts[name].replace("@K@", str(m.first_const)))
        stem = os.path.join(rel, "mod") if m.package else rel
        os.makedirs(os.path.dirname(os.path.join(data, stem)), exist_ok=True)
        with open(os.path.join(data, stem + ".txt"), "w", encoding="utf-8", newline="\n") as f:
            f.write("".join(line + "\n" for line in m.consts))
        names = ", ".join("(%s, %d)" % (rust_str(n), i) for n, i in m.slots.items())
        table.append('    M { name: "%s", parent: %d, package: %s, names: &[%s], first_const: %d, consts: include_str!("../data/%s.txt"), init: %s::init },'
                     % (name, parent.id, str(m.package).lower(), names, m.first_const, stem, m.rust))
    with open(os.path.join(src, "table.rs"), "w", encoding="utf-8") as f:
        f.write("//! Generated by tools/py2rs.py: every module, in the order of its id.\n\nuse pyrt::call::Module as M;\n\n"
                "pub const GLOBALS: usize = %d;\npub const CONSTS: usize = %d;\n\npub static MODULES: &[M] = &[\n%s\n];\n"
                % (slot_count, first, "\n".join(table)))
    print("%d modules, %d names, %d constants" % (len(order), slot_count, first))


main()
