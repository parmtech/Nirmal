#!/usr/bin/env python3
"""C06 differential check: stage0 (Rust) vs selfhost IR emitter.

Har fixture dono raahan naal build karke exit code + stdout
compare karda hai. E92 ton emitter --entry NAME support
karda hai, is layi manifest diyaan saariyaan rows (exit,
signal, error) + benchmarks chalday ne; koi row skip nahi.
E93 ton manifest ton bahar de saare .nirmal vi chalday ne
(fixtures bache, kernel/, selfhost/, compiler/selfhost/);
ohna layi dono-reject mismatch nahi (library/module/opt-in
files), par ikko raah build kare taan mismatch hai. Emitter
IR host_io.c naal link hunda hai (bootstrap.sh barabar),
nahi taan runtime wale program nakli stage0-only lagde ne.
Stdin ik line ditti jandi hai (ਪੜ੍ਹੋ wale program, greet).
E94: synthetic argv/stdin case vi — ਦਲੀਲਗਿਣਤੀ/ਦਲੀਲ (0/1/kai/
khaali/Punjabi/wadda arg) ate ਪੜ੍ਹੋ (ik line/khaali/bina
newline/waddi line/Punjabi/do line) dono raah exit+stdout
compare. ਦਲੀਲ(0) compare nahi hunda, binary path alag hai.
E95: synthetic error case vi — galat program dono raah
reject exit code compare (message C15 da hai, compare
nahi). Emitter immutable assign (ਰੱਖ/param/field) hun
reject karda hai, immutable known-gap khatam.
E96: synthetic runtime trap case vi — div/mod zero,
INT_MIN/-1, negate, overflow add/sub/mul, OOB read/write/
negative, shift wide/negative, stdout-before-trap; runtime
value ਦਲੀਲਗਿਣਤੀ() ton, exit/signal+stdout compare,
timeout 10s. Null/raw pointer nahi (ਅਸੁਰੱਖਿਅਤ crash
signal platform-nirbhar, safe test nahi).
E97: synthetic float edge case vi — NaN, +/-inf, -0.0,
subnormal f32/f64, f32 narrowing/f64 widening, rounding,
checked conversion trunc/overflow, ਫਮਾ exact, min/max
NaN, literal parse; exit+stdout exact compare. Float
print builtin hai hi nahi (ਲਿਖੋ sirf text), oh case
dono-reject hai, host runtime da known karan hai.
E98: synthetic string/unicode edge case vi — khaali,
combining/nukta, emoji, escape, slice mid-codepoint,
find overlap, starts/ends, text comparison saare op,
5000-char lambi; invalid escape (u/0/q/x wale),
control/NUL literal, concat dono-reject (stage0 lexer
sirf backslash, quote, n, r, t escape dinda hai). Char literal
known-gap hai (E64 other worker).
E99: synthetic integer width edge case vi — min/max
literal har width, hex/binary (invalid/empty/upper
prefix dono-reject), shift boundary, division sign,
signed/unsigned compare, checked conversion widen/
narrow trap, runtime overflow trap har width, literal
out-of-range ate mixed-width add dono-reject.
E100: synthetic struct/enum/match edge case vi — field
order, copy/mutation, param/return, generic struct/enum,
field/payload scalar type, nested match; nested/empty
struct, mixed/struct payload, enum-in-struct, wildcard/
guard, struct/enum compare, missing/unknown/dup field,
nonexhaustive/dup arm, unknown variant, payload type/
arity, immutable field, text/ptr field, recursive
struct, nested same-var binding dono-reject.
E101: synthetic array/storage edge case vi — storage
basic/zero-init/wadda, OOB const/negative trap, index
side-effect order, loop sum, length text; nested/empty/
init storage, local array, length storage, array param,
bina-ਅਸੁਰੱਖਿਅਤ, immutable storage, index float/text/
bool/i64, whole assign/compare, dup storage, local/
param/binding storage shadow (E107), compound assign
dono-reject; non-i32 element known-gap (typed storage
emitter agge E57, stage0 sirf ਪੂਰਨ੩੨).

E102: synthetic control-flow edge case vi — nested
break/continue, return loop vicho, else-if chain,
short-circuit side-effect order, !/&&/|| precedence,
recursion deep/mutual, musttail, loop mutation,
condition call; break/continue bahar, compare chain,
missing return, unreachable, do-while/for, loop
shadow dono-reject (shadow allowed hi nahi).
E103: synthetic generics edge case vi — generic function
har type (i32/i64/float/bool/text), do type param,
nested call, generic recursion, multi-instantiation,
generic struct/enum do param samet, generic fn struct
arg, match+struct; inference (fn/struct/enum), nested
generic struct, galat type-arg arity, type mismatch,
unknown type, dup type param, bound syntax dono-reject.
Generic nested return call pehlan stage0 musttail
bug si (C07), main vich fix ho chuka hai, hun match hai.
E104: synthetic modules edge case vi (multi-file,
temp dir) — import/qualified call, private/public
visibility, cross-module generic fn/struct/enum,
circular/self/dup import, duplicate naam alag
module, module storage/struct/enum, missing
module/function, alias ਇਕਾਈ/ਲਿਆਓ/ਸਾਂਝਾ, reversed
file order, transitive bina-import dono-reject.
ਸਾਂਝਾ public alias ate duplicate ਵਰਤ reject emitter
vich fix kite (stage0 barabar).
E105: synthetic borrow/ownership edge vi — &T/&ਬਦਲ T
param/do-shared/mut-move/loop/param-ref-return match;
use-after-move/conflict/dangling-return/immutable-mut/
text-struct-enum-inner dono-reject; reborrow known-gap
C05. Dangling return, ਰੱਖ/param te &ਬਦਲ, ate non-scalar
inner emitter accept karda si, hun reject stage0 barabar.

E106: synthetic dialect alias edge vi — har emitter-
relevant alias (type digit, ਢਾਂਚਾ/ਚੁਣਾਅ/ਚੁਣੋ/ਸੀਢਾਂਚਾ,
ਪਰਖਬਦਲੀ, ਗੁਣਾਜੋੜ, ਛੋਟਾ/ਵੱਡਾ, ਦਲੀਲਾਂਗਿਣਤੀ, ਫਾਈਲਪੜ੍ਹ,
string alias, atomic/order/fence alias, ਕਾਰਜਪਤਾ,
ਬਾਹਰਲਾ, ਛੱਡੋ, ਵਿਘਨ, thread alias, nukta variant) match;
Roman/Devanagari keyword dono-reject (formal Gurmukhi);
alloc/quota/volatile/register/DMA/partition/prefetch
alias known-gap (canonical vi emitter vich nahi).
ਦਲੀਲਾਂਗਿਣਤੀ/ਫਾਈਲਪੜ੍ਹ/ਕਾਰਜਪਤਾ alias fix kite.

E107: synthetic file IO edge vi (temp dir, dono raah
alag dir ikko setup, exit+stdout+file content/mode/
symlink snapshot compare) — roundtrip, missing/empty
read, empty-write overwrite, 100KB, Punjabi, overwrite
shorter, bad-dir/dir write -1, dir read empty, invalid
UTF-8 read empty, NUL roundtrip, symlink write -1/read,
mode preserve/new 0644, relative path, empty/long path,
CRLF/no-trailing-newline; append builtin hai hi nahi
(ਫਾਈਲਜੋੜੋ unknown, C14 gap) ate arity/type galat
dono-reject. Binary data: text sirf valid UTF-8 hai,
invalid-UTF-8 file read empty dinda hai (host runtime).

E108: synthetic threads/atomics edge vi — atomic
load/store/add har order (ਢਿੱਲਾ/ਗ੍ਰਹਿਣ/ਰਿਹਾਈ/ਗ੍ਰਹਿਣਛੱਡ/
ਕ੍ਰਮਬੱਧ), negative add, i64/u8 width, fence, volatile
sequence, storage cell, thread spawn/join counter (1/2/8
thread, join baad final value deterministic), i32-return
worker (join 0 dinda hai, worker value nahi), plain
storage bina spawn match; galat order (load release/
acq_rel, store acquire/acq_rel, unknown, number), arity,
fence/atomic bina ਅਸੁਰੱਖਿਅਤ, spawn unknown/arg/param-fn/
bool-text return, join arity, spawn non-fn, atomic float,
mutex builtin (hai hi nahi, design gap), threaded module
vich plain storage read/write (unsafe vich vi) dono-reject.
Bug fix: param wala ja bool/text-return function spawn
emitter accept karda si, ate threaded plain storage
access vi; hun reject stage0 E117 barabar. Join non-handle
(ਧਾਗਾਉਡੀਕੋ(1)) dono raah segfault karde ne — checker gap
dono taraf, case nahi paya.

E109: known-gap 3 band — alloc/quota/DMA canonical
emitter vich pehlan si, sirf alias ghat san: ਥਾਂਛੱਡੋ,
ਕੋਟਾਵੰਡ, ਯੰਤਰਸੌਂਪੋ/ਯੰਤਰਮੁਕੰਮਲ + type ਯੰਤਰਬਫਰ hun
stage0 barabar. Volatile/register/partition/prefetch
alias pehlan hi match san, stale KNOWN_GAPS saaf kite.

E112: synthetic section (E94-E108) vi worker pool vich —
har case apna subdir (src/bin/file-dir alag, path takraav
nahi), tally lock naal, mismatch order sort karke
deterministic. Ginati te result serial barabar.

E113/E114: opt section — sync + representative program
stage0 -O0/-O2 ate emitter IR clang -O0/-O2 chaaron
raah ikko exit/stdout, trap signal vi barabar.
E115: sanitizer section — ohi representative program
emitter IR clang -O1 -fsanitize=address,undefined naal,
stage0 barabar exit/stdout ate stderr khaali (koi
sanitizer report nahi); clang runtime na mile taan
gcc link fallback, dono fail hon taan mismatch.
E116: cross-target section — ohi representative program
emitter IR clang --target=aarch64-linux-gnu ate
riscv64-linux-gnu -O2 -c compile-only, ELF e_machine
verify (183/243). x86-specific register rsp/rbp ate
x86_intrcc interrupt program cross case vicho bahar ne,
explicit retarget guard rejects them; raw clang acceptance
is not an architecture support claim. host_io.c cross compile nahi hunda
(sysroot headers missing), eh sirf IR verify hai.
E117: IR verifier + opt pipeline section — opt tool
nahi, clang equivalent: representative 17 program +
self-emit IR clang -x ir parse-verify ate clang -O2
-S -emit-llvm pipeline, IR bytes pehlan/baad kul
ginati print. Chhota program -O2 header karke wadda
ho sakda hai, per-case chhota hona shart nahi.
E118: compile-time benchmark section — representative
17 program + self-source te stage0 emit-ir vs emitter,
30-run interleaved median/p25/min (ms) ate IR bytes
dono raah print. Speed te koi assert nahi (machine
load badalda hai), sirf dono safal + IR khaali na hove.
E119: generated-code runtime benchmark section —
benchmarks/src 6 program (array/branch/call/divmod/
float/workload-recursion) + string + struct synthetic,
stage0 IR ate emitter IR dono clang -O2, exit/stdout
barabar pehlan verify, phir 30-run interleaved run
time median/p25/min (ms) ate binary bytes dono raah
print. Speed te assert nahi, sirf report; exit/stdout
farq mismatch hai.
E131: load pattern analysis — self-emit load 9208
(18.9% IR), 7670 local alloca, stage0 vi 9209;
same-block redundant sirf 90. Emitter value cache
risky ate fayda chhota (0.8%), is layi nahi paya;
clang mem2reg -O2 load 9208 -> 3041 (-67%) ate
alloca 1546 -> 31 proof section har vaar verify
karda hai (representative 17 + self-emit).
E132: icmp pattern analysis — self-emit icmp 5751
(165402 B); bool literal constant icmp def 797
(1,1: 186, 0,1: 611) ate icmp eq i1 x,0 293 waste
si. Bool literal known-constant temp + bool eq/ne
constant fold (identity/xor) naal ikko-input IR
1208254 -> 1186424 B (-1.81%); section representative
17 + self-emit te const-bool icmp 0 verify karda hai.
E134: call pattern analysis — self-emit call 4016
(152062 B, 13.0%); top nirmal_write 904, f40 401,
f13 304. Private @fN define external san; hun
internal linkage (public/entry/interrupt/drop
external barkarar), binary -2.4% runtime -2.5%
hand-measure. Section external @fN 0 verify karda.
E141: loop metadata/vectorize — stage0/emitter
dono !llvm.loop 0; array bench clang -O2 te bina
metadata vectorize hunda hai (emitter 2 loop,
stage0 1, width 4). !llvm.loop transform self-emit
IR +0.30% (250 backedge), vectorized ginati ohi,
clang warning, runtime noise — reject. Section
representative 17 + self-emit !llvm.loop 0 ate
array vectorized >= 1 verify karda hai.
E142: restrict/noalias &ਬਦਲ param — guarantee saaf
nahi (emitter conflicting borrowed arguments accept
karda si stage0 E111 de khilaf, hun fix; stage0 raw
pointer alias f(&ਬਦਲ x, p) accept karda hai) ate
noalias transform bench fayda nahi (median 620.49 ->
622.05 / 598.23 -> 607.31 ms, binary barabar) —
reject. Section representative 17 + self-emit te
noalias/restrict 0 verify karda hai.
E143: borrow differential gehara — struct/enum/
storage literal borrow, match arm, assignment,
return, nested expression context probe (84 case).
Emitter accept karda si jithe stage0 reject:
held borrow wale local te sidha assign, held
reborrow (parent use/sibling/parent assign),
dangling reborrow/copy return — hun parent-chain
owner tracking naal dono-reject. Stage0 accept
karda si jithe emitter reject: *(expr) temporary
deref, returned-borrow owner (stage0 checker
returned borrow track nahi karda, known-gap sach
— emitter hun stage0 barabar accept karda hai).
E145: ownership/move differential gehara — copy
type use-after-bind/call match; move-only
(&mut/DMA/droppable) branch/match-arm/self-assign
use dono-reject. Fix: moved holder owner nu nahi
rokda (call-arg move baad owner usable v0.5-06,
emitter pehlan reject karda si), self-assign
move-only baad binding moved (emitter pehlan use
accept karda si), bare naam eval move nahi karda.
Loop vich move dobara iteration linear checker
dono accept karde ne, known-gap sach.
E146: drop/cleanup differential gehara — scope
reverse/early-return/break/overwrite/param/return-
owner/match-arm/two-type/alias cleanup log order
match; loop-body owner, bare droppable temp/call
statement, droppable storage element, ਸਫਾਈ galat
signature (0/2 param, return type), droppable
struct-field/enum-payload dono-reject. Fix: bare
droppable temp statement + droppable storage +
ਸਫਾਈ signature emitter accept karda si (drop leak),
hun reject stage0 barabar; temporary struct field
access (literal/call/paren .field) emitter reject
karda si, hun match. Trap raah cleanup dono nahi
chalande (signal+stdout barabar), temp owner field
access te dono drop leak karde ne — known-gap sach,
guarantee da daava nahi.
E148: bare expression statement — literal (int/text/
bool/float/char/hex), binary/compare/paren, field,
storage index, deref, borrow statement stage0 accept
karda si, emitter sirf naam-naal shuru hon wale
accept karda si. Hun ikko ਪ੍ਰਗਟਾਵਾਬਿਆਨ raah: eval +
discard, side-effect/trap barkarar, pure literal
known-constant (def emit nahi, zero extra IR), text
literal +114B emitter (stage0 +300B). Assign branch
(field/storage/deref) pre-scan naal sirf = wale te
chalday ne. Bare droppable/empty/unknown dono-reject.
E149: assignment target differential — field chain/
generic, storage index expr/order, deref, paren,
compound (+=), chained, tuple, assign-as-expr probe
(81 case). Ikko diff: (p.x) = ... paren field assign
stage0 accept, emitter reject karda si; hun pre-scan
naal aam field-assign raah (nested paren/spaces/
generic/loop match, immut/type/unknown dono-reject).
Compound/chained/tuple/paren-var/paren-storage/
paren-deref/field-chain dono-reject barkarar.
E151: declaration differential — shadow same/nested/
param, type annotation mismatch/width, inferred,
multiple comma, bina initializer, const expr,
generic decl probe (146 case). Do diff: (1) stage0
reserved shabad (110) identifier nahi ban sakde,
emitter decl/param/fn/struct/enum/field/variant/
binding/module/generic naam accept karda si; hun
ਰਾਖਵਾਂਸ਼ਬਦਹੈ har registration site te reject karda
hai. (2) &ਬਦਲ annotation & init (mutability
upgrade) emitter accept karda si; hun dono-reject,
raw ptr coercion barkarar. Shadow/no-init/comma
dono-reject barkarar sach.
E152: function signature differential — duplicate
param, return mismatch har raah (branch/loop/match),
void return value, param type unknown, generic
bound/dup-tparam, extern signature, entry signature
probe (76 case). Do diff: (1) default ਮੁੱਖ entry
signature emitter check nahi karda si — param/void/
bool/i64/u32/i8 return/interrupt ਮੁੱਖ accept hunda
si (exit garbage/segfault), stage0 reject; hun
--entry wala pakka check default ਮੁੱਖ te vi hai
(param 0, return ਪੂਰਨ੩੨). (2) ਬਾਹਰੀ decl duplicate
param naam stage0 accept (naam ignore), emitter
reject karda si; hun match. Baaki saare dono-reject
ja match pehlan hi san.
E153: call site differential — arg count/type har
position, width literal, generic targ inference,
fn-pointer call, method-style, recursion, arg eval
order probe (162 case). Tin diff: (1) fnptr
signature non-scalar param/result (ਲਿਖਤ/ਬਣਤਰ/ਚੋਣ/
&T) ate 7 param emitter accept karda si, stage0
v0.5-16 scalar <=6 reject; hun reject. (2) fnptr
call literal arg param width naal coerce nahi
hunda si (i64/i8/f32 literal reject, sidha call
theek); hun ਉਮੀਦਕਿਸਮ signature ton. (3) storage
element ਬਣਤਰ/&T/ਕੰਮਪਤਾ decl-only emitter accept
karda si; hun scalar-only stage0 barabar.
E156: operator precedence/associativity
differential — har operator jodi, unary chain,
comparison chain, shift/add, and/or mix probe
(195 case). Diff fix: (1) ==/!= rel ton hethaan
hai (a<b==ਸੱਚ, a==b==ਸੱਚ, text lt-eq pehlan
reject san; chained rel dono-reject barkarar).
(2) ! unary hai, poori comparison nahi khanda
(!a<b emitter accept karda si, hun dono-reject;
!(a<b) ate (a<b)==ਸੱਚ match). (3) - -a/-~a/-*r
ate - 42/- /*x*/ 42 pehlan reject san; negative
literal sirf digit agge. (4) block comment
/* */ ਖਾਲੀਥਾਂ vich stage0 lexer barabar.
(5) generic fn naam shadow local < comparison
hai, generic call nahi (angle baad '(' lazmi).
E157: lexer differential — comment har thaan,
whitespace tab/CR/CRLF/formfeed/BOM, semicolon,
identifier unicode, underscore number probe
(112 case). Diff fix: (1) comment blank-out
preprocess — block comment har scan vich (ਕੰਮ/*c*/
ਮੁੱਖ, block andar }/quote, generic call), file
akheer unterminated block dono-reject. (2) formfeed
whitespace, line comment CR te band. (3) underscore
number 4_2/0x2_a/42.5_5 stage0 barabar, double/
trailing/0x_ dono-reject. (4) identifier charset
stage0 barabar (Devanagari/emoji/ZWJ/combining-start/
mixed-script dono-reject; ੲ/ੳ/ੴ naam match, digit
check teeja byte). (5) raw ptr deref sirf
ਅਸੁਰੱਖਿਅਤ andar stage0 E112 barabar.
E159: numeric literal differential gehara — float
exponent/hex-float, suffix, leading zero, underscore
har thaan, Gurmukhi digit, char escape probe
(240 case). Diff fix: (1) f32 literal overflow
(3.4028235e38) emitter accept karda si (clang round
kar dinda si), hun f64-midpoint digit compare reject
stage0 barabar. (2) int/hex literal float wal u64
max ton vadda emitter accept karda si, hun reject.
(3) leading-zero int (000...42, 000127 i8) emitter
reject karda si, hun accept. (4) char '"' ikalla
tin scan vich string shuru ban ke reject hunda si,
hun char skip hai. Exponent bina dot (1e2), .5, 5.,
suffix, hex-float dono-reject barkarar.
E160: string literal differential gehara — escape har
kisam, unicode escape, raw string, multiline,
interpolation, invalid UTF-8 probe (76 case). Raw/
interpolation hai hi nahi (interpolation akhar literal
match, raw dono-reject); invalid UTF-8 (overlong/
surrogate/truncated/lone) dono-reject pehlan hi.
Diff fix: (1) C1 control U+0080..U+009F string andar
emitter accept karda si, stage0 is_control reject;
hun C2 80..9F byte jodi reject, NBSP match barkarar.
(2) char literal DEL/C1 emitter accept karda si, hun
reject; escape u{7f}/u{85} dono accept barkarar.
(3) string table cap 4096 si (5000 statement string
stage0 accept, emitter reject); hun 16384. 16384 ton
zyada string cap barkarar hai.
E161: expression height/nesting + block nesting
limit stage0 E115 barabar (height > 256 ja nesting
> 256 reject). Pehlan emitter 300-term chain, 300
paren, 300 if-block saare accept karda si. Hun
ਫੈਕਟਰ wrapper frame-stack height ginanda hai
(call/struct/variant/index/unary vad+1, paren andar
wali, field +1), precedence loop height check
karda hai, nesting ਫੈਕਟਰ recursion + binary rhs
ginanda hai, block depth else-if recursion samet.
Boundary saare stage0 barabar: chain 257 ok/258
reject, paren/unary/call 256/257, right-nest
128/129, && 257/258, if-block 256/257, else-if
255/256, unsafe 256/257.
E162: resource cap differential — stage0 function/
local/param/field/storage te koi artificial cap nahi
(struct/enum 256 representation, variant 256 i8 tag),
emitter cap ghatt san: field/variant 32, param 64,
function/storage 1024, local 4096. Hun field/variant
256, param 256, function/storage 2048, local 8192.
E164: generic instantiation cap/recursion — emitter
template cap 64, type-param cap 8, instantiation cap
256 san, stage0 accept karda si (200 generic fn,
64 type param, 600 instantiation). Hun template 512,
type-param 64 (stride 8->64), instantiation 1024.
Depth chain 63 ok/64 dono-reject stage0 barabar,
recursive generic grow dono-reject, nested generic
struct field scalar-only dono-reject. Known-gap sach:
stage0 17+ generic struct instantiation te PANIC
karda hai (llvm.rs index 16), emitter sahi accept
karda hai — case 16 te rakheya, panic chhupaya nahi.
Navi cap ton upar (template 513+, type-param 65+,
instantiation 1025+) stage0 accept, emitter reject.
E165: module/import cap — emitter module cap 256
(main + generic-scan registry), import asal cap 256
(generic-scan, main table 1024 si), host_io argv
arena 64KiB path copy karke ~784 file reject;
stage0 koi cap nahi. Hun module 2048, import 4096,
argv sidha view (immutable program-lifetime).
Boundary: module 2048 ok/2049 reject, chain 2048
ok, import 4000 ok/4100 reject; navi cap ton upar
stage0 accept, emitter reject barkarar sach.

E166: match cap/pattern — arm cap 256 dono (variant
representation), guard/or/wildcard/literal pattern
dono-reject; emitter nested match cap 32 si
(ਵੇਖੇਸਟੈਕ 8192/256), stage0 256; hun 65536.
Unit variant sidha scrutinee (ਮਿਲਾਨ ਚ::ਕ {) emitter
accept karda si, stage0 parse reject; hun pre-scan
reject, generic mangled __gN unit barkarar match.
E171: identifier length cap — stage0/emitter dono
te koi cap nahi; local/fn/param/struct/field/
enum/variant/binding/tparam/storage/module naam
4096B, local 512KiB, Punjabi 1024cp, same-prefix
collide (akheer farak) saare match exit 42 probe.
Emitter badlya nahi, proof case synthetic vich.
E172: error output differential — stage0 reject te
stderr 226-561B (file:line:col, code, caret, Punjabi
hint), emitter stderr 0B har case, stdout partial IR
0-237B, banda nu kujh pata nahi lagda si. Language
vich stderr builtin hai hi nahi; wrapper ਮੁੱਖ rc==1
te stdout akheer generic Punjabi error comment line
paunda hai. Position/wajah emitter kol nahi, stage0
check wal ishara sach, exact copy da daava nahi.
Usage: python3 compiler/selfhost/differential.py [--keep]
Exit 0 je koi mismatch nahi, 1 je mismatch mile.
"""
import concurrent.futures
import csv
import os
import pathlib
import re
import shutil
import subprocess
import sys
import threading
import tempfile
import time

from target_guard import UnsupportedRetarget, require_portable_ir

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "compiler/tests/fixtures"
BENCH = ROOT / "benchmarks/src"

# Known gaps dooje hisse/worker kol ne; eh mismatch nahi ginay
# janday, par har vaar print hunde ne taan lukay na rehan.
# v0.12-22 owned-capture spawn emitter parity landed
# (ਸੌਂਪਚਲਾਓ/ਮੁੱਲਚਲਾਓ in emitter.nirmal), v0.12-27
# two-capture pair spawn (ਸੌਂਪਚਲਾਓ੨/ਮੁੱਲਚਲਾਓ੨, packed
# pthread arg + @pairspawnN trampoline) vi, v0.12-32
# three/four-capture box spawn (ਸੌਂਪਚਲਾਓ੩/ਸੌਂਪਚਲਾਓ੪,
# malloc box + @boxspawnN trampoline, exactly-once free)
# vi, v0.12-46 five/six-capture box spawn
# (ਸੌਂਪਚਲਾਓ੫/ਸੌਂਪਚਲਾਓ੬, 20/24-byte malloc box,
# same @boxspawnN trampoline) vi; list khaali hai,
# known_gap=0 mismatch=0 hi CI gate hai.
KNOWN_GAPS = {}
# E110: CI vich pakka — clang env ton (NIRMAL_CLANG/CLANG),
# nahi taan "clang"; mismatch te exit 1, CI job fail.
CLANG = os.environ.get("NIRMAL_CLANG") or os.environ.get("CLANG") or "clang"
# E111: host_io.c har emitter case vich dobara compile hunda
# si (profile: clang+host_io.c 0.255 s/case, host_io.o naal
# 0.092 s). main() ik vaar precompile karke HOST_IO_O set
# karda hai; na mile taan purana .c raah.
HOST_IO_O = None
JOBS = max(1, int(os.environ.get("NIRMAL_DIFF_JOBS")
                  or min(8, os.cpu_count() or 1)))


def run(cmd, timeout=30, stdin=None, cwd=None):
    try:
        p = subprocess.run(cmd, capture_output=True, timeout=timeout,
                           input=stdin, cwd=cwd)
        return p.returncode, p.stdout
    except subprocess.TimeoutExpired:
        return "timeout", b""


def build_stage0(stage0, src, out, entry=None):
    cmd = [str(stage0), "build", str(src), "--single-core",
           "-O2", "-o", str(out)]
    if entry and entry != "ਮੁੱਖ":
        cmd[3:3] = ["--entry", entry]
    rc, _ = run(cmd)
    return rc == 0


def build_emitter(emitter, src, work, entry=None):
    cmd = [str(emitter), str(src)]
    if entry and entry != "ਮੁੱਖ":
        cmd += ["--entry", entry]
    rc, ir = run(cmd)
    if rc != 42 or not ir:
        return False
    ll = work / "out.ll"
    ll.write_bytes(ir)
    host = ([str(HOST_IO_O)] if HOST_IO_O else
            [str(ROOT / "compiler/src/host_io.c"),
             "-I", str(ROOT / "compiler/src")])
    rc, _ = run([CLANG, "-O2", str(ll)] + host +
                ["-o", str(work / "emit-bin")])
    return rc == 0


def main():
    started = time.monotonic()
    work = pathlib.Path(tempfile.mkdtemp(prefix="c06-diff-"))
    stage0 = work / "stage0"
    print("building stage0 ...", flush=True)
    cargo = pathlib.Path.home() / ".cargo/bin/cargo"
    rc, _ = run([str(cargo) if cargo.exists() else "cargo",
                 "build", "--release", "--manifest-path",
                 str(ROOT / "compiler/Cargo.toml")], timeout=600)
    built = ROOT / "compiler/target/release/nirmal"
    if rc != 0 or not built.exists():
        print("::error::stage0 build FAIL rc=" + str(rc))
        return 2
    stage0 = built
    emitter = work / "emitter"
    # E111: emitter IR wadda hai (1.6MB+), clang-18 CI te
    # 30s default timeout ghatt si, job early fail hunda si.
    rc, _ = run([str(stage0), "build",
                 str(ROOT / "compiler/selfhost/emitter.nirmal"),
                 "--single-core", "-O2", "-o", str(emitter)],
                timeout=600)
    if rc != 0:
        print("::error::emitter build FAIL rc=" + str(rc))
        return 2

    cases = []  # (name, path, expect_reject, entry)
    seen = set()
    with open(FIXTURES / "manifest.tsv", encoding="utf-8") as f:
        for row in csv.DictReader(f, delimiter="\t"):
            key = (row["source"], row["entry"], row["outcome"])
            if key in seen:
                continue
            seen.add(key)
            entry = None if row["entry"] == "-" else row["entry"]
            cases.append((row["source"], FIXTURES / row["source"],
                          row["outcome"] == "error", entry))
    for src in sorted(BENCH.glob("*.nirmal")):
        cases.append((f"bench/{src.name}", src, False, None))
    # E93: manifest ton bahar de saare .nirmal. expect_reject
    # None = dono-reject theek hai (koi ਮੁੱਖ nahi / module /
    # opt-in), ikko build kare taan mismatch.
    in_manifest = {c[0] for c in cases}
    for src in sorted(FIXTURES.glob("*.nirmal")):
        if src.name not in in_manifest:
            cases.append((src.name, src, None, None))
    for pat in ("kernel/*.nirmal", "selfhost/*.nirmal",
                "compiler/selfhost/*.nirmal"):
        for src in sorted(ROOT.glob(pat)):
            cases.append((str(src.relative_to(ROOT)), src, None, None))

    # E111: host_io.o ik vaar precompile (har case vich .c
    # dobara compile sab ton wadda kharcha si).
    global HOST_IO_O
    host_o = work / "host_io.o"
    rc, _ = run([CLANG, "-O2", "-c",
                 str(ROOT / "compiler/src/host_io.c"),
                 "-I", str(ROOT / "compiler/src"),
                 "-o", str(host_o)])
    if rc == 0 and host_o.exists():
        HOST_IO_O = host_o

    match = both_reject = stage0_only = emitter_only = 0
    tally_lock = threading.Lock()  # E112 synthetic pool
    mismatches = []

    # E111: pehla case-set worker pool vich (har case apna
    # subdir, shared stage0-bin/emit-bin takraav nahi);
    # map order barkarar, tally deterministic. E112:
    # synthetic section vi pool vich, har case apna subdir.
    def run_case(item):
        idx, (name, src, expect_reject, entry) = item
        cdir = work / f"case-{idx}"
        cdir.mkdir()
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin, entry)
        e_ok = build_emitter(emitter, src, cdir, entry)
        if expect_reject is None and not s_ok and not e_ok:
            return "both_reject", None
        if expect_reject:
            if not s_ok and not e_ok:
                return "both_reject", None
            if s_ok and e_ok:
                return None, f"{name}[{entry}]: error fixture dono accept"
            if s_ok:
                return None, f"{name}[{entry}]: error fixture stage0 accept, emitter reject"
            return None, f"{name}[{entry}]: error fixture emitter accept, stage0 reject"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10,
                              stdin=b"test\n")
            e_rc, e_out = run([str(cdir / "emit-bin")], timeout=10,
                              stdin=b"test\n")
            if s_rc == e_rc and s_out == e_out:
                return "match", None
            return None, (f"{name}[{entry}]: stage0 rc={s_rc} "
                          f"out={s_out[:60]!r} emitter rc={e_rc} "
                          f"out={e_out[:60]!r}")
        if s_ok:
            return "stage0_only", f"{name}[{entry}]: stage0 build ok, emitter reject/fail"
        if e_ok:
            return "emitter_only", f"{name}[{entry}]: emitter build ok, stage0 reject/fail"
        return "both_reject", f"{name}[{entry}]: dono build fail (manifest exit row)"

    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        for kind, msg in pool.map(run_case, enumerate(cases)):
            if kind == "match":
                match += 1
            elif kind == "both_reject":
                both_reject += 1
            elif kind == "stage0_only":
                stage0_only += 1
            elif kind == "emitter_only":
                emitter_only += 1
            if msg:
                mismatches.append(msg)

    # E94 synthetic argv/stdin: ikko program, kai input.
    argv_src = work / "argv-case.nirmal"
    argv_src.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਜੇ ਦਲੀਲਗਿਣਤੀ() < 2 { ਲਿਖੋ(\"NONE\\n\"); ਵਾਪਸ 1; }\n"
        "    ਲਿਖੋ(\"[\"); ਲਿਖੋ(ਦਲੀਲ(1)); ਲਿਖੋ(\"]\");\n"
        "    ਜੇ ਦਲੀਲਗਿਣਤੀ() > 2 { ਲਿਖੋ(ਦਲੀਲ(2)); } ਨਹੀਂਤਾਂ { ਲਿਖੋ(\"-\"); }\n"
        "    ਲਿਖੋ(\"\\n\");\n"
        "    ਵਾਪਸ ਦਲੀਲਗਿਣਤੀ();\n}\n", encoding="utf-8")
    stdin_src = work / "stdin-case.nirmal"
    stdin_src.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਰੱਖ ਲਾਈਨ: ਲਿਖਤ = ਪੜ੍ਹੋ();\n"
        "    ਲਿਖੋ(\"[\"); ਲਿਖੋ(ਲਾਈਨ); ਲਿਖੋ(\"]\\n\");\n"
        "    ਵਾਪਸ ਲੰਬਾਈ(ਲਾਈਨ);\n}\n", encoding="utf-8")
    synth = [
        ("argv/0", argv_src, [], None),
        ("argv/1", argv_src, ["hello"], None),
        ("argv/3", argv_src, ["a", "b", "c"], None),
        ("argv/empty", argv_src, [""], None),
        ("argv/punjabi", argv_src, ["ਪੰਜਾਬੀ", "ਦੂਜਾ"], None),
        ("argv/big", argv_src, ["x" * 5000], None),
        ("argv/space-flag", argv_src, ["a b", "--entry"], None),
        ("stdin/line", stdin_src, [], b"hello\n"),
        ("stdin/empty", stdin_src, [], b""),
        ("stdin/no-newline", stdin_src, [], b"no-newline"),
        ("stdin/big", stdin_src, [], b"x" * 5000 + b"\n"),
        ("stdin/punjabi", stdin_src, [], "ਪੰਜਾਬੀ\n".encode()),
        ("stdin/two-lines", stdin_src, [], b"line1\nline2\n"),
    ]
    # E112: do program ik vaar build (apna subdir), phir
    # saare argv/stdin run worker pool vich.
    built_synth = {}
    for src in (argv_src, stdin_src):
        cdir = work / f"synth-build-{src.stem}"
        cdir.mkdir()
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        built_synth[src] = (s_ok, s_bin, e_ok, cdir / "emit-bin")

    def _synth_argv(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src, args, stdin = item
        s_ok, s_bin, e_ok, e_bin = built_synth[src]
        cases.append((name, src, False, None))
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)] + args, timeout=10,
                              stdin=stdin)
            e_rc, e_out = run([str(e_bin)] + args, timeout=10,
                              stdin=stdin)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"{name}: stage0 rc={s_rc} out={s_out[:60]!r} "
                    f"emitter rc={e_rc} out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(f"{name}: stage0 build ok, emitter reject/fail")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(f"{name}: emitter build ok, stage0 reject/fail")
        else:
            with tally_lock:
                both_reject += 1
            mismatches.append(f"{name}: dono build fail (synthetic)")

    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_argv, synth))

    # E95 synthetic error: galat program, dono reject exit 1.
    # Message compare nahi (C15 diagnostics), sirf exit code.
    M = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n%s\n}\n"
    err_cases = {
        "unknown-var": M % "ਵਾਪਸ ਅਣਜਾਣ;",
        "unknown-fn": M % "ਵਾਪਸ ਅਣਜਾਣ(1);",
        "type-decl": M % 'ਰੱਖ x: ਪੂਰਨ੩੨ = "hi"; ਵਾਪਸ x;',
        "type-ret": M % 'ਵਾਪਸ "hi";',
        "type-assign": M % 'ਬਦਲ x = 1; x = "hi"; ਵਾਪਸ x;',
        "arity-few": "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
                     "{ ਵਾਪਸ a + b; }\n" + M % "ਵਾਪਸ ਜੋੜ(1);",
        "arity-many": "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
                      "{ ਵਾਪਸ a; }\n" + M % "ਵਾਪਸ ਜੋੜ(1, 2);",
        "dup-decl": M % "ਰੱਖ x = 1; ਰੱਖ x = 2; ਵਾਪਸ x;",
        "dup-fn": "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n"
                  "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 2; }\n" + M % "ਵਾਪਸ f();",
        "int-condition": M % "ਜੇ 1 { ਵਾਪਸ 1; } ਵਾਪਸ 0;",
        "overflow-literal": M % "ਵਾਪਸ 99999999999999999999;",
        "overflow-i8": M % "ਰੱਖ x: ਪੂਰਨ੮ = 200; ਵਾਪਸ x;",
        "missing-return": "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
                          " ਜੇ ਝੂਠ { ਵਾਪਸ 1; }\n}\n",
        "stray-break": "ਕੰਮ ਮੁੱਖ() { ਰੋਕ; }\n",
        "borrow-conflict": M % "ਬਦਲ x = 1; ਰੱਖ a = &ਬਦਲ x; "
                               "ਰੱਖ b = &ਬਦਲ x; ਵਾਪਸ *a + *b;",
        "borrow-shared-mut": M % "ਬਦਲ x = 1; ਰੱਖ a = &x; "
                                 "ਰੱਖ b = &ਬਦਲ x; ਵਾਪਸ *a + *b;",
        "assign-immutable": M % "ਰੱਖ x = 1; x = 2; ਵਾਪਸ x;",
        "assign-param": "ਕੰਮ f(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
                        "{ a = 2; ਵਾਪਸ a; }\n" + M % "ਵਾਪਸ f(1);",
        "assign-field-immutable":
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n"
            + M % "ਰੱਖ p = ਬਿੰਦੂ { y: 2, x: 40 }; p.x = 42; ਵਾਪਸ p.x;",
        "syntax": "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ; }\n",
        "div-type": M % 'ਵਾਪਸ 1 + "hi";',
        "call-nonfn": M % "ਰੱਖ x = 1; ਵਾਪਸ x();",
        "index-oob-const": M % "ਰੱਖ a: [ਪੂਰਨ੩੨; 3] = [1, 2, 3]; "
                               "ਵਾਪਸ a[5];",
    }
    def _synth_err_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-err_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"err/{name}", src, True, None))
        s_rc, _ = run([str(stage0), "build", str(src),
                       "--single-core", "-O2",
                       "-o", str(cdir / "bin")])
        e_rc, _ = run([str(emitter), str(src)])
        if s_rc == 1 and e_rc == 1:
            with tally_lock:
                both_reject += 1
        elif s_rc == 0 and e_rc == 42:
            mismatches.append(f"err/{name}: error case dono accept")
        elif s_rc == 0:
            mismatches.append(
                f"err/{name}: stage0 accept, emitter reject rc={e_rc}")
        elif e_rc == 42:
            mismatches.append(
                f"err/{name}: emitter accept, stage0 reject rc={s_rc}")
        else:
            mismatches.append(
                f"err/{name}: reject exit alag stage0={s_rc} "
                f"emitter={e_rc}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_err_cases, err_cases.items()))
    # Bad entry: sahi program, galat --entry dono reject.
    cases.append(("err/bad-entry", argv_src, True, "ਅਣਜਾਣ"))
    s_rc, _ = run([str(stage0), "build", str(argv_src),
                   "--entry", "ਅਣਜਾਣ", "--single-core", "-O2",
                   "-o", str(work / "err-bin")])
    e_rc, _ = run([str(emitter), str(argv_src),
                   "--entry", "ਅਣਜਾਣ"])
    if s_rc == 1 and e_rc == 1:
        both_reject += 1
    else:
        mismatches.append(
            f"err/bad-entry: stage0={s_rc} emitter={e_rc}")

    # E96 synthetic runtime trap: program build hunda hai,
    # chaldeyaan trap karda hai. Runtime value ਦਲੀਲਗਿਣਤੀ()
    # ton aanda hai (0 args => 1) taan const-fold/reject na
    # hove. Exit code/signal + stdout compare, timeout 10s.
    # Null/raw pointer case nahi: ਅਸੁਰੱਖਿਅਤ crash signal
    # platform te nirbhar hai, safe test nahi banda.
    Z = "ਰੱਖ z = ਦਲੀਲਗਿਣਤੀ() - 1; "  # runtime 0
    trap_cases = {
        "div-zero": M % (Z + "ਵਾਪਸ 10 / z;"),
        "mod-zero": M % (Z + "ਵਾਪਸ 10 % z;"),
        "div-min": M % ("ਰੱਖ m = 0 - 2147483647 - 1; "
                        "ਰੱਖ n = 0 - ਦਲੀਲਗਿਣਤੀ(); ਵਾਪਸ m / n;"),
        "mod-min": M % ("ਰੱਖ m = 0 - 2147483647 - 1; "
                        "ਰੱਖ n = 0 - ਦਲੀਲਗਿਣਤੀ(); ਵਾਪਸ m % n;"),
        "negate-min": M % ("ਰੱਖ m = 0 - 2147483647 - 1; "
                           "ਵਾਪਸ -m;"),
        "overflow-add": M % ("ਰੱਖ w = 2147483647; "
                             "ਵਾਪਸ w + ਦਲੀਲਗਿਣਤੀ();"),
        "overflow-sub": M % ("ਰੱਖ m = 0 - 2147483647 - 1; "
                             "ਵਾਪਸ m - ਦਲੀਲਗਿਣਤੀ();"),
        "overflow-mul": M % ("ਰੱਖ w = 100000; "
                             "ਵਾਪਸ w * (30000 + ਦਲੀਲਗਿਣਤੀ());"),
        "oob-read": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; ੩];\n"
                    + M % "ਵਾਪਸ ਖਾਨੇ[ਦਲੀਲਗਿਣਤੀ() + 2];",
        "oob-write": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; ੩];\n"
                     + M % ("ਖਾਨੇ[ਦਲੀਲਗਿਣਤੀ() + 2] = 42; "
                            "ਵਾਪਸ ਖਾਨੇ[0];"),
        "oob-negative": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; ੩];\n"
                        + M % (Z + "ਵਾਪਸ ਖਾਨੇ[z - 1];"),
        "shift-wide": M % "ਵਾਪਸ 1 << (ਦਲੀਲਗਿਣਤੀ() + 31);",
        "shift-negative": M % (Z + "ਵਾਪਸ 1 << (z - 1);"),
        "stdout-before-trap": M % (Z + 'ਲਿਖੋ("before\\n"); '
                                   "ਵਾਪਸ 10 / z;"),
    }
    def _synth_trap_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-trap_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"trap/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out and s_rc != 0:
                with tally_lock:
                    match += 1
            elif s_rc == e_rc and s_out == e_out:
                mismatches.append(
                    f"trap/{name}: trap nahi hoya, dono rc=0")
            else:
                mismatches.append(
                    f"trap/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"trap/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"trap/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            mismatches.append(f"trap/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_trap_cases, trap_cases.items()))

    # E97 synthetic float edge: NaN/inf/-0/subnormal/
    # conversion/rounding/fma/minmax/literal. Har program
    # check pass hon te 42, nahi taan alag code; dono raah
    # exit+stdout exact compare. Print-format: float print
    # builtin hai hi nahi (ਲਿਖੋ sirf text), dono reject.
    float_cases = {
        "nan": M % ("ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = 0.0; ਰੱਖ n = z / z; "
                    "ਜੇ n == n { ਵਾਪਸ 1; } "
                    "ਜੇ !(n != n) { ਵਾਪਸ 2; } "
                    "ਜੇ n < 1.0 || n > 1.0 || n <= n { ਵਾਪਸ 3; } "
                    "ਵਾਪਸ 42;"),
        "inf": M % ("ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = 0.0; ਰੱਖ i = 1.0 / z; "
                    "ਰੱਖ j = -1.0 / z; "
                    "ਜੇ !(i > 1.0e308) { ਵਾਪਸ 1; } "
                    "ਜੇ !(j < -1.0e308) { ਵਾਪਸ 2; } "
                    "ਰੱਖ n = i - i; ਜੇ n == n { ਵਾਪਸ 3; } "
                    "ਰੱਖ m = i / i; ਜੇ m == m { ਵਾਪਸ 4; } "
                    "ਵਾਪਸ 42;"),
        "neg-zero": M % ("ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = -0.0; "
                         "ਜੇ z != 0.0 { ਵਾਪਸ 1; } "
                         "ਜੇ !(1.0 / z < -1.0e308) { ਵਾਪਸ 2; } "
                         "ਰੱਖ p = z * -1.0; "
                         "ਜੇ !(1.0 / p > 1.0e308) { ਵਾਪਸ 3; } "
                         "ਰੱਖ s = z + z; "
                         "ਜੇ !(1.0 / s < -1.0e308) { ਵਾਪਸ 4; } "
                         "ਵਾਪਸ 42;"),
        "subnormal64": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 5.0e-324; "
                            "ਜੇ !(a > 0.0) { ਵਾਪਸ 1; } "
                            "ਜੇ !(a < 1.0e-320) { ਵਾਪਸ 2; } "
                            "ਰੱਖ b = a + a; "
                            "ਜੇ b != 1.0e-323 { ਵਾਪਸ 3; } "
                            "ਰੱਖ c: ਦਸ਼ਮਲਵ੬੪ = 1.0e-320; "
                            "ਜੇ !(c > a) { ਵਾਪਸ 4; } "
                            "ਰੱਖ d: ਦਸ਼ਮਲਵ੬੪ = 1.0e-330; "
                            "ਜੇ d != 0.0 { ਵਾਪਸ 5; } "
                            "ਰੱਖ e: ਦਸ਼ਮਲਵ੬੪ = -1.0e-330; "
                            "ਜੇ !(1.0 / e < -1.0e308) { ਵਾਪਸ 6; } "
                            "ਵਾਪਸ 42;"),
        "subnormal32": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = 1.0e-45; "
                            "ਜੇ !(a > 0.0) { ਵਾਪਸ 1; } "
                            "ਜੇ !(a < 1.0e-40) { ਵਾਪਸ 2; } "
                            "ਰੱਖ b: ਦਸ਼ਮਲਵ੩੨ = 1.0e-46; "
                            "ਜੇ b != 0.0 { ਵਾਪਸ 3; } "
                            "ਰੱਖ c: ਦਸ਼ਮਲਵ੩੨ = -1.0e-46; "
                            "ਰੱਖ d: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(c); "
                            "ਜੇ !(1.0 / d < -1.0e308) { ਵਾਪਸ 4; } "
                            "ਵਾਪਸ 42;"),
        "f32-narrow": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = ਜਾਂਚਬਦਲੀ(1.1); "
                           "ਰੱਖ b: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(a); "
                           "ਜੇ b == 1.1 { ਵਾਪਸ 1; } "
                           "ਜੇ !(b > 1.1) { ਵਾਪਸ 2; } "
                           "ਰੱਖ c: ਦਸ਼ਮਲਵ੩੨ = ਜਾਂਚਬਦਲੀ(16777217.0); "
                           "ਰੱਖ d: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(c); "
                           "ਜੇ d != 16777216.0 { ਵਾਪਸ 3; } "
                           "ਵਾਪਸ 42;"),
        "rounding": M % ("ਜੇ 0.1 + 0.2 == 0.3 { ਵਾਪਸ 1; } "
                         "ਜੇ !(0.1 + 0.2 > 0.3) { ਵਾਪਸ 2; } "
                         "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 9007199254740992.0; "
                         "ਜੇ a + 1.0 != a { ਵਾਪਸ 3; } "
                         "ਜੇ a + 2.0 == a { ਵਾਪਸ 4; } ਵਾਪਸ 42;"),
        "convert-trunc": M % ("ਰੱਖ a: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(41.9); "
                              "ਜੇ a != 41 { ਵਾਪਸ 1; } "
                              "ਰੱਖ b: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(-41.9); "
                              "ਜੇ b != -41 { ਵਾਪਸ 2; } "
                              "ਰੱਖ c: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(-42); "
                              "ਜੇ c != -42.0 { ਵਾਪਸ 3; } ਵਾਪਸ 42;"),
        "convert-overflow": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = "
                                 "ਜਾਂਚਬਦਲੀ(1.0e300); "
                                 "ਜੇ a == a { ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
        "fma-exact": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 134217729.0; "
                          "ਰੱਖ b: ਦਸ਼ਮਲਵ੬੪ = 134217727.0; "
                          "ਰੱਖ c: ਦਸ਼ਮਲਵ੬੪ = -18014398509481984.0; "
                          "ਜੇ ਫਮਾ(a, b, c) != -1.0 { ਵਾਪਸ 1; } "
                          "ਜੇ a * b + c != 0.0 { ਵਾਪਸ 2; } "
                          "ਵਾਪਸ 42;"),
        "minmax-nan": M % ("ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = 0.0; "
                           "ਰੱਖ n = z / z; "
                           "ਰੱਖ a = ਘੱਟੋਘੱਟ(n, 1.0); "
                           "ਜੇ a == a { ਵਾਪਸ 1; } "
                           "ਰੱਖ b = ਵੱਧੋਵੱਧ(1.0, n); "
                           "ਜੇ b == b { ਵਾਪਸ 2; } "
                           "ਜੇ ਘੱਟੋਘੱਟ(-0.0, 0.0) != 0.0 { ਵਾਪਸ 3; } "
                           "ਵਾਪਸ 42;"),
        "literal-parse": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 1.7976931348623157e308; "
                              "ਜੇ !(a > 1.0e308) { ਵਾਪਸ 1; } "
                              "ਰੱਖ b: ਦਸ਼ਮਲਵ੬੪ = 2.2250738585072014e-308; "
                              "ਜੇ !(b > 0.0) { ਵਾਪਸ 2; } "
                              "ਰੱਖ c: ਦਸ਼ਮਲਵ੬੪ = 0.30000000000000004; "
                              "ਜੇ c != 0.1 + 0.2 { ਵਾਪਸ 3; } "
                              "ਵਾਪਸ 42;"),
        "print-format": M % "ਲਿਖੋ(1.5); ਵਾਪਸ 42;",
    }
    def _synth_float_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-float_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"float/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"float/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"float/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"float/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name != "print-format":
                mismatches.append(f"float/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_float_cases, float_cases.items()))

    # E98 synthetic string/unicode edge: khaali/combining/
    # emoji/escape/slice/find/starts-ends/compare/long
    # match; invalid escape/control/NUL/concat dono-reject;
    # char literal known-gap (E64 other worker).
    string_cases = {
        "empty": M % 'ਲਿਖੋ(""); ਵਾਪਸ ਲੰਬਾਈ("") + ਅੱਖਰਗਿਣਤੀ("") + 42;',
        "combining": M % 'ਲਿਖੋ("ਕਿ \u0a16\u0a3c \u0a59"); ਵਾਪਸ ਅੱਖਰਗਿਣਤੀ("ਕਿ") * 10 + ਅੱਖਰਗਿਣਤੀ("\u0a16\u0a3c");',
        "emoji": M % 'ਲਿਖੋ("\U0001F600"); ਵਾਪਸ ਲੰਬਾਈ("\U0001F600") * 10 + ਅੱਖਰਗਿਣਤੀ("\U0001F600") + ਬਾਈਟ("\U0001F600", 0) - 240;',
        "escapes": M % r'ਲਿਖੋ("a\nb\t\"c\\d\re"); ਵਾਪਸ ਲੰਬਾਈ("a\nb\t\"c\\d\re") + 33;',
        "slice-mid": M % 'ਲਿਖੋ(ਟੁਕੜਾ("aਪੰਜਾਬੀb", 2, 5)); ਲਿਖੋ("|"); ਲਿਖੋ(ਟੁਕੜਾ("aਪੰਜਾਬੀb", 1, 4)); ਵਾਪਸ ਲੰਬਾਈ(ਟੁਕੜਾ("aਪੰਜਾਬੀb", 1, 4)) + 39;',
        "slice-oob": M % 'ਲਿਖੋ(ਟੁਕੜਾ("abc", 2, 99)); ਲਿਖੋ("|"); ਲਿਖੋ(ਟੁਕੜਾ("abc", 5, 9)); ਲਿਖੋ("|"); ਲਿਖੋ(ਟੁਕੜਾ("abc", -1, 2)); ਵਾਪਸ 42;',
        "find": M % 'ਵਾਪਸ ਲੱਭੋ("aaaa", "aa") + ਲੱਭੋ("abcabc", "bc") + ਲੱਭੋ("abc", "") + ਲੱਭੋ("abc", "z") + 42;',
        "find-punjabi": M % 'ਵਾਪਸ ਲੱਭੋ("ਪੰਜਾਬੀ", "ਜਾ") + 42;',
        "starts-ends": M % 'ਜੇ ਸ਼ੁਰੂ("ਪੰਜਾਬੀ", "ਪੰ") { ਜੇ ਅੰਤ("ਪੰਜਾਬੀ", "ਬੀ") { ਵਾਪਸ 42; } } ਵਾਪਸ 1;',
        "compare": M % 'ਜੇ "abc" == "abc" { ਜੇ "abc" != "abd" { ਜੇ "abc" < "abd" { ਜੇ "abc" <= "abc" { ਜੇ "abd" > "abc" { ਜੇ "abc" >= "abc" { ਜੇ "ਪੰ" != "ਪਾ" { ਜੇ "" < "a" { ਵਾਪਸ 42; } } } } } } } } ਵਾਪਸ 1;',
        "compare-var": M % 'ਰੱਖ a = "ਪੰਜਾਬੀ"; ਰੱਖ b = "ਪੰਜਾਬ"; ਜੇ a > b { ਜੇ b < a { ਵਾਪਸ 42; } } ਵਾਪਸ 1;',
        "long": M % ('ਲਿਖੋ("' + "a" * 5000 + '"); ਵਾਪਸ ਲੰਬਾਈ("' + "a" * 5000 + '") - 4958;'),
        "uescape": M % r'ਲਿਖੋ("\u{41}"); ਵਾਪਸ 42;',
        "surrogate": M % r'ਲਿਖੋ("\u{D800}"); ਵਾਪਸ 42;',
        "too-big": M % r'ਲਿਖੋ("\u{110000}"); ਵਾਪਸ 42;',
        "badescape": M % r'ਲਿਖੋ("\q"); ਵਾਪਸ 42;',
        "hexescape": M % r'ਲਿਖੋ("\x41"); ਵਾਪਸ 42;',
        "nul-escape": M % r'ਲਿਖੋ("a\0b"); ਵਾਪਸ 42;',
        "control-literal": M % 'ਲਿਖੋ("a\tb"); ਵਾਪਸ 42;',
        "nul-literal": M % 'ਲਿਖੋ("a\x00b"); ਵਾਪਸ 42;',
        "concat": M % 'ਲਿਖੋ("ਪੰ" + "ਜਾਬੀ"); ਵਾਪਸ 42;',
        "char-literal.nirmal": M % "ਰੱਖ c: ਅੱਖਰ = 'ਪ'; ਵਾਪਸ 42;",
        # E160: interpolation hai hi nahi, akhar literal;
        # NBSP/U+2028 match, C1 control dono-reject.
        "interp-literal": M % 'ਲਿਖੋ("a{x}${y}b"); ਵਾਪਸ ਲੰਬਾਈ("a{x}${y}b") + 33;',
        "nbsp": M % 'ਲਿਖੋ("a\u00a0b"); ਵਾਪਸ ਲੰਬਾਈ("a\u00a0b") + 38;',
        "u2028": M % 'ਲਿਖੋ("a\u2028b"); ਵਾਪਸ ਲੰਬਾਈ("a\u2028b") + 37;',
        "char-esc-del-c1": M % r"ਰੱਖ a: ਅੱਖਰ = '\u{7f}'; ਰੱਖ b: ਅੱਖਰ = '\u{85}'; ਵਾਪਸ 42;",
        "many-strings": M % ("".join(f'ਲਿਖੋ("s{i}");' for i in range(4100)) + "ਵਾਪਸ 42;"),
        "c1-80": M % 'ਲਿਖੋ("a\u0080b"); ਵਾਪਸ 42;',
        "c1-85": M % 'ਲਿਖੋ("a\u0085b"); ਵਾਪਸ 42;',
        "c1-9f": M % 'ਲਿਖੋ("a\u009fb"); ਵਾਪਸ 42;',
        "char-del": M % "ਰੱਖ c: ਅੱਖਰ = '\x7f'; ਵਾਪਸ 42;",
        "char-c1": M % "ਰੱਖ c: ਅੱਖਰ = '\u0085'; ਵਾਪਸ 42;",
        "raw-string": M % r'ਲਿਖੋ(r"a\nb"); ਵਾਪਸ 42;',
        "esc-squote": M % "ਲਿਖੋ(\"a\\'b\"); ਵਾਪਸ 42;",
        "esc-a": M % r'ਲਿਖੋ("a\ab"); ਵਾਪਸ 42;',
        "multiline": M % 'ਲਿਖੋ("a\nb"); ਵਾਪਸ 42;',
        # Phase 5 hosted hooks parity: deterministic
        # outcomes only (missing env, exit codes, ranges).
        "hosted-env-missing": M % 'ਜੇ ਵਾਤਾਵਰਨਹੈ("NIRMAL_DIFF_MISSING_XYZ") { ਵਾਪਸ 1; } ਜੇ ਲੰਬਾਈ(ਵਾਤਾਵਰਨ("NIRMAL_DIFF_MISSING_XYZ")) != 0 { ਵਾਪਸ 2; } ਜੇ ਵਾਤਾਵਰਨਹੈ("A=B") { ਵਾਪਸ 3; } ਵਾਪਸ 42;',
        "hosted-time": M % 'ਜੇ ਸਮਾਂ() < 1700000000 { ਵਾਪਸ 1; } ਰੱਖ t = ਇਕਸਾਰਨੈਨੋ(); ਜੇ t < 0 { ਵਾਪਸ 2; } ਜੇ ਸੌਂਵੋ(1) != 0 { ਵਾਪਸ 3; } ਜੇ ਇਕਸਾਰਨੈਨੋ() < t { ਵਾਪਸ 4; } ਜੇ ਸੌਂਵੋ(-1) != -1 { ਵਾਪਸ 5; } ਵਾਪਸ 42;',
        "hosted-random-pid": M % 'ਬਦਲ i = 0; ਜਦਤੱਕ i < 32 { ਰੱਖ b = ਬੇਤਰਤੀਬਬਾਈਟ(); ਜੇ b < 0 || b > 255 { ਵਾਪਸ 1; } i = i + 1; } ਜੇ ਪ੍ਰਕਿਰਿਆਪਛਾਣ() <= 0 { ਵਾਪਸ 2; } ਵਾਪਸ 42;',
        "hosted-process": M % 'ਜੇ ਹੁਕਮਚਲਾਓ("/bin/true", "") != 0 { ਵਾਪਸ 1; } ਜੇ ਹੁਕਮਚਲਾਓ("/bin/false", "") != 1 { ਵਾਪਸ 2; } ਜੇ ਹੁਕਮਚਲਾਓ("/nonexistent/nirmal-xyz", "") != -1 { ਵਾਪਸ 3; } ਵਾਪਸ 42;',
        # v0.12-15 multi-arg: /bin/test exit codes prove argv
        # boundaries (no shell); gap/empty/no-PATH are -1.
        "hosted-process4": M % 'ਜੇ ਹੁਕਮਚਲਾਓ੪("/bin/test", "a b", "=", "a b", "") != 0 { ਵਾਪਸ 1; } ਜੇ ਹੁਕਮਚਲਾਓ੪("/bin/test", "a b", "=", "a", "") != 1 { ਵਾਪਸ 2; } ਜੇ ਹੁਕਮਚਲਾ੪("/bin/test", "!", "a", "=", "b") != 0 { ਵਾਪਸ 3; } ਜੇ ਹੁਕਮਚਲਾਓ੪("/bin/true", "", "x", "", "") != -1 { ਵਾਪਸ 4; } ਜੇ ਹੁਕਮਚਲਾਓ੪("", "x", "", "", "") != -1 { ਵਾਪਸ 5; } ਜੇ ਹੁਕਮਚਲਾਓ੪("test", "a", "=", "a", "") != -1 { ਵਾਪਸ 6; } ਜੇ ਹੁਕਮਚਲਾਓ੪("/bin/true", "", "", "", "") != 0 { ਵਾਪਸ 7; } ਵਾਪਸ 42;', 
        "hosted-process4-arity": M % 'ਰੱਖ r = ਹੁਕਮਚਲਾਓ੪("/bin/true", "", "", ""); ਵਾਪਸ 42;', 
        "hosted-process4-type": M % 'ਰੱਖ r = ਹੁਕਮਚਲਾਓ੪("/bin/true", 1, "", "", ""); ਵਾਪਸ 42;', 
        "aggregate-fields": 'ਬਣਤਰ ਅੰਦਰ { x: ਪੂਰਨ੩੨ }\n' + 'ਬਣਤਰ ਬਾਹਰ { s: ਲਿਖਤ, p: *ਬਦਲ ਕੁਦਰਤੀ੮, inner: ਅੰਦਰ }\n' + M % 'ਰੱਖ b = ਬਾਹਰ { s: "ਪੰ", p: ਖਾਲੀਪਤਾ, inner: ਅੰਦਰ { x: 36 } }; ਜੇ b.p != ਖਾਲੀਪਤਾ { ਵਾਪਸ 1; } ਰੱਖ i = b.inner; ਵਾਪਸ i.x + ਲੰਬਾਈ(b.s);',
        "aggregate-recursive": 'ਬਣਤਰ ਗੋਲ { next: ਗੋਲ }\n' + M % 'ਵਾਪਸ 42;',
        "aggregate-ref-field": 'ਬਣਤਰ ਬੁਰਾ { r: &ਪੂਰਨ੩੨ }\n' + M % 'ਵਾਪਸ 42;',
        # Networking loopback parity: ephemeral port,
        # deterministic roundtrip bytes and negatives.
        "hosted-net-loopback": M % 'ਰੱਖ s = ਜਾਲਸੁਣੋ(0); ਜੇ s < 0 { ਵਾਪਸ 1; } ਰੱਖ p = ਜਾਲਪੋਰਟ(s); ਜੇ p < 1 { ਵਾਪਸ 2; } ਜੇ ਜਾਲਮੰਨੋ(s, 50) != -1 { ਵਾਪਸ 3; } ਰੱਖ c = ਜਾਲਜੁੜੋ(p, 2000); ਜੇ c < 0 { ਵਾਪਸ 4; } ਰੱਖ a = ਜਾਲਮੰਨੋ(s, 2000); ਜੇ a < 0 { ਵਾਪਸ 5; } ਜੇ ਜਾਲਭੇਜੋ(c, "ping", 2000) != 4 { ਵਾਪਸ 6; } ਬਦਲ total = 0; ਜਦਤੱਕ total < 4 { ਰੱਖ n = ਜਾਲਲਓ(a, 64, 2000); ਜੇ n <= 0 { ਵਾਪਸ 7; } ਬਦਲ i = 0; ਜਦਤੱਕ i < n { ਜੇ ਜਾਲਬਾਈਟ(i) != ਬਾਈਟ("ping", total + i) { ਵਾਪਸ 8; } i = i + 1; } total = total + n; } ਜੇ ਜਾਲਬੰਦਕਰੋ(c) != 0 { ਵਾਪਸ 9; } ਜੇ ਜਾਲਲਓ(a, 64, 2000) != 0 { ਵਾਪਸ 10; } ਜੇ ਜਾਲਬੰਦਕਰੋ(a) != 0 || ਜਾਲਬੰਦਕਰੋ(s) != 0 { ਵਾਪਸ 11; } ਵਾਪਸ 42;',
        "hosted-net-invalid": M % 'ਜੇ ਜਾਲਸੁਣੋ(-1) != -1 || ਜਾਲਸੁਣੋ(65536) != -1 { ਵਾਪਸ 1; } ਜੇ ਜਾਲਜੁੜੋ(0, 100) != -1 || ਜਾਲਜੁੜੋ(80, -1) != -1 { ਵਾਪਸ 2; } ਜੇ ਜਾਲਪੋਰਟ(-1) != -1 || ਜਾਲਮੰਨੋ(-1, 0) != -1 { ਵਾਪਸ 3; } ਜੇ ਜਾਲਭੇਜੋ(-1, "x", 0) != -1 || ਜਾਲਲਓ(-1, 64, 0) != -1 { ਵਾਪਸ 4; } ਜੇ ਜਾਲਬਾਈਟ(-1) != -1 || ਜਾਲਬੰਦਕਰੋ(-1) != -1 { ਵਾਪਸ 5; } ਜੇ ਜਾਲਬੰਦਕਰੋ(1) != -1 { ਵਾਪਸ 6; } ਵਾਪਸ 42;',
        "hosted-net-arity": M % 'ਰੱਖ s = ਜਾਲਸੁਣੋ(); ਵਾਪਸ 42;',
        "hosted-net-type": M % 'ਰੱਖ n = ਜਾਲਭੇਜੋ(1, 2, 100); ਵਾਪਸ 42;',
        "hosted-env-arity": M % 'ਰੱਖ e = ਵਾਤਾਵਰਨ(); ਵਾਪਸ 42;',
        "hosted-sleep-type": M % 'ਰੱਖ s = ਸੌਂਵੋ("x"); ਵਾਪਸ 42;',
        "adjacent": M % 'ਲਿਖੋ("a" "b"); ਵਾਪਸ 42;',
    }
    string_reject = {"uescape", "surrogate", "too-big",
                     "badescape", "hexescape", "nul-escape",
                     "control-literal", "nul-literal", "concat",
                     "c1-80", "c1-85", "c1-9f", "char-del",
                     "char-c1", "raw-string", "esc-squote",
                     "esc-a", "multiline", "adjacent",
                     "hosted-env-arity", "hosted-sleep-type",
                     "hosted-net-arity", "hosted-net-type",
                     "hosted-process4-arity",
                     "hosted-process4-type",
                     "aggregate-recursive",
                     "aggregate-ref-field"}
    def _synth_string_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-string_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"string/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"string/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"string/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"string/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in string_reject:
                mismatches.append(f"string/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_string_cases, string_cases.items()))

    # E161 synthetic height/nesting boundary: stage0
    # E115 limit (height > 256 ja nesting > 256 reject)
    # emitter barabar; boundary ok ate boundary+1
    # dono-reject har pattern te.
    def _chain(n, op="+"):
        return op.join(["1"] * n)
    def _rightnest(n):
        e = "42"
        for _ in range(n):
            e = f"1+({e})"
        return e
    _id = "ਕੰਮ ਪਛਾਣ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }\n"
    height_cases = {
        "chain-257": M % f"ਵਾਪਸ {_chain(257)};",
        "paren-256": M % f"ਵਾਪਸ {'(' * 256}42{')' * 256};",
        "unary-256": M % f"ਵਾਪਸ {'- ' * 256}42;",
        "call-256": _id + M % f"ਵਾਪਸ {'ਪਛਾਣ(' * 256}42{')' * 256};",
        "rightnest-128": M % f"ਵਾਪਸ {_rightnest(128)};",
        "and-257": M % ("ਜੇ " + "&&".join(["ਸੱਚ"] * 257)
                        + " { ਵਾਪਸ 42; } ਵਾਪਸ 0;"),
        "ifblock-256": M % ("ਜੇ ਸੱਚ { " * 256 + "ਵਾਪਸ 42;"
                            + " }" * 256 + " ਵਾਪਸ 0;"),
        "elseif-255": M % ("ਜੇ ਝੂਠ { ਵਾਪਸ 0; } "
                           + "ਨਹੀਂਤਾਂ ਜੇ ਝੂਠ { ਵਾਪਸ 0; } " * 255
                           + "ਨਹੀਂਤਾਂ { ਵਾਪਸ 42; }"),
        "unsafe-256": M % ("ਅਸੁਰੱਖਿਅਤ { " * 256 + "ਵਾਪਸ 42;"
                           + " }" * 256),
        "call-chain-256": _id + M % f"ਵਾਪਸ ਪਛਾਣ({_chain(256)});",
        "seq-exprs": M % (f"ਰੱਖ a = {_chain(200)}; "
                          f"ਰੱਖ b = {_chain(200)}; ਵਾਪਸ 42;"),
        "chain-258": M % f"ਵਾਪਸ {_chain(258)};",
        "paren-257": M % f"ਵਾਪਸ {'(' * 257}42{')' * 257};",
        "unary-257": M % f"ਵਾਪਸ {'- ' * 257}42;",
        "call-257": _id + M % f"ਵਾਪਸ {'ਪਛਾਣ(' * 257}42{')' * 257};",
        "rightnest-129": M % f"ਵਾਪਸ {_rightnest(129)};",
        "and-258": M % ("ਜੇ " + "&&".join(["ਸੱਚ"] * 258)
                        + " { ਵਾਪਸ 42; } ਵਾਪਸ 0;"),
        "ifblock-257": M % ("ਜੇ ਸੱਚ { " * 257 + "ਵਾਪਸ 42;"
                            + " }" * 257 + " ਵਾਪਸ 0;"),
        "elseif-256": M % ("ਜੇ ਝੂਠ { ਵਾਪਸ 0; } "
                           + "ਨਹੀਂਤਾਂ ਜੇ ਝੂਠ { ਵਾਪਸ 0; } " * 256
                           + "ਨਹੀਂਤਾਂ { ਵਾਪਸ 42; }"),
        "unsafe-257": M % ("ਅਸੁਰੱਖਿਅਤ { " * 257 + "ਵਾਪਸ 42;"
                           + " }" * 257),
        "call-chain-257": _id + M % f"ਵਾਪਸ ਪਛਾਣ({_chain(257)});",
        "eq-258": M % ("ਜੇ " + "==".join(["ਸੱਚ"] * 258)
                       + " { ਵਾਪਸ 42; } ਵਾਪਸ 0;"),
    }
    height_reject = {k for k in height_cases
                     if k.rsplit("-", 1)[1] in
                     ("258", "257", "129", "256")
                     and k not in ("chain-257", "and-257",
                                   "paren-256", "unary-256",
                                   "call-256", "ifblock-256",
                                   "unsafe-256", "call-chain-256")}
    def _synth_height_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-height_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"height/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"height/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"height/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"height/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in height_reject:
                mismatches.append(f"height/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_height_cases, height_cases.items()))

    # E162 synthetic resource cap: stage0 artificial cap
    # nahi (struct/enum 256, variant 256 representation),
    # emitter cap vadhae field/variant 32->256, param
    # 64->256, function/storage 1024->2048, local
    # 4096->8192. Use samet case (construct/match/call).
    def _cap_fns(n):
        return ("".join(f"ਕੰਮ f{i}() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ {i % 100}; }}\n"
                        for i in range(n))
                + M % f"ਵਾਪਸ f{n - 1}() - {(n - 1) % 100} + 42;")
    cap_cases = {
        "fn-1500": _cap_fns(1500),
        "storage-1500": ("".join(
            f"ਅਸੁਰੱਖਿਅਤ ਬਦਲ g{i}: [ਪੂਰਨ੩੨; 1];\n" for i in range(1500))
            + M % "ਅਸੁਰੱਖਿਅਤ { g1499[0] = 42; ਵਾਪਸ g1499[0]; }"),
        "local-5000": M % ("".join(f"ਰੱਖ v{i} = {i % 100}; "
                                   for i in range(5000))
                           + "ਵਾਪਸ v4999 - 99 + 42;"),
        "param-200": ("ਕੰਮ g(" + ", ".join(
            f"p{i}: ਪੂਰਨ੩੨" for i in range(200))
            + ") -> ਪੂਰਨ੩੨ { ਵਾਪਸ p199; }\n"
            + M % ("ਵਾਪਸ g(" + ", ".join(["1"] * 199) + ", 42);")),
        "field-200": ("ਬਣਤਰ ਬ { " + ", ".join(
            f"f{i}: ਪੂਰਨ੩੨" for i in range(200)) + " }\n"
            + M % ("ਰੱਖ s = ਬ { " + ", ".join(
                f"f{i}: {i % 100}" for i in range(200))
                + " }; ਵਾਪਸ s.f199 - 99 + 42;")),
        "variant-200": ("ਚੋਣ ਚ { " + ", ".join(
            f"ਵ{i}" for i in range(200)) + " }\n"
            + M % ("ਰੱਖ a = ਚ::ਵ199; ਮਿਲਾਨ a { " + " ".join(
                f"ਵ{i} => {{ ਵਾਪਸ {42 if i == 199 else 0}; }}"
                for i in range(200)) + " }")),
        "variant-257": ("ਚੋਣ ਚ { " + ", ".join(
            f"ਵ{i}" for i in range(257)) + " }\n" + M % "ਵਾਪਸ 42;"),
        "struct-257": ("".join(f"ਬਣਤਰ ਬ{i} {{ x: ਪੂਰਨ੩੨ }}\n"
                               for i in range(257)) + M % "ਵਾਪਸ 42;"),
        "enum-257": ("".join(f"ਚੋਣ ਚ{i} {{ ਕ{i}, ਖ{i} }}\n"
                             for i in range(257)) + M % "ਵਾਪਸ 42;"),
    }
    cap_reject = {"variant-257", "struct-257", "enum-257"}
    def _synth_cap_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-cap_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"cap/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"cap/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"cap/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"cap/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in cap_reject:
                mismatches.append(f"cap/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_cap_cases, cap_cases.items()))

    # E164 synthetic generic cap: template 512,
    # type-param 64, instantiation 1024, depth 63/64,
    # recursive grow dono-reject, struct-inst 16
    # (stage0 17+ te panic, known-gap sach upar).
    def _gencap_fns(n, calls):
        return ("".join(
            f"ਕੰਮ g{i}<T>(x: T) -> T {{ ਵਾਪਸ x; }}\n"
            for i in range(n))
            + M % ("ਬਦਲ a = 0; " + "".join(
                f"a = g{i}<ਪੂਰਨ੩੨>(a); " for i in range(calls))
                + "ਵਾਪਸ a + 42;"))
    def _gencap_tparam(n, struct=False):
        tps = ", ".join(f"T{i}" for i in range(n))
        targs = ", ".join(["ਪੂਰਨ੩੨"] * n)
        if struct:
            return (f"ਬਣਤਰ ਬ<{tps}> {{ v: T0 }}\n"
                    + M % (f"ਰੱਖ s = ਬ<{targs}> {{ v: 42 }}; "
                           "ਵਾਪਸ s.v;"))
        return (f"ਕੰਮ f<{tps}>(x: T0) -> T0 {{ ਵਾਪਸ x; }}\n"
                + M % f"ਵਾਪਸ f<{targs}>(42);")
    def _gencap_inst(n):
        body = "ਬਦਲ a = 0; ਬਦਲ b: ਪੂਰਨ੬੪ = 0; "
        for i in range(n):
            body += (f"a = g{i}<ਪੂਰਨ੩੨>(a); "
                     f"b = g{i}<ਪੂਰਨ੬੪>(b); ")
        return ("".join(
            f"ਕੰਮ g{i}<T>(x: T) -> T {{ ਵਾਪਸ x; }}\n"
            for i in range(n)) + M % (body + "ਵਾਪਸ a + 42;"))
    def _gencap_chain(n):
        return ("".join(
            f"ਕੰਮ g{i}<T>(x: T) -> T "
            f"{{ ਵਾਪਸ g{i + 1}<T>(x); }}\n" for i in range(n))
            + f"ਕੰਮ g{n}<T>(x: T) -> T {{ ਵਾਪਸ x; }}\n"
            + M % "ਵਾਪਸ g0<ਪੂਰਨ੩੨>(42);")
    _scalars = ["ਪੂਰਨ੮", "ਪੂਰਨ੧੬", "ਪੂਰਨ੩੨", "ਪੂਰਨ੬੪",
                "ਕੁਦਰਤੀ੮", "ਕੁਦਰਤੀ੧੬", "ਕੁਦਰਤੀ੩੨",
                "ਕੁਦਰਤੀ੬੪", "ਦਸ਼ਮਲਵ੩੨", "ਦਸ਼ਮਲਵ੬੪",
                "ਤਰਕ", "ਅੱਖਰ"]
    _lits = {"ਤਰਕ": "ਸੱਚ", "ਅੱਖਰ": "'a'",
             "ਦਸ਼ਮਲਵ੩੨": "1.5", "ਦਸ਼ਮਲਵ੬੪": "1.5"}
    _combos = [(a, b) for a in _scalars for b in _scalars]
    gencap_cases = {
        "template-200": _gencap_fns(200, 200),
        "tparam-64": _gencap_tparam(64),
        "tparam-struct-32": _gencap_tparam(32, struct=True),
        "inst-600": _gencap_inst(300),
        "chain-63": _gencap_chain(63),
        "chain-64": _gencap_chain(64),
        "struct-inst-16": (
            "ਬਣਤਰ ਜੋੜਾ<T, U> { a: T, b: U }\n" + M % (
                "".join(
                    f"ਰੱਖ p{i} = ਜੋੜਾ<{a}, {b}> "
                    f"{{ a: {_lits.get(a, '1')}, "
                    f"b: {_lits.get(b, '1')} }}; "
                    for i, (a, b) in enumerate(_combos[:16]))
                + "ਵਾਪਸ 42;")),
        "enum-inst-50": (
            "ਚੋਣ ਚੋਣਵਾਂ<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n" + M % (
                "".join(
                    f"ਰੱਖ p{i} = ਚੋਣਵਾਂ<{a}>::ਕੁਝ"
                    f"({_lits.get(a, '1')}); "
                    for i, (a, b) in enumerate(_combos[:50]))
                + "ਵਾਪਸ 42;")),
        "inference-lit-16": (
            "ਕੰਮ f<" + ", ".join(f"T{i}" for i in range(16))
            + ">(" + ", ".join(f"p{i}: T{i}" for i in range(16))
            + ") -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"
            + M % ("ਵਾਪਸ f(" + ", ".join(
                "ਸੱਚ" if i % 2 == 0 else '"x"'
                for i in range(16)) + ");")),
        "rec-grow": (
            "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
            "ਕੰਮ ਵਧਾਓ<T>(x: T) -> ਪੂਰਨ੩੨ "
            "{ ਵਾਪਸ ਵਧਾਓ<ਡੱਬਾ<T>>(ਡੱਬਾ { v: x }); }\n"
            + M % "ਵਾਪਸ ਵਧਾਓ<ਪੂਰਨ੩੨>(42);"),
    }
    gencap_reject = {"chain-64", "rec-grow"}
    def _synth_gencap_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-gencap_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"gencap/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"gencap/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"gencap/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"gencap/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in gencap_reject:
                mismatches.append(f"gencap/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_gencap_cases, gencap_cases.items()))

    # E99 synthetic integer width edge: min/max literal
    # har width, hex/binary, shift boundary, division sign,
    # signed/unsigned compare, checked conversion widen/
    # narrow (overflow trap), runtime overflow trap har
    # width, literal out-of-range dono-reject.
    int_cases = {
        "minmax": M % ("ਰੱਖ a: ਪੂਰਨ੮ = -128; ਜੇ a + 127 != -1 { ਵਾਪਸ 1; } "
                       "ਰੱਖ b: ਪੂਰਨ੧੬ = -32768; ਜੇ b + 32767 != -1 { ਵਾਪਸ 2; } "
                       "ਰੱਖ c: ਪੂਰਨ੩੨ = -2147483648; ਜੇ c + 2147483647 != -1 { ਵਾਪਸ 3; } "
                       "ਰੱਖ d: ਪੂਰਨ੬੪ = -9223372036854775808; "
                       "ਜੇ d + 9223372036854775807 != -1 { ਵਾਪਸ 4; } "
                       "ਰੱਖ e: ਕੁਦਰਤੀ੮ = 255; ਜੇ e - 255 != 0 { ਵਾਪਸ 5; } "
                       "ਰੱਖ f: ਕੁਦਰਤੀ੧੬ = 65535; ਜੇ f - 65535 != 0 { ਵਾਪਸ 6; } "
                       "ਰੱਖ g: ਕੁਦਰਤੀ੩੨ = 4294967295; ਜੇ g - 4294967295 != 0 { ਵਾਪਸ 7; } "
                       "ਰੱਖ h: ਕੁਦਰਤੀ੬੪ = 18446744073709551615; "
                       "ਜੇ h % 10 != 5 { ਵਾਪਸ 8; } "
                       "ਰੱਖ i: ਕੁਦਰਤੀਆਕਾਰ = 18446744073709551615; "
                       "ਜੇ i % 10 != 5 { ਵਾਪਸ 9; } "
                       "ਰੱਖ j: ਪੂਰਨਆਕਾਰ = -9223372036854775808; "
                       "ਜੇ j + 9223372036854775807 != -1 { ਵਾਪਸ 10; } ਵਾਪਸ 42;"),
        "hex-binary": M % ("ਜੇ 0x2A != 42 { ਵਾਪਸ 1; } "
                           "ਜੇ 0b101010 != 42 { ਵਾਪਸ 2; } "
                           "ਰੱਖ a: ਕੁਦਰਤੀ੮ = 0xFF; ਜੇ a != 255 { ਵਾਪਸ 3; } "
                           "ਰੱਖ b: ਪੂਰਨ੬੪ = 0x7FFFFFFFFFFFFFFF; "
                           "ਜੇ b != 9223372036854775807 { ਵਾਪਸ 4; } ਵਾਪਸ 42;"),
        "shift-boundary": M % ("ਰੱਖ a: ਪੂਰਨ੮ = 1; ਜੇ a << 7 != -128 { ਵਾਪਸ 1; } "
                               "ਰੱਖ b: ਕੁਦਰਤੀ੮ = 128; ਜੇ b >> 7 != 1 { ਵਾਪਸ 2; } "
                               "ਰੱਖ c: ਪੂਰਨ੮ = -128; ਜੇ c >> 7 != -1 { ਵਾਪਸ 3; } "
                               "ਜੇ 1 << 30 != 1073741824 { ਵਾਪਸ 4; } "
                               "ਰੱਖ d: ਪੂਰਨ੬੪ = 1; ਜੇ d << 62 != 4611686018427387904 { ਵਾਪਸ 5; } "
                               "ਰੱਖ e: ਕੁਦਰਤੀ੬੪ = 1; ਜੇ e << 63 == 0 { ਵਾਪਸ 6; } ਵਾਪਸ 42;"),
        "div-sign": M % ("ਜੇ -7 / 2 != -3 { ਵਾਪਸ 1; } ਜੇ -7 % 2 != -1 { ਵਾਪਸ 2; } "
                         "ਜੇ 7 / -2 != -3 { ਵਾਪਸ 3; } ਜੇ 7 % -2 != 1 { ਵਾਪਸ 4; } "
                         "ਰੱਖ a: ਕੁਦਰਤੀ੩੨ = 4294967295; ਜੇ a / 2 != 2147483647 { ਵਾਪਸ 5; } "
                         "ਜੇ a % 2 != 1 { ਵਾਪਸ 6; } ਵਾਪਸ 42;"),
        "compare-sign": M % ("ਰੱਖ a: ਕੁਦਰਤੀ੮ = 255; ਰੱਖ b: ਕੁਦਰਤੀ੮ = 1; "
                             "ਜੇ !(a > b) { ਵਾਪਸ 1; } "
                             "ਰੱਖ c: ਪੂਰਨ੮ = -1; ਰੱਖ d: ਪੂਰਨ੮ = 1; "
                             "ਜੇ !(c < d) { ਵਾਪਸ 2; } "
                             "ਰੱਖ e: ਕੁਦਰਤੀ੬੪ = 18446744073709551615; "
                             "ਰੱਖ f: ਕੁਦਰਤੀ੬੪ = 9223372036854775807; "
                             "ਜੇ !(e > f) { ਵਾਪਸ 3; } "
                             "ਰੱਖ g: ਪੂਰਨ੬੪ = -9223372036854775808; "
                             "ਜੇ !(g < 0) { ਵਾਪਸ 4; } ਵਾਪਸ 42;"),
        "convert-widen": M % ("ਰੱਖ a: ਪੂਰਨ੮ = -42; ਰੱਖ b: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(a); "
                              "ਜੇ b != -42 { ਵਾਪਸ 1; } "
                              "ਰੱਖ c: ਕੁਦਰਤੀ੮ = 255; ਰੱਖ d: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(c); "
                              "ਜੇ d != 255 { ਵਾਪਸ 2; } "
                              "ਰੱਖ e: ਪੂਰਨ੩੨ = 42; ਰੱਖ f: ਕੁਦਰਤੀ੬੪ = ਜਾਂਚਬਦਲੀ(e); "
                              "ਜੇ f != 42 { ਵਾਪਸ 3; } ਵਾਪਸ 42;"),
        "convert-narrow-ok": M % ("ਰੱਖ a: ਪੂਰਨ੬੪ = 127; ਰੱਖ b: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(a); "
                                  "ਜੇ b != 127 { ਵਾਪਸ 1; } "
                                  "ਰੱਖ c: ਪੂਰਨ੬੪ = -128; ਰੱਖ d: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(c); "
                                  "ਜੇ d != -128 { ਵਾਪਸ 2; } ਵਾਪਸ 42;"),
        "convert-narrow-trap": M % ("ਰੱਖ a: ਪੂਰਨ੬੪ = 1000; "
                                    "ਰੱਖ b: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(a); ਵਾਪਸ 42;"),
        "convert-sign-trap": M % ("ਰੱਖ a: ਕੁਦਰਤੀ੬੪ = 18446744073709551615; "
                                  "ਰੱਖ b: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(a); ਵਾਪਸ 42;"),
        "convert-neg-unsigned-trap": M % ("ਰੱਖ a: ਪੂਰਨ੩੨ = -1; "
                                          "ਰੱਖ b: ਕੁਦਰਤੀ੩੨ = ਜਾਂਚਬਦਲੀ(a); ਵਾਪਸ 42;"),
        "overflow-i8": M % ("ਰੱਖ a: ਪੂਰਨ੮ = 127; ਰੱਖ n: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(ਦਲੀਲਗਿਣਤੀ()); ਰੱਖ b = a + n; ਵਾਪਸ 42;"),
        "overflow-u8": M % ("ਰੱਖ a: ਕੁਦਰਤੀ੮ = 255; ਰੱਖ n: ਕੁਦਰਤੀ੮ = ਜਾਂਚਬਦਲੀ(ਦਲੀਲਗਿਣਤੀ()); ਰੱਖ b = a + n; ਵਾਪਸ 42;"),
        "overflow-i64": M % ("ਰੱਖ a: ਪੂਰਨ੬੪ = 9223372036854775807; "
                             "ਰੱਖ n: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(ਦਲੀਲਗਿਣਤੀ()); ਰੱਖ b = a + n; ਵਾਪਸ 42;"),
        "overflow-u64": M % ("ਰੱਖ a: ਕੁਦਰਤੀ੬੪ = 18446744073709551615; "
                             "ਰੱਖ n: ਕੁਦਰਤੀ੬੪ = ਜਾਂਚਬਦਲੀ(ਦਲੀਲਗਿਣਤੀ()); ਰੱਖ b = a + n; ਵਾਪਸ 42;"),
        "underflow-u8": M % ("ਰੱਖ a: ਕੁਦਰਤੀ੮ = 0; ਰੱਖ n: ਕੁਦਰਤੀ੮ = ਜਾਂਚਬਦਲੀ(ਦਲੀਲਗਿਣਤੀ()); ਰੱਖ b = a - n; ਵਾਪਸ 42;"),
        "mul-overflow-i16": M % ("ਰੱਖ a: ਪੂਰਨ੧੬ = 30000; ਰੱਖ b = a * 2; ਵਾਪਸ 42;"),
        "minmax-minmax": M % ("ਰੱਖ a: ਪੂਰਨ੮ = -128; ਜੇ ਘੱਟੋਘੱਟ(a, 0) != -128 { ਵਾਪਸ 1; } "
                              "ਰੱਖ b: ਕੁਦਰਤੀ੮ = 255; ਜੇ ਵੱਧੋਵੱਧ(b, 0) != 255 { ਵਾਪਸ 2; } "
                              "ਵਾਪਸ 42;"),
        "literal-i8-over": M % "ਰੱਖ a: ਪੂਰਨ੮ = 128; ਵਾਪਸ 42;",
        "literal-u8-neg": M % "ਰੱਖ a: ਕੁਦਰਤੀ੮ = -1; ਵਾਪਸ 42;",
        "literal-i32-over": M % "ਰੱਖ a: ਪੂਰਨ੩੨ = 2147483648; ਵਾਪਸ 42;",
        "literal-u64-over": M % "ਰੱਖ a: ਕੁਦਰਤੀ੬੪ = 18446744073709551616; ਵਾਪਸ 42;",
        "literal-hex-over": M % "ਰੱਖ a: ਕੁਦਰਤੀ੮ = 0x100; ਵਾਪਸ 42;",
        "hex-invalid": M % "ਵਾਪਸ 0xG;",
        "binary-invalid": M % "ਵਾਪਸ 0b2;",
        "hex-empty": M % "ਵਾਪਸ 0x;",
        "hex-upper-prefix": M % "ਵਾਪਸ 0X2A;",
        "mixed-width-add": M % ("ਰੱਖ a: ਪੂਰਨ੮ = 1; ਰੱਖ b: ਪੂਰਨ੬੪ = 41; "
                                "ਜੇ a + b != 42 { ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
        # E124 literal operand: chhota literal def nahi,
        # sidha immediate (stage0 mirror); wadda i64 def
        # barkarar. Width/negative/hex/char/fold/call/store.
        "literal-operand": (
            "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
            "{ ਵਾਪਸ a + b; }\n" + M % (
            "ਰੱਖ a: ਪੂਰਨ੮ = -128; ਰੱਖ b: ਕੁਦਰਤੀ੮ = 255; "
            "ਰੱਖ c: ਪੂਰਨ੬੪ = 9223372036854775807; "
            "ਰੱਖ d = 0x2A; ਰੱਖ e = 0b101010; "
            "ਰੱਖ f: ਅੱਖਰ = 'ਅ'; ਬਦਲ g = 0; g = 40; "
            "ਜੇ ਜੋੜ(20, 22) != 42 { ਵਾਪਸ 1; } "
            "ਜੇ a != -128 { ਵਾਪਸ 2; } ਜੇ b != 255 { ਵਾਪਸ 3; } "
            "ਜੇ c - 9223372036854775807 != 0 { ਵਾਪਸ 4; } "
            "ਜੇ d != 42 { ਵਾਪਸ 5; } ਜੇ e != 42 { ਵਾਪਸ 6; } "
            "ਜੇ f != 'ਅ' { ਵਾਪਸ 7; } ਜੇ g + 2 != 42 { ਵਾਪਸ 8; } "
            "ਜੇ 6 * 7 != 42 { ਵਾਪਸ 9; } ਵਾਪਸ 42;")),
        "literal-fold-div": M % (
            "ਜੇ 100 / 7 != 14 { ਵਾਪਸ 1; } "
            "ਜੇ 100 % 7 != 2 { ਵਾਪਸ 2; } ਵਾਪਸ 42;"),
    }
    int_reject = {"literal-i8-over", "literal-u8-neg",
                  "literal-i32-over", "literal-u64-over",
                  "literal-hex-over", "mixed-width-add",
                  "hex-invalid", "binary-invalid", "hex-empty",
                  "hex-upper-prefix"}
    def _synth_int_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-int_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"int/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"int/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"int/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"int/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in int_reject:
                mismatches.append(f"int/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_int_cases, int_cases.items()))

    # E100 synthetic struct/enum/match edge: field order,
    # copy/mutation, param/return, generic struct/enum,
    # field/payload scalar types, nested match; nested/
    # empty struct, mixed/struct payload, enum-in-struct,
    # wildcard/guard, struct/enum compare, missing/unknown/
    # dup field, nonexhaustive/dup arm, unknown variant,
    # payload type/arity, immutable field, text/ptr field,
    # recursive struct, nested same-var binding dono-reject.
    S = "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n"
    E = "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n"
    se_cases = {
        "field-order": S + M % "ਰੱਖ p = ਬਿੰਦੂ { y: 2, x: 40 }; ਵਾਪਸ p.x + p.y;",
        "copy-mutation": S + M % ("ਬਦਲ p = ਬਿੰਦੂ { x: 40, y: 2 }; ਬਦਲ q = p; "
                                  "q.x = 1; ਵਾਪਸ p.x + p.y;"),
        "param-return": S + "ਕੰਮ ਵਧਾਓ(p: ਬਿੰਦੂ) -> ਬਿੰਦੂ { ਵਾਪਸ ਬਿੰਦੂ { x: p.x + 2, y: p.y }; }\n"
                        + M % "ਰੱਖ p = ਵਧਾਓ(ਬਿੰਦੂ { x: 40, y: 0 }); ਵਾਪਸ p.x;",
        "enum-copy": E + M % ("ਬਦਲ a = ਨਤੀਜਾ::ਸਫਲ(40); ਬਦਲ b = a; "
                              "b = ਨਤੀਜਾ::ਸਫਲ(2); ਮਿਲਾਨ a { ਸਫਲ(x) => { ਵਾਪਸ x + 2; } "
                              "ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "generic-struct": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
                          + M % "ਰੱਖ d = ਡੱਬਾ<ਪੂਰਨ੩੨> { v: 42 }; ਵਾਪਸ d.v;",
        "generic-enum": "ਚੋਣ ਚੋਣਵਾਂ2<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n"
                        + M % ("ਮਿਲਾਨ ਚੋਣਵਾਂ2<ਪੂਰਨ੩੨>::ਕੁਝ(42) { ਕੁਝ(x) => { ਵਾਪਸ x; } "
                               "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "field-i64": "ਬਣਤਰ ਬ { a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੩੨ }\n"
                     + M % "ਰੱਖ p = ਬ { a: 40, b: 2 }; ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p.a) + p.b;",
        "field-float": "ਬਣਤਰ ਬ { a: ਦਸ਼ਮਲਵ੬੪, b: ਪੂਰਨ੩੨ }\n"
                       + M % "ਰੱਖ p = ਬ { a: 1.5, b: 42 }; ਜੇ p.a > 1.0 { ਵਾਪਸ p.b; } ਵਾਪਸ 1;",
        "field-bool": "ਬਣਤਰ ਬ { a: ਤਰਕ, b: ਪੂਰਨ੩੨ }\n"
                      + M % "ਰੱਖ p = ਬ { a: ਸੱਚ, b: 42 }; ਜੇ p.a { ਵਾਪਸ p.b; } ਵਾਪਸ 1;",
        "payload-i64": "ਚੋਣ ਬ { ਕ(ਪੂਰਨ੬੪), ਖ }\n"
                       + M % "ਮਿਲਾਨ ਬ::ਕ(42) { ਕ(x) => { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x); } ਖ => { ਵਾਪਸ 0; } }",
        "payload-float": "ਚੋਣ ਬ { ਕ(ਦਸ਼ਮਲਵ੬੪), ਖ }\n"
                         + M % ("ਮਿਲਾਨ ਬ::ਕ(1.5) { ਕ(x) => { ਜੇ x > 1.0 { ਵਾਪਸ 42; } ਵਾਪਸ 1; } "
                                "ਖ => { ਵਾਪਸ 0; } }"),
        "payload-bool": "ਚੋਣ ਬ { ਕ(ਤਰਕ), ਖ }\n"
                        + M % "ਮਿਲਾਨ ਬ::ਕ(ਸੱਚ) { ਕ(x) => { ਜੇ x { ਵਾਪਸ 42; } ਵਾਪਸ 1; } ਖ => { ਵਾਪਸ 0; } }",
        "match-nested": E + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { ਸਫਲ(x) => { "
                                 "ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(2) { ਸਫਲ(y) => { ਵਾਪਸ x + y; } "
                                 "ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } } } "
                                 "ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "match-nested-assign": E + M % ("ਬਦਲ ਕੁੱਲ = 0; ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { "
                                        "ਸਫਲ(x) => { ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(2) { "
                                        "ਸਫਲ(y) => { ਕੁੱਲ = x + y; } ਅਸਫਲ(e) => { ਕੁੱਲ = e; } "
                                        "ਕੁਝਨਹੀਂ => { ਕੁੱਲ = 0; } } } ਅਸਫਲ(e) => { ਕੁੱਲ = e; } "
                                        "ਕੁਝਨਹੀਂ => { ਕੁੱਲ = 0; } } ਵਾਪਸ ਕੁੱਲ;"),
        "unit-enum": "ਚੋਣ ਸੂਚੀ { ਸਿਰ(ਪੂਰਨ੩੨), ਅੰਤ }\n"
                     + M % "ਮਿਲਾਨ ਸੂਚੀ::ਸਿਰ(42) { ਸਿਰ(x) => { ਵਾਪਸ x; } ਅੰਤ => { ਵਾਪਸ 0; } }",
        "nested-struct": "ਬਣਤਰ ਅੰਦਰ { v: ਪੂਰਨ੩੨ }\nਬਣਤਰ ਬਾਹਰ { a: ਅੰਦਰ, b: ਪੂਰਨ੩੨ }\n"
                         + M % "ਰੱਖ o = ਬਾਹਰ { a: ਅੰਦਰ { v: 40 }, b: 2 }; ਵਾਪਸ o.a.v + o.b;",
        "empty-struct": "ਬਣਤਰ ਖਾਲੀ { }\n" + M % "ਰੱਖ e = ਖਾਲੀ { }; ਵਾਪਸ 42;",
        "mixed-payload": "ਚੋਣ ਮਿਸ਼ਰਤ { ਸੰਖਿਆ(ਪੂਰਨ੩੨), ਲਿਖਤਵਾਲਾ(ਲਿਖਤ), ਖਾਲੀ }\n"
                         + M % "ਵਾਪਸ 42;",
        "struct-payload": S + "ਚੋਣ ਡੱਬਾ { ਬਿੰਦੂਵਾਲਾ(ਬਿੰਦੂ), ਖਾਲੀ }\n" + M % "ਵਾਪਸ 42;",
        "enum-in-struct": E + "ਬਣਤਰ ਧਾਰਕ { r: ਨਤੀਜਾ, n: ਪੂਰਨ੩੨ }\n" + M % "ਵਾਪਸ 42;",
        "match-wildcard": E + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਅਸਫਲ(7) { ਸਫਲ(x) => { ਵਾਪਸ x; } "
                                   "_ => { ਵਾਪਸ 42; } }"),
        "match-guard": E + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { ਸਫਲ(x) ਜੇ x > 100 => { ਵਾਪਸ 1; } "
                                "ਸਫਲ(x) => { ਵਾਪਸ x + 2; } ਅਸਫਲ(e) => { ਵਾਪਸ e; } "
                                "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "struct-compare": S + M % ("ਰੱਖ p = ਬਿੰਦੂ { x: 40, y: 2 }; "
                                   "ਰੱਖ q = ਬਿੰਦੂ { x: 40, y: 2 }; "
                                   "ਜੇ p == q { ਵਾਪਸ 42; } ਵਾਪਸ 1;"),
        "enum-compare": E + M % ("ਜੇ ਨਤੀਜਾ::ਸਫਲ(42) != ਨਤੀਜਾ::ਕੁਝਨਹੀਂ "
                                 "{ ਵਾਪਸ 42; } ਵਾਪਸ 1;"),
        "missing-field": S + M % "ਰੱਖ p = ਬਿੰਦੂ { x: 40 }; ਵਾਪਸ p.x;",
        "unknown-field": S + M % "ਰੱਖ p = ਬਿੰਦੂ { x: 40, y: 2 }; ਵਾਪਸ p.z;",
        "dup-field": S + M % "ਰੱਖ p = ਬਿੰਦੂ { x: 40, x: 2, y: 0 }; ਵਾਪਸ p.x;",
        "field-type": S + M % 'ਰੱਖ p = ਬਿੰਦੂ { x: "a", y: 2 }; ਵਾਪਸ p.y;',
        "nonexhaustive": E + M % "ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(42) { ਸਫਲ(x) => { ਵਾਪਸ x; } }",
        "dup-arm": E + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(42) { ਸਫਲ(x) => { ਵਾਪਸ x; } "
                            "ਸਫਲ(y) => { ਵਾਪਸ y; } ਅਸਫਲ(e) => { ਵਾਪਸ e; } "
                            "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "unknown-variant": E + M % "ਰੱਖ r = ਨਤੀਜਾ::ਅਣਜਾਣ(42); ਵਾਪਸ 42;",
        "payload-type": E + M % 'ਰੱਖ r = ਨਤੀਜਾ::ਸਫਲ("a"); ਵਾਪਸ 42;',
        "payload-arity": E + M % "ਰੱਖ r = ਨਤੀਜਾ::ਸਫਲ(1, 2); ਵਾਪਸ 42;",
        "unit-payload": E + M % "ਰੱਖ r = ਨਤੀਜਾ::ਕੁਝਨਹੀਂ(42); ਵਾਪਸ 42;",
        "immutable-field": S + M % "ਰੱਖ p = ਬਿੰਦੂ { x: 40, y: 2 }; p.x = 1; ਵਾਪਸ p.x;",
        "field-text": "ਬਣਤਰ ਬ { a: ਲਿਖਤ, b: ਪੂਰਨ੩੨ }\n"
                      + M % 'ਰੱਖ p = ਬ { a: "x", b: 42 }; ਵਾਪਸ p.b;',
        "field-ptr": "ਬਣਤਰ ਬ { p: *ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨ }\n" + M % "ਵਾਪਸ 42;",
        "recursive-struct": "ਬਣਤਰ ਗੰਢ { ਅਗਲਾ: ਗੰਢ, v: ਪੂਰਨ੩੨ }\n" + M % "ਵਾਪਸ 42;",
        "match-same-var": E + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { ਸਫਲ(x) => { "
                                   "ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(2) { ਸਫਲ(x) => { ਵਾਪਸ x + 40; } "
                                   "ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } } } "
                                   "ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
    }
    se_reject = {"empty-struct", "mixed-payload",
                 "struct-payload", "enum-in-struct", "match-wildcard",
                 "match-guard", "struct-compare", "enum-compare",
                 "missing-field", "unknown-field", "dup-field",
                 "field-type", "nonexhaustive", "dup-arm",
                 "unknown-variant", "payload-type", "payload-arity",
                 "unit-payload", "immutable-field", "field-text",
                 "field-ptr", "recursive-struct", "match-same-var"}
    def _synth_se_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-se_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"struct-enum/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"struct-enum/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"struct-enum/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"struct-enum/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in se_reject:
                mismatches.append(f"struct-enum/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_se_cases, se_cases.items()))


    # E101 synthetic array/storage edge: storage basic/
    # zero-init/wadda, OOB trap, index side-effect order,
    # loop sum; non-i32 element, nested/empty/init, local
    # array, length storage, array param, shadow dono-reject.
    G = "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 4];\n"
    ar_cases = {
        "storage-basic": G + M % "ਖ[0]=40; ਖ[3]=2; ਵਾਪਸ ਖ[0]+ਖ[3];",
        "storage-zero-init": G + M % "ਵਾਪਸ ਖ[0]+ਖ[1]+ਖ[2]+ਖ[3]+42;",
        "storage-big": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 10000];\n"
                       + M % "ਖ[9999]=42; ਵਾਪਸ ਖ[9999];",
        "oob-const-read": G + M % "ਵਾਪਸ ਖ[4];",
        "oob-neg-read": G + M % "ਵਾਪਸ ਖ[-1];",
        "oob-const-write": G + M % "ਖ[4]=42; ਵਾਪਸ 42;",
        "index-side-effect": G + "ਕੰਮ ਅਗਲਾ() -> ਪੂਰਨ੩੨ { ਖ[0]=ਖ[0]+1; ਵਾਪਸ ਖ[0]; }\n"
                             + M % "ਖ[1]=10; ਖ[2]=20; ਖ[3]=30; ਵਾਪਸ ਖ[ਅਗਲਾ()]+ਖ[ਅਗਲਾ()]+12;",
        "store-order": G + "ਕੰਮ ਅਗਲਾ() -> ਪੂਰਨ੩੨ { ਖ[0]=ਖ[0]+1; ਵਾਪਸ ਖ[0]; }\n"
                       + M % "ਖ[ਅਗਲਾ()]=ਅਗਲਾ(); ਜੇ ਖ[1]==2 { ਵਾਪਸ 42; } ਵਾਪਸ ਖ[1];",
        "loop-sum": G + M % ("ਬਦਲ i=0; ਬਦਲ ਕੁੱਲ=0; ਜਦਤੱਕ i<4 { ਖ[i]=i+10; i=i+1; } "
                             "i=0; ਜਦਤੱਕ i<4 { ਕੁੱਲ=ਕੁੱਲ+ਖ[i]; i=i+1; } ਵਾਪਸ ਕੁੱਲ-4;"),
        "length-text": M % "ਵਾਪਸ ਲੰਬਾਈ(\"ਪੰਜਾਬੀ\")+30;",
        "storage-i64": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੬੪; 2];\n" + M % "ਵਾਪਸ 42;",
        "storage-u8": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਕੁਦਰਤੀ੮; 2];\n" + M % "ਵਾਪਸ 42;",
        "storage-float": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਦਸ਼ਮਲਵ੬੪; 2];\n" + M % "ਵਾਪਸ 42;",
        "storage-bool": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਤਰਕ; 2];\n" + M % "ਵਾਪਸ 42;",
        "storage-text": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਲਿਖਤ; 2];\n" + M % "ਵਾਪਸ 42;",
        "storage-nested": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [[ਪੂਰਨ੩੨; 2]; 2];\n" + M % "ਵਾਪਸ 42;",
        "storage-empty": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 0];\n" + M % "ਵਾਪਸ 42;",
        "storage-init": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 2] = [40, 2];\n"
                        + M % "ਵਾਪਸ ਖ[0]+ਖ[1];",
        "local-array": M % "ਰੱਖ a = [40, 2]; ਵਾਪਸ a[0]+a[1];",
        "local-array-type": M % "ਰੱਖ a: [ਪੂਰਨ੩੨; 2] = [40, 2]; ਵਾਪਸ a[0]+a[1];",
        "length-storage": G + M % "ਵਾਪਸ ਲੰਬਾਈ(ਖ)+38;",
        "array-param": "ਕੰਮ ਪਹਿਲਾ(a: [ਪੂਰਨ੩੨; 2]) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a[0]; }\n"
                       + M % "ਵਾਪਸ 42;",
        "storage-no-unsafe": "ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 4];\n" + M % "ਵਾਪਸ 42;",
        "storage-immutable": "ਅਸੁਰੱਖਿਅਤ ਰੱਖ ਖ: [ਪੂਰਨ੩੨; 4];\n" + M % "ਵਾਪਸ 42;",
        "index-float": G + M % "ਵਾਪਸ ਖ[1.0];",
        "index-text": G + M % 'ਵਾਪਸ ਖ["a"];',
        "index-bool": G + M % "ਵਾਪਸ ਖ[ਸੱਚ];",
        "index-i64": G + M % "ਰੱਖ i: ਪੂਰਨ੬੪ = 3; ਖ[3]=42; ਵਾਪਸ ਖ[i];",
        "storage-assign-whole": G + M % "ਖ = ਖ; ਵਾਪਸ 42;",
        "storage-compare": G + M % "ਜੇ ਖ == ਖ { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
        "dup-storage": G + G + M % "ਵਾਪਸ 42;",
        "shadow-local": G + M % "ਰੱਖ ਖ = 42; ਵਾਪਸ ਖ;",
        "shadow-param": G + "ਕੰਮ f(ਖ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਖ; }\n"
                        + M % "ਵਾਪਸ f(42);",
        "shadow-binding": G + "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n"
                          + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(42) { ਸਫਲ(ਖ) => { ਵਾਪਸ ਖ; } "
                                 "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "compound-assign": G + M % "ਖ[0]=40; ਖ[0]+=2; ਵਾਪਸ ਖ[0];",
    }
    ar_reject = {"storage-i64", "storage-u8", "storage-float",
                 "storage-bool", "storage-text", "storage-nested",
                 "storage-empty", "storage-init", "local-array",
                 "local-array-type", "length-storage", "array-param",
                 "storage-no-unsafe", "storage-immutable",
                 "index-float", "index-text", "index-bool",
                 "index-i64", "storage-assign-whole",
                 "storage-compare", "dup-storage", "shadow-local",
                 "shadow-param", "shadow-binding", "compound-assign"}
    def _synth_ar_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-ar_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"array/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"array/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"array/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"array/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in ar_reject:
                mismatches.append(f"array/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_ar_cases, ar_cases.items()))

    # E102 synthetic control-flow edge: nested break/continue,
    # return loop vicho, else-if chain, short-circuit side
    # effect, !/&&/|| precedence, recursion deep/mutual,
    # musttail, loop shadow/mutation, condition call.
    S = "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 4];\n"
    cf_cases = {
        "nested-break-continue": M % (
            "ਬਦਲ ਕੁੱਲ=0; ਬਦਲ i=0; ਜਦਤੱਕ i<5 { i=i+1; "
            "ਜੇ i==2 { ਜਾਰੀ; } ਬਦਲ j=0; ਜਦਤੱਕ j<5 { j=j+1; "
            "ਜੇ j==2 { ਜਾਰੀ; } ਜੇ j==4 { ਰੋਕ; } ਕੁੱਲ=ਕੁੱਲ+1; } } "
            "ਵਾਪਸ ਕੁੱਲ+30;"),
        "break-outer-flag": M % (
            "ਬਦਲ i=0; ਬਦਲ ਕੁੱਲ=0; ਜਦਤੱਕ i<10 { i=i+1; ਬਦਲ j=0; "
            "ਜਦਤੱਕ j<10 { j=j+1; ਜੇ i*j==6 { ਕੁੱਲ=42; ਰੋਕ; } } "
            "ਜੇ ਕੁੱਲ==42 { ਰੋਕ; } } ਵਾਪਸ ਕੁੱਲ;"),
        "return-nested-loop": M % (
            "ਬਦਲ i=0; ਜਦਤੱਕ i<10 { i=i+1; ਬਦਲ j=0; "
            "ਜਦਤੱਕ j<10 { j=j+1; ਜੇ i+j==7 { ਵਾਪਸ 42; } } } "
            "ਵਾਪਸ 1;"),
        "else-if-chain": M % (
            "ਬਦਲ x=3; ਜੇ x==1 { ਵਾਪਸ 1; } ਨਹੀਂਤਾਂ ਜੇ x==2 { ਵਾਪਸ 2; } "
            "ਨਹੀਂਤਾਂ ਜੇ x==3 { ਵਾਪਸ 42; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 4; }"),
        "else-if-none": M % (
            "ਬਦਲ x=9; ਜੇ x==1 { ਵਾਪਸ 1; } ਨਹੀਂਤਾਂ ਜੇ x==2 { ਵਾਪਸ 2; } "
            "ਨਹੀਂਤਾਂ { ਵਾਪਸ 42; }"),
        "short-circuit-and": S
            + "ਕੰਮ ਵਧਾਓ() -> ਤਰਕ { ਖ[0]=ਖ[0]+1; ਵਾਪਸ ਸੱਚ; }\n"
            + M % ("ਜੇ ਝੂਠ && ਵਧਾਓ() { ਵਾਪਸ 1; } "
                   "ਜੇ ਖ[0]!=0 { ਵਾਪਸ 2; } ਵਾਪਸ 42;"),
        "short-circuit-or": S
            + "ਕੰਮ ਵਧਾਓ() -> ਤਰਕ { ਖ[0]=ਖ[0]+1; ਵਾਪਸ ਝੂਠ; }\n"
            + M % ("ਜੇ ਸੱਚ || ਵਧਾਓ() { ਵਾਪਸ 42; } ਵਾਪਸ 1;"),
        "short-circuit-order": S
            + "ਕੰਮ ਪਹਿਲਾ() -> ਤਰਕ { ਖ[0]=ਖ[0]*10+1; ਵਾਪਸ ਸੱਚ; }\n"
            + "ਕੰਮ ਦੂਜਾ() -> ਤਰਕ { ਖ[0]=ਖ[0]*10+2; ਵਾਪਸ ਸੱਚ; }\n"
            + M % ("ਜੇ ਪਹਿਲਾ() && ਦੂਜਾ() { ਜੇ ਖ[0]==12 { ਵਾਪਸ 42; } } "
                   "ਵਾਪਸ 1;"),
        "not-precedence": M % (
            "ਜੇ !ਸੱਚ == ਝੂਠ { ਜੇ !(1==2) { ਵਾਪਸ 42; } } ਵਾਪਸ 1;"),
        "and-or-precedence": M % (
            "ਜੇ ਸੱਚ || ਝੂਠ && ਝੂਠ { "
            "ਜੇ ਝੂਠ && ਸੱਚ || ਸੱਚ { ਵਾਪਸ 42; } } ਵਾਪਸ 1;"),
        "recursion-fib": "ਕੰਮ ਫਿਬ(n: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
            "ਜੇ n<2 { ਵਾਪਸ n; } ਵਾਪਸ ਫਿਬ(n-1)+ਫਿਬ(n-2); }\n"
            + M % "ਜੇ ਫਿਬ(10)==55 { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
        "recursion-deep": "ਕੰਮ ਡੂੰਘਾ(n: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
            "ਜੇ n==0 { ਵਾਪਸ 0; } ਵਾਪਸ ਡੂੰਘਾ(n-1)+1; }\n"
            + M % "ਜੇ ਡੂੰਘਾ(50000)==50000 { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
        "recursion-mutual": "ਕੰਮ ਜੋੜਾ(n: ਪੂਰਨ੩੨) -> ਤਰਕ { "
            "ਜੇ n==0 { ਵਾਪਸ ਸੱਚ; } ਵਾਪਸ ਟਾਂਕ(n-1); }\n"
            "ਕੰਮ ਟਾਂਕ(n: ਪੂਰਨ੩੨) -> ਤਰਕ { "
            "ਜੇ n==0 { ਵਾਪਸ ਝੂਠ; } ਵਾਪਸ ਜੋੜਾ(n-1); }\n"
            + M % "ਜੇ ਜੋੜਾ(100) && ਟਾਂਕ(101) { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
        "musttail-deep": "ਕੰਮ ਗਿਣੋ(n: ਪੂਰਨ੩੨, ਜੋੜ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
            "ਜੇ n==0 { ਵਾਪਸ ਜੋੜ; } ਵਾਪਸ ਗਿਣੋ(n-1, ਜੋੜ+1); }\n"
            + M % "ਜੇ ਗਿਣੋ(2000000, 0)==2000000 { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
        "loop-var-mutation": M % (
            "ਬਦਲ i=0; ਬਦਲ ਕੁੱਲ=0; ਜਦਤੱਕ i<10 { i=i+3; ਕੁੱਲ=ਕੁੱਲ+1; } "
            "ਜੇ i==12 && ਕੁੱਲ==4 { ਵਾਪਸ 42; } ਵਾਪਸ 1;"),
        "loop-shadow-reject": M % (
            "ਬਦਲ x=40; ਬਦਲ i=0; ਜਦਤੱਕ i<1 { ਰੱਖ x=2; i=i+1; "
            "ਜੇ x!=2 { ਵਾਪਸ 1; } } ਵਾਪਸ x+2;"),
        "condition-call": "ਕੰਮ ਤਿਆਰ(n: ਪੂਰਨ੩੨) -> ਤਰਕ { ਵਾਪਸ n>3; }\n"
            + M % "ਜੇ ਤਿਆਰ(4) && !ਤਿਆਰ(2) { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
        "while-false": M % (
            "ਜਦਤੱਕ ਝੂਠ { ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
        "while-true-break": M % (
            "ਬਦਲ i=0; ਜਦਤੱਕ ਸੱਚ { i=i+1; ਜੇ i==42 { ਰੋਕ; } } ਵਾਪਸ i;"),
        "nested-if": M % (
            "ਬਦਲ x=5; ਜੇ x>0 { ਜੇ x>10 { ਵਾਪਸ 1; } ਨਹੀਂਤਾਂ { "
            "ਜੇ x==5 { ਵਾਪਸ 42; } } } ਵਾਪਸ 2;"),
        "bool-var-condition": M % (
            "ਰੱਖ ਝੰਡਾ = 3<5; ਜੇ ਝੰਡਾ { ਵਾਪਸ 42; } ਵਾਪਸ 1;"),
        "continue-last": M % (
            "ਬਦਲ i=0; ਬਦਲ ਕੁੱਲ=0; ਜਦਤੱਕ i<3 { i=i+1; "
            "ਜੇ i==3 { ਜਾਰੀ; } ਕੁੱਲ=ਕੁੱਲ+20; } ਵਾਪਸ ਕੁੱਲ+2;"),
        "break-outside": M % "ਰੋਕ; ਵਾਪਸ 42;",
        "continue-outside": M % "ਜਾਰੀ; ਵਾਪਸ 42;",
        "break-in-if": M % "ਜੇ ਸੱਚ { ਰੋਕ; } ਵਾਪਸ 42;",
        "compare-chain": M % "ਜੇ 1<2<3 { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
        "missing-return-path": M % "ਜੇ ਸੱਚ { ਵਾਪਸ 42; }",
        "return-type-loop": M % (
            "ਜਦਤੱਕ ਸੱਚ { ਵਾਪਸ ਸੱਚ; }"),
        "unreachable-after-return": M % "ਵਾਪਸ 42; ਵਾਪਸ 1;",
        "do-while": M % "ਕਰੋ { ਵਾਪਸ 42; } ਜਦਤੱਕ ਝੂਠ;",
        "for-loop": M % "ਹਰ i ਵਿੱਚ 0..3 { } ਵਾਪਸ 42;",
    }
    cf_reject = {"loop-shadow-reject", "break-outside", "continue-outside",
                 "break-in-if", "compare-chain",
                 "missing-return-path", "return-type-loop",
                 "unreachable-after-return", "do-while",
                 "for-loop"}
    def _synth_cf_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-cf_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"control/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"control/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"control/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"control/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in cf_reject:
                mismatches.append(f"control/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_cf_cases, cf_cases.items()))

    # E103 synthetic generics edge: generic function har
    # type, do type param, nested call, generic recursion,
    # multi-instantiation, generic struct/enum, generic
    # fn struct arg, match+struct; inference, nested
    # generic struct, galat arity/mismatch/unknown/dup
    # type param, bound syntax dono-reject. Nested return
    # call match (stage0 musttail bug main vich fix).
    ID = "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n"
    gen_cases = {
        "fn-i32": ID + M % "ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(42);",
        "fn-i64": ID + M % "ਵਾਪਸ ਜਾਂਚਬਦਲੀ(ਪਛਾਣ<ਪੂਰਨ੬੪>(42));",
        "fn-float": ID + M % ("ਜੇ ਪਛਾਣ<ਦਸ਼ਮਲਵ੬੪>(1.5) > 1.0 "
                              "{ ਵਾਪਸ 42; } ਵਾਪਸ 1;"),
        "fn-bool": ID + M % "ਜੇ ਪਛਾਣ<ਤਰਕ>(ਸੱਚ) { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
        "fn-text": ID + M % 'ਲਿਖੋ(ਪਛਾਣ<ਲਿਖਤ>("ok\\n")); ਵਾਪਸ 42;',
        "fn-two-params": "ਕੰਮ ਪਹਿਲਾ<T, U>(a: T, b: U) -> T "
                         "{ ਵਾਪਸ a; }\n"
                         + M % "ਵਾਪਸ ਪਹਿਲਾ<ਪੂਰਨ੩੨, ਤਰਕ>(42, ਸੱਚ);",
        "fn-two-same": "ਕੰਮ ਜੋੜ<T>(a: T, b: T) -> T "
                       "{ ਵਾਪਸ a + b; }\n"
                       + M % "ਵਾਪਸ ਜੋੜ<ਪੂਰਨ੩੨>(40, 2);",
        "fn-nested-call": ID + M % ("ਰੱਖ x = ਪਛਾਣ<ਪੂਰਨ੩੨>(42); "
                                    "ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(x);"),
        "generic-nested-return-call": ID
            + "ਕੰਮ ਦੋਵਾਰ<T>(ਮੁੱਲ: T) -> T "
              "{ ਵਾਪਸ ਪਛਾਣ<T>(ਪਛਾਣ<T>(ਮੁੱਲ)); }\n"
            + M % "ਵਾਪਸ ਦੋਵਾਰ<ਪੂਰਨ੩੨>(42);",
        "fn-recursion": "ਕੰਮ ਗਿਣੋ<T>(n: ਪੂਰਨ੩੨, ਮੁੱਲ: T) -> T "
                        "{ ਜੇ n == 0 { ਵਾਪਸ ਮੁੱਲ; } "
                        "ਵਾਪਸ ਗਿਣੋ<T>(n - 1, ਮੁੱਲ); }\n"
                        + M % "ਵਾਪਸ ਗਿਣੋ<ਪੂਰਨ੩੨>(100, 42);",
        "fn-unused": ID + M % "ਵਾਪਸ 42;",
        "fn-multi-inst": ID + M % ("ਰੱਖ a = ਪਛਾਣ<ਪੂਰਨ੩੨>(40); "
                                   "ਰੱਖ b = ਪਛਾਣ<ਤਰਕ>(ਸੱਚ); "
                                   "ਜੇ b { ਵਾਪਸ a + 2; } ਵਾਪਸ 1;"),
        "struct-generic": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
                          + M % ("ਰੱਖ d = ਡੱਬਾ<ਪੂਰਨ੩੨> { v: 42 }; "
                                 "ਵਾਪਸ d.v;"),
        "struct-generic-float": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
                                + M % ("ਰੱਖ d = ਡੱਬਾ<ਦਸ਼ਮਲਵ੬੪> "
                                       "{ v: 1.5 }; "
                                       "ਜੇ d.v > 1.0 { ਵਾਪਸ 42; } "
                                       "ਵਾਪਸ 1;"),
        "struct-two-params": "ਬਣਤਰ ਜੋੜਾ<T, U> { a: T, b: U }\n"
                             + M % ("ਰੱਖ p = ਜੋੜਾ<ਪੂਰਨ੩੨, ਤਰਕ> "
                                    "{ a: 42, b: ਸੱਚ }; "
                                    "ਜੇ p.b { ਵਾਪਸ p.a; } ਵਾਪਸ 1;"),
        "enum-generic": "ਚੋਣ ਚੋਣਵਾਂ<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n"
                        + M % ("ਮਿਲਾਨ ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>::ਕੁਝ(42) "
                               "{ ਕੁਝ(x) => { ਵਾਪਸ x; } "
                               "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "enum-generic-none": "ਚੋਣ ਚੋਣਵਾਂ<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n"
                             + M % ("ਮਿਲਾਨ ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>::ਕੁਝਨਹੀਂ "
                                    "{ ਕੁਝ(x) => { ਵਾਪਸ x; } "
                                    "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 42; } }"),
        "enum-two-params": "ਚੋਣ ਨਤੀਜਾ<T, E> { ਸਫਲ(T), ਅਸਫਲ(E) }\n"
                           + M % ("ਮਿਲਾਨ ਨਤੀਜਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>"
                                  "::ਸਫਲ(42) "
                                  "{ ਸਫਲ(x) => { ਵਾਪਸ x; } "
                                  "ਅਸਫਲ(e) => { ਵਾਪਸ e; } }"),
        "generic-fn-struct": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
                             "ਕੰਮ ਖੋਲ੍ਹੋ<T>(d: ਡੱਬਾ<T>) -> T "
                             "{ ਵਾਪਸ d.v; }\n"
                             + M % ("ਵਾਪਸ ਖੋਲ੍ਹੋ<ਪੂਰਨ੩੨>"
                                    "(ਡੱਬਾ<ਪੂਰਨ੩੨> { v: 42 });"),
        "generic-match-struct": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
                                "ਚੋਣ ਚੋਣਵਾਂ<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n"
                                + M % ("ਮਿਲਾਨ ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>::ਕੁਝ(42) "
                                       "{ ਕੁਝ(x) => { "
                                       "ਰੱਖ d = ਡੱਬਾ<ਪੂਰਨ੩੨> { v: x }; "
                                       "ਵਾਪਸ d.v; } "
                                       "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "fn-struct-type-arg": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + ID
                              + M % ("ਰੱਖ p = ਪਛਾਣ<ਬਿੰਦੂ>"
                                     "(ਬਿੰਦੂ { x: 42 }); ਵਾਪਸ p.x;"),
        "unused-type-param": "ਕੰਮ ਸਥਿਰ<T>() -> ਪੂਰਨ੩੨ "
                             "{ ਵਾਪਸ 42; }\n"
                             + M % "ਵਾਪਸ ਸਥਿਰ<ਪੂਰਨ੩੨>();",
        "fn-inference": ID + M % "ਵਾਪਸ ਪਛਾਣ(42);",
        "struct-inference": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
                            + M % "ਰੱਖ d = ਡੱਬਾ { v: 42 }; ਵਾਪਸ d.v;",
        "enum-inference": "ਚੋਣ ਚੋਣਵਾਂ<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n"
                          + M % ("ਮਿਲਾਨ ਚੋਣਵਾਂ::ਕੁਝ(42) "
                                 "{ ਕੁਝ(x) => { ਵਾਪਸ x; } "
                                 "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "struct-nested-generic": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
                                 + M % ("ਰੱਖ d = ਡੱਬਾ<ਡੱਬਾ<ਪੂਰਨ੩੨>> "
                                        "{ v: ਡੱਬਾ<ਪੂਰਨ੩੨> { v: 42 } }; "
                                        "ਵਾਪਸ d.v.v;"),
        "wrong-arity-few": "ਕੰਮ ਪਹਿਲਾ<T, U>(a: T, b: U) -> T "
                           "{ ਵਾਪਸ a; }\n"
                           + M % "ਵਾਪਸ ਪਹਿਲਾ<ਪੂਰਨ੩੨>(42, ਸੱਚ);",
        "wrong-arity-many": ID + M % "ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨, ਤਰਕ>(42);",
        "type-mismatch-arg": ID + M % 'ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>("a");',
        "type-mismatch-ret": ID + M % ("ਰੱਖ x: ਤਰਕ = "
                                       "ਪਛਾਣ<ਪੂਰਨ੩੨>(42); ਵਾਪਸ 42;"),
        "unknown-type-arg": ID + M % "ਵਾਪਸ ਪਛਾਣ<ਅਣਜਾਣ>(42);",
        "struct-wrong-arity": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
                              + M % ("ਰੱਖ d = ਡੱਬਾ<ਪੂਰਨ੩੨, ਤਰਕ> "
                                     "{ v: 42 }; ਵਾਪਸ d.v;"),
        "struct-field-mismatch": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
                                 + M % ('ਰੱਖ d = ਡੱਬਾ<ਪੂਰਨ੩੨> '
                                        '{ v: "a" }; ਵਾਪਸ d.v;'),
        "enum-payload-mismatch": "ਚੋਣ ਚੋਣਵਾਂ<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n"
                                 + M % ('ਮਿਲਾਨ ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>::ਕੁਝ("a") '
                                        '{ ਕੁਝ(x) => { ਵਾਪਸ x; } '
                                        'ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }'),
        "dup-type-param": "ਕੰਮ ਪਛਾਣ<T, T>(ਮੁੱਲ: T) -> T "
                          "{ ਵਾਪਸ ਮੁੱਲ; }\n"
                          + M % "ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(42);",
        "generic-no-call-args": ID + M % "ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>();",
        "bound-syntax": "ਕੰਮ ਪਛਾਣ<T: ਕੁਝ>(ਮੁੱਲ: T) -> T "
                        "{ ਵਾਪਸ ਮੁੱਲ; }\n"
                        + M % "ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(42);",
    }
    gen_reject = {"fn-inference", "struct-inference",
                  "enum-inference",
                  "wrong-arity-few", "wrong-arity-many",
                  "type-mismatch-arg", "type-mismatch-ret",
                  "unknown-type-arg", "struct-wrong-arity",
                  "struct-field-mismatch",
                  "enum-payload-mismatch", "dup-type-param",
                  "generic-no-call-args", "bound-syntax"}
    def _synth_gen_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-gen_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"generic/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"generic/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"generic/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"generic/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in gen_reject:
                mismatches.append(f"generic/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_gen_cases, gen_cases.items()))

    # E104 synthetic modules edge: multi-file case temp
    # dir vich, stage0 build saariyaan files naal, emitter
    # saariyaan files ikko vaar (concat + module scan).
    # Match: import/qualified, dup naam alag module,
    # cross generic fn/struct/enum, struct/enum/storage
    # cross, alias, reversed order, three-chain, private
    # helper cross call. Dono-reject: private fn/generic,
    # bina import, missing module/fn, circular, self/
    # dup import, dup module, bina module decl,
    # unqualified imported, transitive bina import,
    # public struct/enum/storage syntax, storage direct
    # qualified, wildcard, generic galat arity.
    # Bug fix: ਸਾਂਝਾ public alias emitter reject karda si,
    # duplicate ਵਰਤ accept karda si; dono stage0 barabar.
    MATH = ("ਮੋਡੀਊਲ ਗਣਿਤ;\n"
            "ਜਨਤਕ ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
            "{ ਵਾਪਸ a + b; }\n"
            "ਕੰਮ ਲੁਕਿਆ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n")
    MAIN = "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ;\n"
    GENMATH = ("ਮੋਡੀਊਲ ਗਣਿਤ;\n"
               "ਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n")
    mod_cases = {
        "basic": [MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22);", MATH],
        "private": [MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਲੁਕਿਆ() + 41;", MATH],
        "no-import": ["ਮੋਡੀਊਲ ਪਰਖ;\n"
                      + M % "ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22);", MATH],
        "missing-module": ["ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਅਣਜਾਣ;\n"
                           + M % "ਵਾਪਸ 42;"],
        "missing-fn": [MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਅਣਜਾਣ();", MATH],
        "circular": ["ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ;\n"
                     "ਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ "
                     "{ ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22); }\n",
                     "ਮੋਡੀਊਲ ਗਣਿਤ;\nਵਰਤ ਪਰਖ;\n"
                     "ਜਨਤਕ ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) "
                     "-> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b; }\n"],
        "dup-name": [MAIN + "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
                     "{ ਵਾਪਸ a + 1; }\n"
                     + M % "ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 21) + ਜੋੜ(0);",
                     MATH],
        "generic-cross": [MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨>(42);",
                          GENMATH],
        "generic-private": [MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨>(42);",
                            "ਮੋਡੀਊਲ ਗਣਿਤ;\n"
                            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T "
                            "{ ਵਾਪਸ ਮੁੱਲ; }\n"],
        "generic-wrong-arity": [
            MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨, ਤਰਕ>(42);",
            GENMATH],
        "struct-public-syntax": [
            MAIN + M % "ਰੱਖ p = ਗਣਿਤ::ਬਿੰਦੂ { x: 42 }; ਵਾਪਸ p.x;",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n"],
        "struct-cross": [
            MAIN + M % "ਰੱਖ p = ਗਣਿਤ::ਬਿੰਦੂ { x: 42 }; ਵਾਪਸ p.x;",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n"],
        "struct-type-decl": [
            MAIN + M % ("ਰੱਖ p: ਗਣਿਤ::ਬਿੰਦੂ = "
                        "ਗਣਿਤ::ਬਿੰਦੂ { x: 42 }; ਵਾਪਸ p.x;"),
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n"],
        "struct-returned": [
            MAIN + M % "ਰੱਖ p = ਗਣਿਤ::ਬਣਾਓ(); ਵਾਪਸ p.x;",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n"
            "ਜਨਤਕ ਕੰਮ ਬਣਾਓ() -> ਬਿੰਦੂ "
            "{ ਵਾਪਸ ਬਿੰਦੂ { x: 42 }; }\n"],
        "enum-public-syntax": [
            MAIN + M % ("ਮਿਲਾਨ ਗਣਿਤ::ਚੋਣਵਾਂ::ਕੁਝ(42) "
                        "{ ਕੁਝ(x) => { ਵਾਪਸ x; } "
                        "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n"
            "ਜਨਤਕ ਚੋਣ ਚੋਣਵਾਂ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n"],
        "enum-cross": [
            MAIN + M % ("ਮਿਲਾਨ ਗਣਿਤ::ਚੋਣਵਾਂ::ਕੁਝ(42) "
                        "{ ਕੁਝ(x) => { ਵਾਪਸ x; } "
                        "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n"
            "ਚੋਣ ਚੋਣਵਾਂ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n"],
        "generic-struct-cross": [
            MAIN + M % ("ਰੱਖ d = ਗਣਿਤ::ਡੱਬਾ<ਪੂਰਨ੩੨> "
                        "{ v: 42 }; ਵਾਪਸ d.v;"),
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"],
        "generic-struct-public": [
            MAIN + M % ("ਰੱਖ d = ਗਣਿਤ::ਡੱਬਾ<ਪੂਰਨ੩੨> "
                        "{ v: 42 }; ਵਾਪਸ d.v;"),
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"],
        "generic-enum-cross": [
            MAIN + M % ("ਮਿਲਾਨ ਗਣਿਤ::ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>::ਕੁਝ(42) "
                        "{ ਕੁਝ(x) => { ਵਾਪਸ x; } "
                        "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਚੋਣ ਚੋਣਵਾਂ<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n"],
        "generic-enum-public": [
            MAIN + M % ("ਮਿਲਾਨ ਗਣਿਤ::ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>::ਕੁਝ(42) "
                        "{ ਕੁਝ(x) => { ਵਾਪਸ x; } "
                        "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n"
            "ਜਨਤਕ ਚੋਣ ਚੋਣਵਾਂ<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n"],
        "storage-cross": [
            MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਵਧਾਓ() + ਗਣਿਤ::ਵਧਾਓ();",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n"
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1];\n"
            "ਜਨਤਕ ਕੰਮ ਵਧਾਓ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { "
            "ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 21; ਵਾਪਸ ਗਿਣਤੀ[0]; } }\n"],
        "storage-direct": [
            MAIN + M % "ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਗਣਿਤ::ਗਿਣਤੀ[0] + 42; }",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n"
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1];\n"],
        "public-storage": [
            MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਵਧਾਓ();",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n"
            "ਜਨਤਕ ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1];\n"
            "ਜਨਤਕ ਕੰਮ ਵਧਾਓ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"],
        "alias": ["ਇਕਾਈ ਪਰਖ;\nਲਿਆਓ ਗਣਿਤ;\n"
                  + M % "ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22);",
                  "ਇਕਾਈ ਗਣਿਤ;\n"
                  "ਸਾਂਝਾ ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) "
                  "-> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b; }\n"],
        "dup-module": [MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22);",
                       MATH, MATH],
        "dup-import": ["ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ;\nਵਰਤ ਗਣਿਤ;\n"
                       + M % "ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22);", MATH],
        "self-import": ["ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਪਰਖ;\n" + M % "ਵਾਪਸ 42;"],
        "no-module-decl": [M % "ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22);", MATH],
        "unqualified-imported": [MAIN + M % "ਵਾਪਸ ਜੋੜ(20, 22);",
                                 MATH],
        "reversed-order": [MATH,
                           MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22);"],
        "dup-fn-diff-module": [
            "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ;\nਵਰਤ ਹੋਰ;\n"
            + M % "ਵਾਪਸ ਗਣਿਤ::ਮੁੱਲ() + ਹੋਰ::ਮੁੱਲ();",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n"
            "ਜਨਤਕ ਕੰਮ ਮੁੱਲ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 20; }\n",
            "ਮੋਡੀਊਲ ਹੋਰ;\n"
            "ਜਨਤਕ ਕੰਮ ਮੁੱਲ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 22; }\n"],
        "three-chain": [
            "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਵਿਚਕਾਰ;\n"
            + M % "ਵਾਪਸ ਵਿਚਕਾਰ::ਦੋਗੁਣਾ(21);",
            "ਮੋਡੀਊਲ ਵਿਚਕਾਰ;\nਵਰਤ ਗਣਿਤ;\n"
            "ਜਨਤਕ ਕੰਮ ਦੋਗੁਣਾ(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
            "{ ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(a, a); }\n",
            MATH],
        "transitive-no-import": [
            "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਵਿਚਕਾਰ;\n"
            + M % "ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22);",
            "ਮੋਡੀਊਲ ਵਿਚਕਾਰ;\nਵਰਤ ਗਣਿਤ;\n"
            "ਜਨਤਕ ਕੰਮ ਦੋਗੁਣਾ(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
            "{ ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(a, a); }\n",
            MATH],
        "wildcard": ["ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ::*;\n"
                     + M % "ਵਾਪਸ 42;", MATH],
        "cross-private-helper": [
            MAIN + M % "ਵਾਪਸ ਗਣਿਤ::ਬਾਹਰ();",
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n"
            "ਕੰਮ ਅੰਦਰ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"
            "ਜਨਤਕ ਕੰਮ ਬਾਹਰ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅੰਦਰ(); }\n"],
    }
    # E165 module/import cap: emitter module cap 256
    # (main + generic-scan registry dono), import asal
    # cap 256 (generic-scan; main table 1024 si), ate
    # host_io argv arena 64KiB copy karke ~784 file te
    # reject. Stage0 koi cap nahi (2048 module, 2000
    # chain/import probe). Hun module 2048, import
    # 4096, argv sidha view. Rename alias syntax hai
    # hi nahi, dono-reject.
    def _modcap_modules(n):
        return (["ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਮ%d;\n" % (n - 2)
                 + M % ("ਵਾਪਸ ਮ%d::ਮੁੱਲ%d();" % (n - 2, n - 2))]
                + [f"ਮੋਡੀਊਲ ਮ{i};\nਜਨਤਕ ਕੰਮ ਮੁੱਲ{i}() "
                   f"-> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 42; }}\n"
                   for i in range(n - 1)])
    def _modcap_chain(n):
        out = ["ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਮ0;\n" + M % "ਵਾਪਸ ਮ0::ਮੁੱਲ0();"]
        for i in range(n - 1):
            if i == n - 2:
                out.append(f"ਮੋਡੀਊਲ ਮ{i};\nਜਨਤਕ ਕੰਮ ਮੁੱਲ{i}() "
                           f"-> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 42; }}\n")
            else:
                out.append(f"ਮੋਡੀਊਲ ਮ{i};\nਵਰਤ ਮ{i + 1};\n"
                           f"ਜਨਤਕ ਕੰਮ ਮੁੱਲ{i}() -> ਪੂਰਨ੩੨ "
                           f"{{ ਵਾਪਸ ਮ{i + 1}::ਮੁੱਲ{i + 1}(); }}\n")
        return out
    def _modcap_fan(m, k):
        out = []
        for i in range(m):
            imps = "".join(f"ਵਰਤ ਪੱਤਾ{j};\n" for j in range(k))
            body = (M % "ਵਾਪਸ ਪੱਤਾ0::ਪੱਤਾਮੁੱਲ0();" if i == 0 else
                    f"ਜਨਤਕ ਕੰਮ ਮੁੱਲ{i}() -> ਪੂਰਨ੩੨ "
                    f"{{ ਵਾਪਸ 0; }}\n")
            out.append(f"ਮੋਡੀਊਲ ਮ{i};\n" + imps + body)
        for j in range(k):
            out.append(f"ਮੋਡੀਊਲ ਪੱਤਾ{j};\nਜਨਤਕ ਕੰਮ "
                       f"ਪੱਤਾਮੁੱਲ{j}() -> ਪੂਰਨ੩੨ "
                       f"{{ ਵਾਪਸ 42; }}\n")
        return out
    mod_cases["modules-600"] = _modcap_modules(600)
    mod_cases["chain-600"] = _modcap_chain(600)
    mod_cases["imports-1100"] = _modcap_fan(100, 11)
    mod_cases["alias-600"] = (
        ["ਇਕਾਈ ਪਰਖ;\nਲਿਆਓ ਮ0;\n" + M % "ਵਾਪਸ ਮ0::ਮੁੱਲ0();"]
        + [f"ਇਕਾਈ ਮ{i};\nਸਾਂਝਾ ਕੰਮ ਮੁੱਲ{i}() -> ਪੂਰਨ੩੨ "
           f"{{ ਵਾਪਸ 42; }}\n" for i in range(599)])
    # E171: lamba module naam 4096B match.
    mod_cases["long-module-4096"] = [
        "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ " + "m" * 4096 + ";\n"
        + M % ("ਵਾਪਸ " + "m" * 4096 + "::ਜੋੜ(20, 22);"),
        "ਮੋਡੀਊਲ " + "m" * 4096 + ";\n"
        "ਜਨਤਕ ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
        "{ ਵਾਪਸ a + b; }\n"]
    mod_cases["rename-alias"] = [
        "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਗਣਿਤ ਵਜੋਂ ਗ;\n"
        + M % "ਵਾਪਸ ਗ::ਜੋੜ(20, 22);", MATH]
    mod_reject = {"private", "no-import", "missing-module",
                  "missing-fn", "circular", "generic-private",
                  "generic-wrong-arity", "struct-public-syntax",
                  "enum-public-syntax", "generic-struct-public",
                  "generic-enum-public", "storage-direct",
                  "public-storage", "dup-module", "dup-import",
                  "self-import", "no-module-decl",
                  "unqualified-imported", "transitive-no-import",
                  "wildcard", "rename-alias"}
    def _synth_mod_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, texts = item
        cdir = work / f"synth-mod_cases-{name}"
        cdir.mkdir()
        mdir = work / f"mod-{name}"
        mdir.mkdir()
        paths = []
        for i, text in enumerate(texts):
            p = mdir / f"f{i}.nirmal"
            p.write_text(text, encoding="utf-8")
            paths.append(str(p))
        cases.append((f"module/{name}", paths[0], False, None))
        s_bin = mdir / "stage0-bin"
        s_rc, _ = run([str(stage0), "build"] + paths
                      + ["--single-core", "-O2", "-o", str(s_bin)])
        e_rc, ir = run([str(emitter)] + paths)
        e_bin = mdir / "emitter-bin"
        e_ok = False
        if e_rc == 42 and ir:
            (mdir / "out.ll").write_bytes(ir)
            host = ([str(HOST_IO_O)] if HOST_IO_O else
                    [str(ROOT / "compiler/src/host_io.c"),
                     "-I", str(ROOT / "compiler/src")])
            c_rc, _ = run([CLANG, "-O2", str(mdir / "out.ll")]
                          + host + ["-o", str(e_bin)])
            e_ok = c_rc == 0
        if s_rc == 0 and e_ok:
            s_run, s_out = run([str(s_bin)], timeout=10)
            e_run, e_out = run([str(e_bin)], timeout=10)
            if s_run == e_run and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"module/{name}: stage0 rc={s_run} "
                    f"out={s_out[:60]!r} emitter rc={e_run} "
                    f"out={e_out[:60]!r}")
        elif s_rc == 0:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"module/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"module/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in mod_reject:
                mismatches.append(f"module/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_mod_cases, mod_cases.items()))

    # E166 synthetic match cap/pattern: arm 256, nested
    # 100/256 (emitter cap 32 si, hun ਵੇਖੇਸਟੈਕ 65536),
    # unit-local/generic-unit match; unit-direct, guard,
    # or-pattern, wildcard dono-reject.
    def _match_nest(n):
        body = "ਵਾਪਸ 42;"
        for i in range(n):
            body = ("ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(1) { ਸਫਲ(x%d) => { %s } "
                    "ਅਸਫਲ(e%d) => { ਵਾਪਸ e%d; } "
                    "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"
                    % (i, body, i, i))
        return ("ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨), "
                "ਕੁਝਨਹੀਂ }\n" + M % body)
    _me = ("ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨), "
           "ਕੁਝਨਹੀਂ }\n")
    match_cases = {
        "arms-256": ("ਚੋਣ ਚ { " + ", ".join(
            f"ਵ{i}" for i in range(256)) + " }\n"
            + M % ("ਰੱਖ a = ਚ::ਵ255; ਮਿਲਾਨ a { " + " ".join(
                f"ਵ{i} => {{ ਵਾਪਸ {42 if i == 255 else 0}; }}"
                for i in range(256)) + " }")),
        "nest-100": _match_nest(100),
        "nest-256": _match_nest(256),
        "unit-local": ("ਚੋਣ ਚ { ਕ, ਖ }\n" + M % (
            "ਰੱਖ a = ਚ::ਕ; ਮਿਲਾਨ a { ਕ => { ਵਾਪਸ 42; } "
            "ਖ => { ਵਾਪਸ 0; } }")),
        "generic-unit-direct": (
            "ਚੋਣ ਚੋਣਵਾਂ<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n" + M % (
                "ਮਿਲਾਨ ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>::ਕੁਝਨਹੀਂ { "
                "ਕੁਝ(x) => { ਵਾਪਸ x; } "
                "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 42; } }")),
        "many-200": _me + M % (
            "ਬਦਲ ਕੁੱਲ = 0; " + " ".join(
                "ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(1) { ਸਫਲ(x) => "
                "{ ਕੁੱਲ = ਕੁੱਲ + x; } ਅਸਫਲ(e) => "
                "{ ਕੁੱਲ = e; } ਕੁਝਨਹੀਂ => { ਕੁੱਲ = 0; } }"
                for _ in range(200))
            + " ਵਾਪਸ ਕੁੱਲ - 158;"),
        "unit-direct": ("ਚੋਣ ਚ { ਕ, ਖ }\n" + M % (
            "ਮਿਲਾਨ ਚ::ਕ { ਕ => { ਵਾਪਸ 42; } "
            "ਖ => { ਵਾਪਸ 0; } }")),
        "guard": _me + M % (
            "ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { ਸਫਲ(x) ਜੇ x > 100 "
            "=> { ਵਾਪਸ 1; } ਸਫਲ(x) => { ਵਾਪਸ x + 2; } "
            "ਅਸਫਲ(e) => { ਵਾਪਸ e; } "
            "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "or-pattern": ("ਚੋਣ ਚ { ਕ, ਖ, ਗ }\n" + M % (
            "ਰੱਖ a = ਚ::ਕ; ਮਿਲਾਨ a { ਕ | ਖ => "
            "{ ਵਾਪਸ 42; } ਗ => { ਵਾਪਸ 0; } }")),
        "wildcard": _me + M % (
            "ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(42) { ਸਫਲ(x) => "
            "{ ਵਾਪਸ x; } _ => { ਵਾਪਸ 0; } }"),
    }
    match_reject = {"unit-direct", "guard", "or-pattern",
                    "wildcard"}
    def _synth_match_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-match_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"match/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"match/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"match/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"match/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in match_reject:
                mismatches.append(f"match/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_match_cases, match_cases.items()))

    # E168 synthetic array/storage size cap: storage
    # size exact i32 max (pehlan 9-digit katauti si),
    # 0x/0b size, kul cells cap, waddi string/source
    # 4MiB buffer; size-over/hex-over/kul-over/0b2/0x
    # dono-reject stage0 barabar.
    _st = "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; %s];\n"
    sizecap_cases = {
        "size-hex": _st % "0x10000" + M % (
            "ਖ[65535]=42; ਵਾਪਸ ਖ[65535];"),
        "size-binary": _st % "0b1000" + M % (
            "ਖ[7]=42; ਵਾਪਸ ਖ[7];"),
        "size-hex-underscore": _st % "0x1_0" + M % (
            "ਖ[15]=42; ਵਾਪਸ ਖ[15];"),
        "size-max": _st % "2147483647" + M % "ਵਾਪਸ 42;",
        "size-cumul-exact": (
            _st % "1073741823"
            + "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗ: [ਪੂਰਨ੩੨; 1073741824];\n"
            + M % "ਵਾਪਸ 42;"),
        "string-punjabi-400k": M % (
            'ਰੱਖ s = "' + "ਪ" * 400000 + '"; '
            "ਜੇ ਲੰਬਾਈ(s) == 1200000 { ਵਾਪਸ 42; } ਵਾਪਸ 1;"),
        "source-comment-2mb": (
            "//" + "a" * 2000000 + "\n" + M % "ਵਾਪਸ 42;"),
        # E169: source buffer 16MiB; 8MiB comment ate
        # 4.5MB string pehlan emitter reject si.
        "source-comment-8mb": (
            "//" + "a" * 8000000 + "\n" + M % "ਵਾਪਸ 42;"),
        "source-comment-15mb": (
            "//" + "a" * 15000000 + "\n" + M % "ਵਾਪਸ 42;"),
        "string-punjabi-1p5m": M % (
            'ਰੱਖ s = "' + "ਪ" * 1500000 + '"; '
            "ਜੇ ਲੰਬਾਈ(s) == 4500000 { ਵਾਪਸ 42; } ਵਾਪਸ 1;"),
        "array-literal-big": M % (
            "ਰੱਖ a = [" + ",".join(["1"] * 1000)
            + "]; ਵਾਪਸ 42;"),
        "size-over": _st % "2147483648" + M % "ਵਾਪਸ 42;",
        "size-hex-over": _st % "0x80000000" + M % "ਵਾਪਸ 42;",
        "size-cumul-over": (
            _st % "1073741824"
            + "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗ: [ਪੂਰਨ੩੨; 1073741824];\n"
            + M % "ਵਾਪਸ 42;"),
        "size-binary-bad": _st % "0b2" + M % "ਵਾਪਸ 42;",
        "size-hex-empty": _st % "0x" + M % "ਵਾਪਸ 42;",
    }
    sizecap_reject = {"array-literal-big", "size-over",
                      "size-hex-over", "size-cumul-over",
                      "size-binary-bad", "size-hex-empty"}
    def _synth_sizecap_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-sizecap_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"sizecap/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"sizecap/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"sizecap/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"sizecap/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in sizecap_reject:
                mismatches.append(f"sizecap/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_sizecap_cases,
                      sizecap_cases.items()))


    # E171 synthetic identifier length: stage0/emitter
    # dono te naam lambai cap koi nahi (probe: local
    # 512KiB, module 16KiB, many 100x8KiB saare match).
    # Same-prefix collide case katauti/truncation galti
    # pakadde ne — naam sirf akheer vich farak hai.
    _a4k = "a" * 4096
    _f4k = "f" * 4096
    identlen_cases = {
        "local-4096": M % ("ਰੱਖ " + _a4k + " = 42; ਵਾਪਸ "
                           + _a4k + ";"),
        "local-65536": M % ("ਰੱਖ " + "a" * 65536
                            + " = 42; ਵਾਪਸ " + "a" * 65536
                            + ";"),
        "fn-4096": ("ਕੰਮ " + _f4k + "() -> ਪੂਰਨ੩੨ "
                    "{ ਵਾਪਸ 42; }\n" + M % ("ਵਾਪਸ "
                    + _f4k + "();")),
        "param-4096": ("ਕੰਮ ਜੋੜ(" + "c" * 4096
                       + ": ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ "
                       + "c" * 4096 + "; }\n"
                       + M % "ਵਾਪਸ ਜੋੜ(42);"),
        "struct-field-4096": (
            "ਬਣਤਰ " + "d" * 4096 + " { " + "e" * 4096
            + ": ਪੂਰਨ੩੨ }\n" + M % ("ਰੱਖ p = " + "d" * 4096
            + " { " + "e" * 4096 + ": 42 }; ਵਾਪਸ p."
            + "e" * 4096 + ";")),
        "punjabi-1024cp": M % ("ਰੱਖ " + "ਅ" * 1024
                               + " = 42; ਵਾਪਸ " + "ਅ" * 1024
                               + ";"),
        "local-collide-1024": M % (
            "ਰੱਖ " + "a" * 1024 + "x = 40; ਰੱਖ "
            + "a" * 1024 + "y = 2; ਵਾਪਸ " + "a" * 1024
            + "x + " + "a" * 1024 + "y;"),
        "fn-collide-1024": (
            "ਕੰਮ " + "f" * 1024 + "x() -> ਪੂਰਨ੩੨ "
            "{ ਵਾਪਸ 40; }\nਕੰਮ " + "f" * 1024
            + "y() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 2; }\n"
            + M % ("ਵਾਪਸ " + "f" * 1024 + "x() + "
                   + "f" * 1024 + "y();")),
        "enum-variant-4096": (
            "ਚੋਣ " + "g" * 4096 + " { " + "h" * 4096
            + "(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n" + M % (
            "ਮਿਲਾਨ " + "g" * 4096 + "::" + "h" * 4096
            + "(42) { " + "h" * 4096
            + "(ਮੁੱਲ) => { ਵਾਪਸ ਮੁੱਲ; } "
            "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }")),
        "binding-4096": (
            "ਚੋਣ ਚੋਣਵਾਂ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n"
            + M % ("ਮਿਲਾਨ ਚੋਣਵਾਂ::ਕੁਝ(42) { ਕੁਝ("
                   + "z" * 4096 + ") => { ਵਾਪਸ "
                   + "z" * 4096 + "; } "
                   "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }")),
        "tparam-4096": (
            "ਕੰਮ ਪਛਾਣ<T" + "t" * 4096 + ">(ਮੁੱਲ: T"
            + "t" * 4096 + ") -> T" + "t" * 4096
            + " { ਵਾਪਸ ਮੁੱਲ; }\n"
            + M % "ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(42);"),
        "storage-4096": (
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ " + "s" * 4096
            + ": [ਪੂਰਨ੩੨; 1];\n" + M % (
            "ਅਸੁਰੱਖਿਅਤ { " + "s" * 4096 + "[0] = 42; "
            "ਵਾਪਸ " + "s" * 4096 + "[0]; }")),
        "many-100x1024": M % (
            "\n".join("ਰੱਖ " + "v" * 1024 + str(i) + " = 1;"
                       for i in range(100))
            + "\nਵਾਪਸ 42;"),
    }
    def _synth_identlen_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-identlen_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"identlen/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"identlen/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"identlen/{name}: stage0 build ok, "
                "emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"identlen/{name}: emitter build ok, "
                "stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            mismatches.append(
                f"identlen/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_identlen_cases,
                      identlen_cases.items()))

    # E105 synthetic borrow/ownership edge: &T/&ਬਦਲ T
    # param/return, do shared, mut move, conflict, loop
    # borrow, i64/bool/float inner match; use-after-move,
    # mut+shared, do mut, dangling return (ਤਾਜ਼ਾ + var),
    # struct-field, immutable &ਬਦਲ, shared write, temp/
    # expr/nested borrow, text/struct/enum inner, storage
    # borrow dono-reject. Reborrow known-gap C05 hai.
    # Bug fix: dangling return, ਰੱਖ/param te &ਬਦਲ, ate
    # ਲਿਖਤ/ਬਣਤਰ inner emitter accept karda si, hun reject
    # stage0 E101 barabar.
    INC = "ਕੰਮ ਵਧਾਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) { *r = *r + 1; }\n"
    SEE = ("ਕੰਮ ਵੇਖੋ(r: &ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
           "{ ਵਾਪਸ *r; }\n")
    bor_cases = {
        "shared-param": SEE + M % "ਬਦਲ x=42; ਵਾਪਸ ਵੇਖੋ(&x);",
        "mut-param": INC + M % "ਬਦਲ x=41; ਵਧਾਓ(&ਬਦਲ x); ਵਾਪਸ x;",
        "two-shared": SEE + M % "ਬਦਲ x=21; ਰੱਖ a=&x; ਰੱਖ b=&x; ਵਾਪਸ *a+*b;",
        "shared-copy": M % "ਬਦਲ x=42; ਰੱਖ a=&x; ਰੱਖ b=a; ਵਾਪਸ *a+*b-42;",
        "mut-move": M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ s=r; ਵਾਪਸ *s;",
        "mut-use-after-move": M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ s=r; ਵਾਪਸ *r;",
        "mut-shared-conflict": M % "ਬਦਲ x=42; ਰੱਖ a=&x; ਰੱਖ r=&ਬਦਲ x; ਵਾਪਸ *a+*r;",
        "shared-then-mut": M % "ਬਦਲ x=41; ਜੇ ਸੱਚ { ਰੱਖ a=&x; ਜੇ *a!=41 { ਵਾਪਸ 1; } } ਰੱਖ r=&ਬਦਲ x; *r=42; ਵਾਪਸ x;",
        "mut-two": M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ s=&ਬਦਲ x; ਵਾਪਸ *r+*s;",
        "reborrow-shared": M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਜੇ ਸੱਚ { ਰੱਖ a=&*r; ਜੇ *a!=42 { ਵਾਪਸ 1; } } ਵਾਪਸ *r;",
        "reborrow-mut": INC + "ਕੰਮ ਦੋਵਾਰ(r: &ਬਦਲ ਪੂਰਨ੩੨) { ਵਧਾਓ(&ਬਦਲ *r); ਵਧਾਓ(&ਬਦਲ *r); }\n" + M % "ਬਦਲ x=40; ਦੋਵਾਰ(&ਬਦਲ x); ਵਾਪਸ x;",
        "borrow-loop": INC + M % "ਬਦਲ x=0; ਬਦਲ i=0; ਜਦਤੱਕ i<42 { ਵਧਾਓ(&ਬਦਲ x); i=i+1; } ਵਾਪਸ x;",
        "borrow-return": SEE + "ਕੰਮ ਦੇਓ(r: &ਪੂਰਨ੩੨) -> &ਪੂਰਨ੩੨ { ਵਾਪਸ r; }\n" + M % "ਬਦਲ x=42; ਰੱਖ a=ਦੇਓ(&x); ਵਾਪਸ *a;",
        "dangling-return": "ਕੰਮ ਬਣਾਓ() -> &ਪੂਰਨ੩੨ { ਬਦਲ x=42; ਵਾਪਸ &x; }\n" + M % "ਰੱਖ a=ਬਣਾਓ(); ਵਾਪਸ *a;",
        "dangling-var": "ਕੰਮ ਬਣਾਓ() -> &ਪੂਰਨ੩੨ { ਬਦਲ x=42; ਰੱਖ a=&x; ਵਾਪਸ a; }\n" + M % "ਰੱਖ a=ਬਣਾਓ(); ਵਾਪਸ *a;",
        "struct-field": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + SEE + M % "ਬਦਲ p=ਬਿੰਦੂ { x: 42 }; ਵਾਪਸ ਵੇਖੋ(&p.x);",
        "struct-field-mut": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + INC + M % "ਬਦਲ p=ਬਿੰਦੂ { x: 41 }; ਵਧਾਓ(&ਬਦਲ p.x); ਵਾਪਸ p.x;",
        "immutable-mut": INC + M % "ਰੱਖ x=41; ਵਧਾਓ(&ਬਦਲ x); ਵਾਪਸ x;",
        "immutable-param-mut": INC + "ਕੰਮ ਅੱਗੇ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਧਾਓ(&ਬਦਲ x); ਵਾਪਸ x; }\n" + M % "ਵਾਪਸ ਅੱਗੇ(41);",
        "shared-write": M % "ਬਦਲ x=41; ਰੱਖ a=&x; *a=42; ਵਾਪਸ x;",
        "assign-through-block": M % "ਬਦਲ x=41; ਜੇ ਸੱਚ { ਰੱਖ r=&ਬਦਲ x; *r=42; } ਵਾਪਸ x;",
        "assign-through-direct": M % "ਬਦਲ x=41; ਰੱਖ r=&ਬਦਲ x; *r=42; ਵਾਪਸ x;",
        "mut-param-twice": INC + M % "ਬਦਲ x=40; ਰੱਖ r=&ਬਦਲ x; ਵਧਾਓ(r); ਵਧਾਓ(r); ਵਾਪਸ x;",
        "shared-param-twice": SEE + M % "ਬਦਲ x=42; ਰੱਖ a=&x; ਜੇ ਵੇਖੋ(a)!=42 { ਵਾਪਸ 1; } ਵਾਪਸ ਵੇਖੋ(a);",
        "borrow-i64": "ਕੰਮ ਵੇਖੋ(r: &ਪੂਰਨ੬੪) -> ਪੂਰਨ੬੪ { ਵਾਪਸ *r; }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਪੂਰਨ੬੪ = 42; ਜੇ ਵੇਖੋ(&x)!=42 { ਵਾਪਸ 1; } ਵਾਪਸ 42; }\n",
        "borrow-bool": "ਕੰਮ ਵੇਖੋ(r: &ਤਰਕ) -> ਤਰਕ { ਵਾਪਸ *r; }\n" + M % "ਬਦਲ x=ਸੱਚ; ਜੇ ਵੇਖੋ(&x) { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
        "borrow-float": "ਕੰਮ ਵੇਖੋ(r: &ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ *r; }\n" + M % "ਬਦਲ x=42.0; ਜੇ ਵੇਖੋ(&x)!=42.0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "borrow-text": "ਕੰਮ ਵੇਖੋ(r: &ਲਿਖਤ) -> ਲਿਖਤ { ਵਾਪਸ *r; }\n" + M % "ਬਦਲ x=\"ਪੰਜਾਬੀ\"; ਲਿਖੋ(ਵੇਖੋ(&x)); ਵਾਪਸ 42;",
        "borrow-struct": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਕੰਮ ਵੇਖੋ(r: &ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਬਦਲ p=ਬਿੰਦੂ { x: 42 }; ਵਾਪਸ ਵੇਖੋ(&p);",
        "borrow-enum": "ਚੋਣ ਨਤੀਜਾ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\nਕੰਮ ਵੇਖੋ(r: &ਨਤੀਜਾ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਬਦਲ x=ਨਤੀਜਾ::ਕੁਝ(42); ਵਾਪਸ ਵੇਖੋ(&x);",
        "borrow-temp": SEE + M % "ਵਾਪਸ ਵੇਖੋ(&42);",
        "borrow-expr": SEE + M % "ਬਦਲ x=40; ਵਾਪਸ ਵੇਖੋ(&(x+2));",
        "nested-borrow": M % "ਬਦਲ x=42; ਰੱਖ a=&x; ਰੱਖ b=&a; ਵਾਪਸ **b;",
        "move-scalar-after": M % "ਬਦਲ x=42; ਰੱਖ y=x; ਵਾਪਸ x+y-42;",
        "borrow-storage": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 2];\n" + SEE + M % "ਅਸੁਰੱਖਿਅਤ { ਖ[0]=42; ਵਾਪਸ ਵੇਖੋ(&ਖ[0]); }",
        # E142: ikko call vich conflicting temporary
        # borrow (stage0 v0.5-07) dono-reject; shared+
        # shared ate nested-call borrow match.
        "arg-conflict-mut": "ਕੰਮ ਜੋੜ(a: &ਬਦਲ ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨) { *a=*a+1; *b=*b+1; }\n" + M % "ਬਦਲ x=40; ਜੋੜ(&ਬਦਲ x, &ਬਦਲ x); ਵਾਪਸ x;",
        "arg-conflict-mixed": "ਕੰਮ ਜੋੜ(a: &ਬਦਲ ਪੂਰਨ੩੨, b: &ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { *a=*a+1; ਵਾਪਸ *b; }\n" + M % "ਬਦਲ x=40; ਵਾਪਸ ਜੋੜ(&ਬਦਲ x, &x);",
        "arg-reborrow-conflict": "ਕੰਮ ਜੋੜ(a: &ਬਦਲ ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨) { *a=*a+1; *b=*b+1; }\nਕੰਮ ਦੋਵਾਰ(r: &ਬਦਲ ਪੂਰਨ੩੨) { ਜੋੜ(&ਬਦਲ *r, &ਬਦਲ *r); }\n" + M % "ਬਦਲ x=40; ਦੋਵਾਰ(&ਬਦਲ x); ਵਾਪਸ x;",
        "arg-shared-shared": "ਕੰਮ ਜੋੜ(a: &ਪੂਰਨ੩੨, b: &ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *a+*b; }\n" + M % "ਬਦਲ x=21; ਵਾਪਸ ਜੋੜ(&x, &x);",
        "arg-nested-borrow": SEE + "ਕੰਮ ਜੋੜ(a: &ਬਦਲ ਪੂਰਨ੩੨, n: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { *a=*a+n; ਵਾਪਸ *a; }\n" + M % "ਬਦਲ x=21; ਵਾਪਸ ਜੋੜ(&ਬਦਲ x, ਵੇਖੋ(&x));",
        # E143: borrow gehara — assignment/return/nested
        # expr/match/struct-enum-storage literal context.
        # Held-borrow sidha assign, held reborrow parent
        # use, dangling reborrow/copy return dono-reject;
        # *(expr) temporary deref ate returned-borrow
        # (stage0 checker gap) match.
        "expr-mut-shared": M % "ਬਦਲ x=42; ਵਾਪਸ *(&ਬਦਲ x) + *(&x) - 42;",
        "expr-shared-shared": M % "ਬਦਲ x=21; ਵਾਪਸ *(&x) + *(&x);",
        "deref-temp": M % "ਬਦਲ x=42; ਵਾਪਸ *(&x);",
        "deref-paren-var": M % "ਬਦਲ x=42; ਰੱਖ p=&x; ਵਾਪਸ *(p);",
        "read-while-shared": M % "ਬਦਲ x=42; ਰੱਖ a=&x; ਜੇ x!=42 { ਵਾਪਸ 1; } ਵਾਪਸ *a;",
        "write-after-block": M % "ਬਦਲ x=41; ਜੇ ਸੱਚ { ਰੱਖ a=&x; ਜੇ *a!=41 { ਵਾਪਸ 1; } } x=42; ਵਾਪਸ x;",
        "stale-owner-decl": INC + M % "ਬਦਲ x=41; ਵਧਾਓ(&ਬਦਲ x); ਰੱਖ a=42; x=42; ਵਾਪਸ a;",
        "return-shared-held-mut": "ਕੰਮ ਦੇਓ(r: &ਪੂਰਨ੩੨) -> &ਪੂਰਨ੩੨ { ਵਾਪਸ r; }\n" + INC + M % "ਬਦਲ x=41; ਰੱਖ a=ਦੇਓ(&x); ਵਧਾਓ(&ਬਦਲ x); ਵਾਪਸ *a;",
        "return-reborrow-param": "ਕੰਮ ਦੇਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) -> &ਬਦਲ ਪੂਰਨ੩੨ { ਵਾਪਸ &ਬਦਲ *r; }\n" + M % "ਬਦਲ x=42; ਰੱਖ s=ਦੇਓ(&ਬਦਲ x); ਵਾਪਸ *s;",
        "reborrow-child-call": INC + M % "ਬਦਲ x=41; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ s=&ਬਦਲ *r; ਵਧਾਓ(&ਬਦਲ *s); ਵਾਪਸ *s;",
        "reborrow-shared-two": M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ a=&*r; ਰੱਖ b=&*r; ਵਾਪਸ *a+*b-42;",
        "held-shared-write": M % "ਬਦਲ x=41; ਰੱਖ a=&x; x=42; ਵਾਪਸ *a;",
        "write-while-mut-held": M % "ਬਦਲ x=41; ਰੱਖ r=&ਬਦਲ x; x=42; ਵਾਪਸ *r;",
        "copy-shared-write": M % "ਬਦਲ x=41; ਰੱਖ a=&x; ਰੱਖ b=a; x=42; ਵਾਪਸ *b;",
        "reborrow-mut-held": M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ s=&ਬਦਲ *r; ਵਾਪਸ *r+*s-42;",
        "reborrow-shared-mut-use": M % "ਬਦਲ x=41; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ a=&*r; *r=42; ਵਾਪਸ *a;",
        "reborrow-two-held": M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ s=&ਬਦਲ *r; ਰੱਖ t=&ਬਦਲ *r; ਵਾਪਸ *s+*t-42;",
        "reborrow-parent-call": INC + M % "ਬਦਲ x=41; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ s=&ਬਦਲ *r; ਵਧਾਓ(&ਬਦਲ *r); ਵਾਪਸ *s;",
        "param-reborrow-parent-use": "ਕੰਮ ਵਰਤੋ(r: &ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ s=&ਬਦਲ *r; *s=*s+1; ਵਾਪਸ *r; }\n" + M % "ਬਦਲ x=41; ਵਾਪਸ ਵਰਤੋ(&ਬਦਲ x);",
        "assign-parent-child-held": M % "ਬਦਲ x=42; ਬਦਲ y=1; ਬਦਲ r=&ਬਦਲ x; ਰੱਖ s=&ਬਦਲ *r; r=&ਬਦਲ y; ਵਾਪਸ *s;",
        "assign-mut-borrow-write": M % "ਬਦਲ x=41; ਬਦਲ y=1; ਬਦਲ r=&ਬਦਲ y; r=&ਬਦਲ x; x=42; ਵਾਪਸ *r;",
        "return-reborrow-local": "ਕੰਮ ਦੇਓ() -> &ਬਦਲ ਪੂਰਨ੩੨ { ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਵਾਪਸ &ਬਦਲ *r; }\n" + M % "ਰੱਖ s=ਦੇਓ(); ਵਾਪਸ *s;",
        "return-copy-borrow": "ਕੰਮ ਦੇਓ() -> &ਬਦਲ ਪੂਰਨ੩੨ { ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ s=r; ਵਾਪਸ s; }\n" + M % "ਰੱਖ s=ਦੇਓ(); ਵਾਪਸ *s;",
        "struct-ref-fields": "ਬਣਤਰ ਜੋੜੀ { a: &ਬਦਲ ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨ }\n" + M % "ਬਦਲ x=40; ਬਦਲ p=ਜੋੜੀ { a: &ਬਦਲ x, b: &ਬਦਲ x }; *p.a=*p.a+1; *p.b=*p.b+1; ਵਾਪਸ x;",
        "enum-two-ref-payload": "ਚੋਣ ਜੋੜੀ { ਦੋ(&ਬਦਲ ਪੂਰਨ੩੨, &ਬਦਲ ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n" + M % "ਬਦਲ x=40; ਰੱਖ e=ਜੋੜੀ::ਦੋ(&ਬਦਲ x, &ਬਦਲ x); ਵਾਪਸ x;",
        "storage-ref-elem": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [&ਪੂਰਨ੩੨; 2];\n" + M % "ਬਦਲ x=42; ਅਸੁਰੱਖਿਅਤ { ਖ[0]=&x; ਵਾਪਸ *ਖ[0]; }",
        "match-arm-held-mut": "ਚੋਣ ਨਤੀਜਾ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n" + INC + M % "ਬਦਲ x=41; ਰੱਖ e=ਨਤੀਜਾ::ਕੁਝ(1); ਰੱਖ a=&x; ਮਿਲਾਨ e { ਕੁਝ(v) => { ਵਧਾਓ(&ਬਦਲ x); } ਕੁਝਨਹੀਂ => { } } ਵਾਪਸ *a;",
        "held-shared-deref-temp-mut": M % "ਬਦਲ x=42; ਰੱਖ a=&x; ਜੇ *(&ਬਦਲ x)!=42 { ਵਾਪਸ 1; } ਵਾਪਸ *a;",
        # E145: ownership/move gehara — copy type (scalar/
        # text/struct/enum/shared) use-after-bind/call
        # match; move-only (&mut/DMA/droppable) branch/
        # match-arm/self-assign use dono-reject. Call-arg
        # move baad owner usable (v0.5-06), bare naam eval
        # move nahi karda. Loop vich move dobara iteration
        # linear checker dono accept karde ne (known-gap
        # sach, guarantee da daava nahi).
        "copy-text-call": "ਕੰਮ ਵੇਖੋ(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਲਿਖੋ(s); ਵਾਪਸ 42; }\n" + M % "ਰੱਖ s=\"ਪੰਜਾਬੀ\"; ਜੇ ਵੇਖੋ(s)!=42 { ਵਾਪਸ 1; } ਲਿਖੋ(s); ਵਾਪਸ 42;",
        "copy-struct-after": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ p=ਬਿੰਦੂ { x: 21 }; ਰੱਖ q=p; ਵਾਪਸ p.x + q.x;",
        "copy-enum-after": "ਚੋਣ ਨਤੀਜਾ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n" + M % "ਰੱਖ e=ਨਤੀਜਾ::ਕੁਝ(42); ਰੱਖ f=e; ਮਿਲਾਨ f { ਕੁਝ(v) => { ਵਾਪਸ v; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 1; } }",
        "call-move-owner-write": INC + M % "ਬਦਲ x=41; ਰੱਖ r=&ਬਦਲ x; ਵਧਾਓ(r); x=42; ਵਾਪਸ x;",
        "call-move-owner-shared": INC + M % "ਬਦਲ x=41; ਰੱਖ r=&ਬਦਲ x; ਵਧਾਓ(r); ਰੱਖ a=&x; ਵਾਪਸ *a + 1;",
        "cond-move-then-owner": "ਕੰਮ ਲਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *r; }\n" + INC + M % "ਬਦਲ x=41; ਰੱਖ r=&ਬਦਲ x; ਜੇ ਲਓ(r)==41 { ਵਧਾਓ(&ਬਦਲ x); ਵਾਪਸ x; } ਵਾਪਸ 1;",
        "nested-call-owner-arg": "ਕੰਮ ਲਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *r; }\nਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + *b; }\n" + M % "ਬਦਲ x=21; ਰੱਖ r=&ਬਦਲ x; ਵਾਪਸ ਜੋੜ(ਲਓ(r), &ਬਦਲ x);",
        "eval-mut-twice": M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; r; r; ਵਾਪਸ *r;",
        "eval-dma": M % "ਬਦਲ x=42; ਰੱਖ t: ਡੀਐਮਏ<ਪੂਰਨ੩੨> = ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ x); t; ਰੱਖ back=ਡੀਐਮਏਮੁਕੰਮਲ(t); ਵਾਪਸ *back;",
        "self-assign-mut-nous": M % "ਬਦਲ x=42; ਬਦਲ r=&ਬਦਲ x; r=r; ਵਾਪਸ 42;",
        "drop-reinit-after-move": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਬਦਲ a=ਸਾਧਨ { ਮੁੱਲ: 1 }; ਰੱਖ b=a; a=ਸਾਧਨ { ਮੁੱਲ: 42 }; ਵਾਪਸ a.ਮੁੱਲ;",
        "loop-move-linear-gap": "ਕੰਮ ਲਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *r; }\n" + M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਬਦਲ i=0; ਜਦਤੱਕ i<2 { ਜੇ ਲਓ(r)!=42 { ਵਾਪਸ 1; } i=i+1; } ਵਾਪਸ 42;",
        "self-assign-mut-use": M % "ਬਦਲ x=42; ਬਦਲ r=&ਬਦਲ x; r=r; ਵਾਪਸ *r;",
        "self-assign-drop-use": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਬਦਲ a=ਸਾਧਨ { ਮੁੱਲ: 42 }; a=a; ਵਾਪਸ a.ਮੁੱਲ;",
        "self-assign-dma-use": M % "ਬਦਲ x=42; ਬਦਲ t: ਡੀਐਮਏ<ਪੂਰਨ੩੨> = ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ x); t=t; ਰੱਖ back=ਡੀਐਮਏਮੁਕੰਮਲ(t); ਵਾਪਸ *back;",
        "branch-both-move": "ਕੰਮ ਲਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *r; }\n" + M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਜੇ ਸੱਚ { ਜੇ ਲਓ(r)!=42 { ਵਾਪਸ 1; } } ਨਹੀਂਤਾਂ { ਜੇ ਲਓ(r)!=42 { ਵਾਪਸ 1; } } ਵਾਪਸ 42;",
        "match-both-arms-move": "ਚੋਣ ਨਤੀਜਾ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\nਕੰਮ ਲਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *r; }\n" + M % "ਬਦਲ x=42; ਰੱਖ r=&ਬਦਲ x; ਰੱਖ e=ਨਤੀਜਾ::ਕੁਝ(1); ਮਿਲਾਨ e { ਕੁਝ(v) => { ਜੇ ਲਓ(r)!=42 { ਵਾਪਸ 1; } } ਕੁਝਨਹੀਂ => { ਜੇ ਲਓ(r)!=42 { ਵਾਪਸ 1; } } } ਵਾਪਸ 42;",
        "drop-branch-use-after": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਰੱਖ a=ਸਾਧਨ { ਮੁੱਲ: 42 }; ਜੇ ਸੱਚ { ਰੱਖ b=a; ਜੇ b.ਮੁੱਲ!=42 { ਵਾਪਸ 1; } } ਵਾਪਸ a.ਮੁੱਲ;",
        "dma-complete-twice": M % "ਬਦਲ x=42; ਰੱਖ t: ਡੀਐਮਏ<ਪੂਰਨ੩੨> = ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ x); ਰੱਖ a=ਡੀਐਮਏਮੁਕੰਮਲ(t); ਰੱਖ b=ਡੀਐਮਏਮੁਕੰਮਲ(t); ਵਾਪਸ *a;",
        "two-args-same-mut": "ਕੰਮ ਜੋੜ(a: &ਬਦਲ ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *a + *b; }\n" + M % "ਬਦਲ x=21; ਰੱਖ r=&ਬਦਲ x; ਵਾਪਸ ਜੋੜ(r, r);",
        "eval-drop-use": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਰੱਖ a=ਸਾਧਨ { ਮੁੱਲ: 42 }; a; ਵਾਪਸ a.ਮੁੱਲ;",
        # E146: drop/cleanup gehara — cleanup log order
        # match, galat signature/temp/storage dono-reject,
        # temporary .field access match.
        "drop-scope-reverse": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਜੇ ਸੱਚ { ਰੱਖ a=ਸਾਧਨ{ਮੁੱਲ:1}; ਰੱਖ b=ਸਾਧਨ{ਮੁੱਲ:2}; } ਜੇ ਗਿਣਤੀ[0]!=2 || ਲਾਗ[0]!=2 || ਲਾਗ[1]!=1 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "drop-early-return": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਕੰਮ ਸਹਾਇਕ() -> ਪੂਰਨ੩੨ { ਰੱਖ a=ਸਾਧਨ{ਮੁੱਲ:1}; ਜੇ ਸੱਚ { ਰੱਖ b=ਸਾਧਨ{ਮੁੱਲ:2}; ਵਾਪਸ 0; } ਵਾਪਸ 1; }\n" + M % "ਜੇ ਸਹਾਇਕ()!=0 { ਵਾਪਸ 1; } ਜੇ ਗਿਣਤੀ[0]!=2 || ਲਾਗ[0]!=2 || ਲਾਗ[1]!=1 { ਵਾਪਸ 2; } ਵਾਪਸ 42;",
        "drop-break": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਰੱਖ a=ਸਾਧਨ{ਮੁੱਲ:1}; ਜਦਤੱਕ ਸੱਚ { ਰੱਖ b=ਸਾਧਨ{ਮੁੱਲ:2}; ਰੋਕ; } ਜੇ ਗਿਣਤੀ[0]!=1 || ਲਾਗ[0]!=2 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "drop-overwrite": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਜੇ ਸੱਚ { ਬਦਲ a=ਸਾਧਨ{ਮੁੱਲ:1}; a=ਸਾਧਨ{ਮੁੱਲ:2}; } ਜੇ ਗਿਣਤੀ[0]!=2 || ਲਾਗ[0]!=1 || ਲਾਗ[1]!=2 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "drop-param": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਕੰਮ ਖਾਓ(h: ਸਾਧਨ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ h.ਮੁੱਲ; }\n" + M % "ਜੇ ਖਾਓ(ਸਾਧਨ{ਮੁੱਲ:1})!=1 { ਵਾਪਸ 1; } ਜੇ ਗਿਣਤੀ[0]!=1 || ਲਾਗ[0]!=1 { ਵਾਪਸ 2; } ਵਾਪਸ 42;",
        "drop-return-owner": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਕੰਮ ਬਣਾਓ() -> ਸਾਧਨ { ਰੱਖ a=ਸਾਧਨ{ਮੁੱਲ:1}; ਵਾਪਸ a; }\n" + M % "ਜੇ ਸੱਚ { ਰੱਖ a=ਬਣਾਓ(); } ਜੇ ਗਿਣਤੀ[0]!=1 || ਲਾਗ[0]!=1 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "drop-match-arm": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਚੋਣ ਨਤੀਜਾ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n" + M % "ਰੱਖ e=ਨਤੀਜਾ::ਕੁਝ(1); ਮਿਲਾਨ e { ਕੁਝ(v) => { ਰੱਖ a=ਸਾਧਨ{ਮੁੱਲ:1}; } ਕੁਝਨਹੀਂ => { ਰੱਖ b=ਸਾਧਨ{ਮੁੱਲ:2}; } } ਜੇ ਗਿਣਤੀ[0]!=1 || ਲਾਗ[0]!=1 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "drop-two-types": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਬਣਤਰ ਦੂਜਾ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਦੂਜਾ(ਆਪ: ਦੂਜਾ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ + 10; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਜੇ ਸੱਚ { ਰੱਖ a=ਸਾਧਨ{ਮੁੱਲ:1}; ਰੱਖ b=ਦੂਜਾ{ਮੁੱਲ:2}; } ਜੇ ਗਿਣਤੀ[0]!=2 || ਲਾਗ[0]!=12 || ਲਾਗ[1]!=1 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "drop-alias": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਛੱਡੋ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਜੇ ਸੱਚ { ਰੱਖ a=ਸਾਧਨ{ਮੁੱਲ:1}; } ਜੇ ਗਿਣਤੀ[0]!=1 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "drop-trap-no-cleanup": "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਿਖੋ(\"D\\n\"); }\n" + M % "ਰੱਖ a=ਸਾਧਨ{ਮੁੱਲ:1}; ਬਦਲ x=2147483647; ਵਾਪਸ x + 1;",
        "temp-field": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਵਾਪਸ ਬਿੰਦੂ{x:42}.x;",
        "temp-field-drop": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਵਾਪਸ ਸਾਧਨ{ਮੁੱਲ:42}.ਮੁੱਲ;",
        "call-field": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਕੰਮ ਬਣਾਓ() -> ਬਿੰਦੂ { ਵਾਪਸ ਬਿੰਦੂ{x:42}; }\n" + M % "ਵਾਪਸ ਬਣਾਓ().x;",
        "paren-field": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਵਾਪਸ (ਬਿੰਦੂ{x:42}).x;",
        "drop-loop-owner": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਬਦਲ i=0; ਜਦਤੱਕ i<3 { ਰੱਖ a=ਸਾਧਨ{ਮੁੱਲ:1}; i=i+1; } ਵਾਪਸ 42;",
        "drop-temp-statement": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + M % "ਸਾਧਨ{ਮੁੱਲ:1}; ਵਾਪਸ 42;",
        "drop-call-temp-statement": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਕੰਮ ਬਣਾਓ() -> ਸਾਧਨ { ਵਾਪਸ ਸਾਧਨ{ਮੁੱਲ:1}; }\n" + M % "ਬਣਾਓ(); ਵਾਪਸ 42;",
        "drop-storage-elem": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਸਾਧਨ; ੨];\n" + M % "ਅਸੁਰੱਖਿਅਤ { ਖ[0]=ਸਾਧਨ{ਮੁੱਲ:1}; } ਵਾਪਸ 42;",
        "drop-two-params": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਬਣਤਰ ਦੂਜਾ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਦੂਜਾ(ਆਪ: ਦੂਜਾ, x: ਪੂਰਨ੩੨) { }\n" + M % "ਵਾਪਸ 42;",
        "drop-no-params": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਬਣਤਰ ਦੂਜਾ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਦੂਜਾ() { }\n" + M % "ਵਾਪਸ 42;",
        "drop-return-type": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਬਣਤਰ ਦੂਜਾ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਦੂਜਾ(ਆਪ: ਦੂਜਾ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n" + M % "ਵਾਪਸ 42;",
        "drop-struct-field": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਬਣਤਰ ਲਪੇਟ { ਅੰਦਰ: ਸਾਧਨ }\n" + M % "ਰੱਖ w=ਲਪੇਟ{ਅੰਦਰ: ਸਾਧਨ{ਮੁੱਲ:1}}; ਵਾਪਸ 42;",
        "drop-enum-payload": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[ਗਿਣਤੀ[0]] = ਆਪ.ਮੁੱਲ; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; }\n" + "ਚੋਣ ਡੱਬਾ { ਰੱਖਿਆ(ਸਾਧਨ), ਖਾਲੀ }\n" + M % "ਰੱਖ e=ਡੱਬਾ::ਰੱਖਿਆ(ਸਾਧਨ{ਮੁੱਲ:1}); ਵਾਪਸ 42;",
        # E148: bare expression statement — literal/
        # binary/compare/paren/field/storage/deref/borrow
        # match, empty/lit-assign/unknown/drop-paren
        # dono-reject. Side-effect order ate trap barabar.
        "bare-literals": M % "42; -42; 0x2A; \"ਸਤਿ\"; ਸੱਚ; ਝੂਠ; 1.5; 'ਅ'; ਵਾਪਸ 42;",
        "bare-binary": M % "ਬਦਲ x=3; 1 + 2; x + 2; 1 < 2; x == 3; (42); (1 + 2) * 3; !ਸੱਚ; ਸੱਚ && ਝੂਠ; 1 << 3; 6 & 3; \"a\" == \"b\"; ਵਾਪਸ 42;",
        "bare-field": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ p=ਬਿੰਦੂ{x:1}; p.x; p.x + 1; p.x == 1; ਵਾਪਸ 42;",
        "bare-storage": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗ: [ਪੂਰਨ੩੨; ੪];\n" + M % "ਅਸੁਰੱਖਿਅਤ { ਗ[0]; ਗ[0] + 1; ਗ[0] == 1; } ਵਾਪਸ 42;",
        "bare-deref-borrow": M % "ਬਦਲ x=3; ਰੱਖ r=&x; *r; *r + 1; *(&x); &x; -x; ਵਾਪਸ 42;",
        "bare-mutborrow": M % "ਬਦਲ x=3; &ਬਦਲ x; ਵਾਪਸ 42;",
        "bare-side-effect": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਕੰਮ ਟਿੱਕ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਲਾਗ[ਗਿਣਤੀ[0]] = x; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; ਵਾਪਸ x; }\n" + M % "ਟਿੱਕ(1) + ਟਿੱਕ(2); 42; ਜੇ ਗਿਣਤੀ[0]!=2 || ਲਾਗ[0]!=1 || ਲਾਗ[1]!=2 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "bare-trap-div": M % "ਬਦਲ x=0; 1 / x; ਵਾਪਸ 42;",
        "bare-blocks": "ਚੋਣ ਨਤੀਜਾ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n" + M % "ਜੇ ਸੱਚ { 42; } ਬਦਲ i=0; ਜਦਤੱਕ i<1 { 42; i=i+1; } ਮਿਲਾਨ ਨਤੀਜਾ::ਕੁਝ(1) { ਕੁਝ(v) => { 42; } ਕੁਝਨਹੀਂ => { } } ਵਾਪਸ 42;",
        "bare-empty": M % "; ਵਾਪਸ 42;",
        "bare-lit-assign": M % "42 = 1; ਵਾਪਸ 42;",
        "bare-unknown": M % "zzz + 1; ਵਾਪਸ 42;",
        "drop-paren-statement": "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { }\n" + M % "(ਸਾਧਨ{ਮੁੱਲ:1}); ਵਾਪਸ 42;",
        # E149: assignment target — paren field assign
        # match (nested/spaces/generic/loop/rhs-self),
        # compound/chained/tuple/paren-var/storage/deref
        # ate paren-field immut/type/unknown dono-reject.
        "paren-field-assign": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n" + M % "ਬਦਲ p=ਬਿੰਦੂ{x:1,y:2}; (p.x)=40; ((p.y))=2; ( p . x ) = p.x + p.y; ਵਾਪਸ p.x;",
        "paren-field-generic": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n" + M % "ਬਦਲ d = ਡੱਬਾ<ਪੂਰਨ੩੨> { v: 1 }; (d.v)=42; ਵਾਪਸ d.v;",
        "paren-field-loop": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n" + M % "ਬਦਲ p=ਬਿੰਦੂ{x:0,y:0}; ਬਦਲ i=0; ਜਦਤੱਕ i<42 { (p.x)=p.x+1; i=i+1; } ਵਾਪਸ p.x;",
        "assign-index-order": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗ: [ਪੂਰਨ੩੨; ੪];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੮];\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; ੧];\nਕੰਮ ਟਿੱਕ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਲਾਗ[ਗਿਣਤੀ[0]] = x; ਗਿਣਤੀ[0] = ਗਿਣਤੀ[0] + 1; ਵਾਪਸ x; }\n" + M % "ਅਸੁਰੱਖਿਅਤ { ਗ[ਟਿੱਕ(1)]=ਟਿੱਕ(2); } ਜੇ ਗਿਣਤੀ[0]!=2 || ਲਾਗ[0]!=1 || ਲਾਗ[1]!=2 || ਗ[1]!=2 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "compound-assign": M % "ਬਦਲ x=40; x+=2; ਵਾਪਸ x;",
        "chained-assign": M % "ਬਦਲ x=1; ਬਦਲ y=2; x=y=42; ਵਾਪਸ x;",
        "tuple-assign": M % "ਬਦਲ x=1; ਬਦਲ y=2; (x, y)=(42, 0); ਵਾਪਸ x;",
        "paren-var-assign": M % "ਬਦਲ x=1; (x)=42; ਵਾਪਸ x;",
        "paren-storage-assign": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗ: [ਪੂਰਨ੩੨; ੪];\n" + M % "ਅਸੁਰੱਖਿਅਤ { (ਗ[0])=42; ਵਾਪਸ ਗ[0]; }",
        "paren-deref-assign": M % "ਬਦਲ x=1; ਰੱਖ r=&ਬਦਲ x; (*r)=42; ਵਾਪਸ x;",
        "paren-field-immutable": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ p=ਬਿੰਦੂ{x:1,y:2}; (p.x)=42; ਵਾਪਸ p.x;",
        "paren-field-type": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n" + M % "ਬਦਲ p=ਬਿੰਦੂ{x:1,y:2}; (p.x)=\"a\"; ਵਾਪਸ p.x;",
        "paren-field-unknown": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n" + M % "ਬਦਲ p=ਬਿੰਦੂ{x:1,y:2}; (p.z)=42; ਵਾਪਸ p.x;",
        "assign-as-expr": M % "ਬਦਲ x=1; ਰੱਖ y=(x=42); ਵਾਪਸ y;",
        # E151: declaration — reserved naam har site te
        # dono-reject, &ਬਦਲ annotation mismatch
        # dono-reject, annot/infer/generic match.
        "decl-annot-ref": M % "ਬਦਲ x=42; ਰੱਖ r: &ਪੂਰਨ੩੨ = &x; ਵਾਪਸ *r;",
        "decl-annot-raw-from-ref": M % "ਬਦਲ x=42; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਪੂਰਨ੩੨ = &x; ਵਾਪਸ *p; }",
        "decl-annot-ref-from-raw": M % "ਬਦਲ x=42; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਰੱਖ r: &ਪੂਰਨ੩੨ = p; ਵਾਪਸ *r; }",
        "decl-shadow-fn-name": "ਕੰਮ ਸਹਾਇਕ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n" + M % "ਰੱਖ ਸਹਾਇਕ=42; ਵਾਪਸ ਸਹਾਇਕ;",
        "decl-generic-annot": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n" + M % "ਰੱਖ d: ਡੱਬਾ<ਪੂਰਨ੩੨> = ਡੱਬਾ<ਪੂਰਨ੩੨>{v:42}; ਵਾਪਸ d.v;",
        "decl-kw-if": M % "ਰੱਖ ਜੇ=42; ਵਾਪਸ ਜੇ;",
        "decl-kw-type": M % "ਰੱਖ ਪੂਰਨ੩੨=42; ਵਾਪਸ ਪੂਰਨ੩੨;",
        "decl-kw-param": "ਕੰਮ ਸਹਾਇਕ(ਜੇ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜੇ; }\n" + M % "ਵਾਪਸ ਸਹਾਇਕ(42);",
        "decl-kw-fn": "ਕੰਮ ਜੇ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਵਾਪਸ ਜੇ();",
        "decl-kw-field": "ਬਣਤਰ ਬਿੰਦੂ { ਜੇ: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ p=ਬਿੰਦੂ{ਜੇ:42}; ਵਾਪਸ p.ਜੇ;",
        "decl-kw-struct": "ਬਣਤਰ ਜੇ { x: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ p=ਜੇ{x:42}; ਵਾਪਸ p.x;",
        "decl-kw-variant": "ਚੋਣ ਨਤੀਜਾ { ਜੇ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n" + M % "ਰੱਖ e=ਨਤੀਜਾ::ਜੇ(42); ਮਿਲਾਨ e { ਜੇ(v) => { ਵਾਪਸ v; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 1; } }",
        "decl-kw-enum": "ਚੋਣ ਜੇ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n" + M % "ਰੱਖ e=ਜੇ::ਕੁਝ(42); ਮਿਲਾਨ e { ਕੁਝ(v) => { ਵਾਪਸ v; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 1; } }",
        "decl-kw-binding": "ਚੋਣ ਨਤੀਜਾ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n" + M % "ਰੱਖ e=ਨਤੀਜਾ::ਕੁਝ(42); ਮਿਲਾਨ e { ਕੁਝ(ਜੇ) => { ਵਾਪਸ ਜੇ; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 1; } }",
        "decl-kw-module": "ਮੋਡੀਊਲ ਜੇ;\n" + M % "ਵਾਪਸ 42;",
        "decl-kw-generic-param": "ਕੰਮ ਪਛਾਣ<ਜੇ>(x: ਜੇ) -> ਜੇ { ਵਾਪਸ x; }\n" + M % "ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(42);",
        "decl-refmut-from-shared": M % "ਬਦਲ x=42; ਰੱਖ r: &ਬਦਲ ਪੂਰਨ੩੨ = &x; ਵਾਪਸ *r;",
        "decl-ref-shared-from-mut": M % "ਬਦਲ x=42; ਰੱਖ r: &ਪੂਰਨ੩੨ = &ਬਦਲ x; ਵਾਪਸ *r;",
        "decl-rawmut-from-shared": M % "ਬਦਲ x=42; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &x; *p=42; ਵਾਪਸ x; }",
        "decl-shadow-same": M % "ਰੱਖ x=1; ਰੱਖ x=42; ਵਾਪਸ x;",
        "decl-no-init": M % "ਬਦਲ x: ਪੂਰਨ੩੨; x=42; ਵਾਪਸ x;",
        "decl-multi-comma": M % "ਰੱਖ x=40, y=2; ਵਾਪਸ x+y;",
        "field-chain-assign": "ਬਣਤਰ ਅੰਦਰ { x: ਪੂਰਨ੩੨ }\nਬਣਤਰ ਬਾਹਰ { a: ਅੰਦਰ }\n" + M % "ਬਦਲ p=ਬਾਹਰ{a: ਅੰਦਰ{x:1}}; p.a.x=42; ਵਾਪਸ p.a.x;",
        # E152: function signature — default ਮੁੱਖ entry
        # signature pakka (param/void/bool/i64/u32/i8/
        # interrupt dono-reject; pehlan emitter accept
        # karda si), ਬਾਹਰੀ decl duplicate param naam
        # match (stage0 naam ignore karda hai), dup
        # param/return-mismatch/void-value/unknown-type/
        # generic-dup/extern-body/dup-fn/call-count
        # dono-reject barkarar.
        "sig-extern-dup-param": "ਬਾਹਰੀ ਕੰਮ ਸਹਾਇਕ(x: ਪੂਰਨ੩੨, x: ਤਰਕ) -> ਪੂਰਨ੩੨;\n" + M % "ਵਾਪਸ 42;",
        "sig-main-public-ok": "ਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        "sig-void-ret-bare": "ਕੰਮ ਸਹਾਇਕ() { ਵਾਪਸ; }\n" + M % "ਸਹਾਇਕ(); ਵਾਪਸ 42;",
        "sig-generic-unused-tparam": "ਕੰਮ ਪਛਾਣ<T>(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }\n" + M % "ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(42);",
        "sig-main-with-param": "ਕੰਮ ਮੁੱਖ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }\n",
        "sig-main-void": "ਕੰਮ ਮੁੱਖ() { }\n",
        "sig-main-bool-ret": "ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { ਵਾਪਸ ਸੱਚ; }\n",
        "sig-main-64-ret": "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੬੪ { ਵਾਪਸ 42; }\n",
        "sig-main-u32-ret": "ਕੰਮ ਮੁੱਖ() -> ਕੁਦਰਤੀ੩੨ { ਵਾਪਸ 42; }\n",
        "sig-main-i8-ret": "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੮ { ਵਾਪਸ 42; }\n",
        "sig-main-interrupt": "ਵਿਘਨ ਕੰਮ ਮੁੱਖ() { }\n",
        "sig-main-public-bad": "ਜਨਤਕ ਕੰਮ ਮੁੱਖ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }\n",
        "sig-dup-param": "ਕੰਮ ਸਹਾਇਕ(x: ਪੂਰਨ੩੨, x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }\n" + M % "ਵਾਪਸ ਸਹਾਇਕ(1, 42);",
        "sig-ret-branch-bad": "ਕੰਮ ਸਹਾਇਕ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਜੇ x>0 { ਵਾਪਸ \"a\"; } ਵਾਪਸ 42; }\n" + M % "ਵਾਪਸ ਸਹਾਇਕ(1);",
        "sig-ret-missing-path": "ਕੰਮ ਸਹਾਇਕ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਜੇ x>0 { ਵਾਪਸ 42; } }\n" + M % "ਵਾਪਸ ਸਹਾਇਕ(1);",
        "sig-void-ret-value": "ਕੰਮ ਸਹਾਇਕ() { ਵਾਪਸ 42; }\n" + M % "ਸਹਾਇਕ(); ਵਾਪਸ 42;",
        "sig-param-unknown-type": "ਕੰਮ ਸਹਾਇਕ(x: ਅਣਜਾਣ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਵਾਪਸ ਸਹਾਇਕ(42);",
        "sig-generic-dup-tparam": "ਕੰਮ ਪਛਾਣ<T, T>(x: T) -> T { ਵਾਪਸ x; }\n" + M % "ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(42);",
        "sig-extern-with-body": "ਬਾਹਰੀ ਕੰਮ ਸਹਾਇਕ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਵਾਪਸ ਸਹਾਇਕ();",
        "sig-dup-fn-def": "ਕੰਮ ਸਹਾਇਕ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\nਕੰਮ ਸਹਾਇਕ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਵਾਪਸ ਸਹਾਇਕ();",
        "sig-call-too-many": "ਕੰਮ ਸਹਾਇਕ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }\n" + M % "ਵਾਪਸ ਸਹਾਇਕ(42, 1);",
        # E153: call site — fnptr signature scalar <=6
        # dono-reject (pehlan emitter accept), fnptr
        # call literal width coercion match, storage
        # element scalar-only dono-reject, arg count/
        # type/method/trailing/named dono-reject.
        "call-fnptr-i64-lit": "ਕੰਮ ਵੇਖੋ(x: ਪੂਰਨ੬੪) -> ਪੂਰਨ੩੨ { ਜੇ x==42 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ(ਪੂਰਨ੬੪) -> ਪੂਰਨ੩੨ = ਵੇਖੋ; ਵਾਪਸ f(42);",
        "call-fnptr-i8-lit": "ਕੰਮ ਵੇਖੋ(x: ਪੂਰਨ੮) -> ਪੂਰਨ੩੨ { ਜੇ x==42 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ(ਪੂਰਨ੮) -> ਪੂਰਨ੩੨ = ਵੇਖੋ; ਵਾਪਸ f(42);",
        "call-fnptr-f32-lit": "ਕੰਮ ਵੇਖੋ(x: ਦਸ਼ਮਲਵ੩੨) -> ਪੂਰਨ੩੨ { ਜੇ x==42.0 { ਵਾਪਸ 42; } ਵਾਪਸ 1; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ(ਦਸ਼ਮਲਵ੩੨) -> ਪੂਰਨ੩੨ = ਵੇਖੋ; ਵਾਪਸ f(42.0);",
        "call-fnptr-6-params": "ਕੰਮ ਛੇ(a: ਪੂਰਨ੩੨,b: ਪੂਰਨ੩੨,c: ਪੂਰਨ੩੨,d: ਪੂਰਨ੩੨,e: ਪੂਰਨ੩੨,f: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a+b+c+d+e+f; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨,ਪੂਰਨ੩੨,ਪੂਰਨ੩੨,ਪੂਰਨ੩੨,ਪੂਰਨ੩੨,ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਛੇ; ਵਾਪਸ f(37,1,1,1,1,1);",
        "call-arg-order": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਪੂਰਨ੩੨; 2];\nਕੰਮ ਨਿਸ਼ਾਨ(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਖ[0]=ਖ[0]*10+v; } ਵਾਪਸ v; }\nਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a+b; }\n" + M % "ਅਸੁਰੱਖਿਅਤ { ਖ[0]=0; ਰੱਖ s=ਜੋੜ(ਨਿਸ਼ਾਨ(1),ਨਿਸ਼ਾਨ(2)); ਜੇ ਖ[0]!=12 { ਵਾਪਸ ਖ[0]; } ਵਾਪਸ 42; }",
        "call-gen-infer-bool": "ਕੰਮ ਪਛਾਣ<T>(x: T) -> T { ਵਾਪਸ x; }\n" + M % "ਜੇ ਪਛਾਣ(ਸੱਚ) { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
        "call-fnptr-text-param": "ਕੰਮ ਲੰਬਾਈ(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ(ਲਿਖਤ) -> ਪੂਰਨ੩੨ = ਲੰਬਾਈ; ਵਾਪਸ f(\"a\");",
        "call-fnptr-struct-param": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਕੰਮ ਮੁੱਲ(p: ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ(ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ = ਮੁੱਲ; ਵਾਪਸ f(ਬਿੰਦੂ{x:42});",
        "call-fnptr-enum-param": "ਚੋਣ ਨਤੀਜਾ { ਕੁਝ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\nਕੰਮ ਮੁੱਲ(e: ਨਤੀਜਾ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ(ਨਤੀਜਾ) -> ਪੂਰਨ੩੨ = ਮੁੱਲ; ਵਾਪਸ f(ਨਤੀਜਾ::ਕੁਝ(1));",
        "call-fnptr-ref-param": "ਕੰਮ ਵੇਖੋ(r: &ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *r; }\n" + M % "ਬਦਲ x=42; ਰੱਖ f: ਕੰਮਪਤਾ(&ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਵੇਖੋ; ਵਾਪਸ f(&x);",
        "call-fnptr-text-ret": "ਕੰਮ ਨਾਮ() -> ਲਿਖਤ { ਵਾਪਸ \"a\"; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ() -> ਲਿਖਤ = ਨਾਮ; ਲਿਖੋ(f()); ਵਾਪਸ 42;",
        "call-fnptr-struct-ret": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਕੰਮ ਬਣਾਓ() -> ਬਿੰਦੂ { ਵਾਪਸ ਬਿੰਦੂ{x:42}; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ() -> ਬਿੰਦੂ = ਬਣਾਓ; ਵਾਪਸ f().x;",
        "call-fnptr-7-params": "ਕੰਮ ਸੱਤ(a: ਪੂਰਨ੩੨,b: ਪੂਰਨ੩੨,c: ਪੂਰਨ੩੨,d: ਪੂਰਨ੩੨,e: ਪੂਰਨ੩੨,f: ਪੂਰਨ੩੨,g: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a+b+c+d+e+f+g; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨,ਪੂਰਨ੩੨,ਪੂਰਨ੩੨,ਪੂਰਨ੩੨,ਪੂਰਨ੩੨,ਪੂਰਨ੩੨,ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਸੱਤ; ਵਾਪਸ f(36,1,1,1,1,1,1);",
        "call-storage-fnptr-elem": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਕੰਮਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨; 2];\n" + M % "ਵਾਪਸ 42;",
        "call-storage-struct-elem": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [ਬਿੰਦੂ; 2];\n" + M % "ਵਾਪਸ 42;",
        "call-storage-ref-elem": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ: [&ਪੂਰਨ੩੨; 2];\n" + M % "ਵਾਪਸ 42;",
        "call-method-style": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਕੰਮ ਮੁੱਲ(p: ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x; }\n" + M % "ਰੱਖ p=ਬਿੰਦੂ{x:42}; ਵਾਪਸ p.ਮੁੱਲ();",
        "call-trailing-comma": "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a+b; }\n" + M % "ਵਾਪਸ ਜੋੜ(40,2,);",
        "call-named-arg": "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a+b; }\n" + M % "ਵਾਪਸ ਜੋੜ(a: 40, b: 2);",
        "call-too-few": "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a+b; }\n" + M % "ਵਾਪਸ ਜੋੜ(42);",
        "call-type-pos2": "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a+b; }\n" + M % "ਵਾਪਸ ਜੋੜ(40,\"a\");",
        # E156: operator precedence/associativity —
        # shift add ton tight, bitwise comparison ton
        # tight (C ton alag, stage0 v0.3), eq rel ton
        # hethaan left-assoc, chained rel dono-reject,
        # ! unary, neg chain, block comment, generic
        # naam shadow < comparison.
        "op-prec-shift-add": M % "ਬਦਲ a=1; ਬਦਲ b=2; ਬਦਲ c=1; ਜੇ a<<b+c==5 { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-prec-and-add": M % "ਬਦਲ a=12; ਬਦਲ b=10; ਬਦਲ c=1; ਜੇ a&b+c==8 { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-prec-bitwise-cmp": M % "ਬਦਲ a=12; ਬਦਲ b=10; ਬਦਲ c=8; ਜੇ a&b==c { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-prec-and-or": M % "ਬਦਲ a=1; ਬਦਲ b=2; ਬਦਲ c=3; ਬਦਲ d=4; ਜੇ a<b||c<d&&ਝੂਠ { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-assoc-sub": M % "ਬਦਲ a=10; ਬਦਲ b=3; ਬਦਲ c=2; ਜੇ a-b-c==5 { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-assoc-div": M % "ਬਦਲ a=100; ਬਦਲ b=5; ਬਦਲ c=2; ਜੇ a/b/c==10 { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-assoc-shift": M % "ਬਦਲ a=1; ਬਦਲ b=2; ਬਦਲ c=1; ਜੇ a<<b<<c==8 { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-cmp-eq-bool": M % "ਬਦਲ a=1; ਬਦਲ b=2; ਜੇ a<b==ਸੱਚ { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-eq-cmp": M % "ਬਦਲ a=1; ਬਦਲ b=2; ਜੇ ਸੱਚ==a<b { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-eq-chain": M % "ਬਦਲ a=1; ਬਦਲ b=1; ਜੇ a==b==ਸੱਚ==ਸੱਚ { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-cmp-eq-cmp": M % "ਬਦਲ a=1; ਬਦਲ b=2; ਬਦਲ c=4; ਬਦਲ d=3; ਜੇ a<b==c<d { ਵਾਪਸ 7; } ਵਾਪਸ 42;",
        "op-text-lt-eq": M % "ਜੇ \"a\"<\"b\"==ਸੱਚ { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-neg-neg": M % "ਬਦਲ a=42; ਵਾਪਸ - -a;",
        "op-neg-tilde": M % "ਬਦਲ a=41; ਵਾਪਸ -~a;",
        "op-neg-deref": M % "ਬਦਲ x=10; ਰੱਖ r=&x; ਵਾਪਸ -*r+52;",
        "op-neg-space-lit": M % "ਵਾਪਸ - 42 + 84;",
        "op-block-comment": M % "ਬਦਲ a=40; ਵਾਪਸ a /*x*/ + 2;",
        "op-neg-block-comment": M % "ਵਾਪਸ - /*x*/ 42 + 84;",
        "op-not-paren-cmp": M % "ਬਦਲ a=1; ਬਦਲ b=2; ਜੇ !(a<b) { ਵਾਪਸ 7; } ਵਾਪਸ 42;",
        "op-paren-cmp-eq": M % "ਬਦਲ a=1; ਬਦਲ b=2; ਜੇ (a<b)==ਸੱਚ { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-gen-shadow-lt": "ਕੰਮ ਪਛਾਣ<T>(x: T) -> T { ਵਾਪਸ x; }\n" + M % "ਬਦਲ ਪਛਾਣ=1; ਜੇ ਪਛਾਣ<2 { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-gen-shadow-nested": "ਕੰਮ ਪਛਾਣ<T>(x: T) -> T { ਵਾਪਸ x; }\nਕੰਮ ਦੂਜਾ<T>(x: T) -> T { ਵਾਪਸ x; }\n" + M % "ਬਦਲ ਪਛਾਣ=1; ਬਦਲ c=3; ਬਦਲ d=2; ਜੇ ਪਛਾਣ<2 && ਦੂਜਾ<ਪੂਰਨ੩੨>(1)==1 && c>d { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-gen-shadow-param": "ਕੰਮ ਪਛਾਣ<T>(x: T) -> T { ਵਾਪਸ x; }\nਕੰਮ ਵੇਖੋ(ਪਛਾਣ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਜੇ ਪਛਾਣ<2 { ਵਾਪਸ 42; } ਵਾਪਸ 7; }\n" + M % "ਵਾਪਸ ਵੇਖੋ(1);",
        "op-chain-lt": M % "ਬਦਲ a=1; ਬਦਲ b=2; ਬਦਲ c=3; ਜੇ a<b<c { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-not-int-cmp": M % "ਬਦਲ a=1; ਬਦਲ b=2; ਜੇ !a<b { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-not-int-eq": M % "ਬਦਲ a=1; ਬਦਲ b=0; ਜੇ !a==b { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "op-unary-plus": M % "ਬਦਲ a=42; ਵਾਪਸ +a;",
        "op-pow": M % "ਬਦਲ a=2; ਬਦਲ b=3; ਵਾਪਸ a**b;",
        # E157: lexer — comment blank preprocess,
        # formfeed/CR, underscore number, identifier
        # charset, raw deref unsafe check.
        "lex-block-between-kw":
            "ਕੰਮ/*c*/ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        "lex-block-brace": M % "/* } { */ ਵਾਪਸ 42;",
        "lex-block-quote": "/* \"abc */\n" + M % "ਵਾਪਸ 42;",
        "lex-block-generic-call":
            "ਕੰਮ ਪਛਾਣ<T>(x: T) -> T { ਵਾਪਸ x; }\n"
            + M % "ਵਾਪਸ ਪਛਾਣ/*c*/<ਪੂਰਨ੩੨>(42);",
        "lex-block-in-string":
            M % "ਲਿਖੋ(\"/*x*/\\n\"); ਵਾਪਸ 42;",
        "lex-formfeed": "ਕੰਮ\x0cਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ\x0c42; }\n",
        "lex-cr-line-comment":
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { //c\rਵਾਪਸ 42; }\n",
        "lex-underscore-int": M % "ਵਾਪਸ 4_2;",
        "lex-underscore-hex": M % "ਵਾਪਸ 0x2_a;",
        "lex-underscore-bin": M % "ਵਾਪਸ 0b1010_10;",
        "lex-underscore-float":
            M % "ਰੱਖ x: ਦਸ਼ਮਲਵ੬੪ = 4_2.5_5; ਜੇ x > 42.0 { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "lex-underscore-gurmukhi": M % "ਵਾਪਸ ੪_੨;",
        "lex-underscore-storage":
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ g: [ਪੂਰਨ੩੨; 4_2];\n"
            + M % "ਅਸੁਰੱਖਿਅਤ { g[41] = 42; ਵਾਪਸ g[41]; }",
        "lex-ident-iri": M % "ਰੱਖ ੲ: ਪੂਰਨ੩੨ = 42; ਵਾਪਸ ੲ;",
        "lex-ident-onkar": M % "ਰੱਖ ੴ: ਪੂਰਨ੩੨ = 42; ਵਾਪਸ ੴ;",
        "lex-ident-normalize": M % "ਰੱਖ ਲ਼: ਪੂਰਨ੩੨ = 42; ਵਾਪਸ ਲ਼;",
        "lex-raw-deref-unsafe":
            M % "ਬਦਲ x=42; ਰੱਖ p: *ਪੂਰਨ੩੨ = &x; ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ *p; }",
        "lex-block-unterminated":
            M % "ਵਾਪਸ 42;" + "/* band nahi",
        "lex-ident-devanagari":
            M % "ਰੱਖ नाम: ਪੂਰਨ੩੨ = 42; ਵਾਪਸ नाम;",
        "lex-ident-emoji":
            M % "ਰੱਖ x\U0001f600: ਪੂਰਨ੩੨ = 42; ਵਾਪਸ x\U0001f600;",
        "lex-ident-mixed":
            M % "ਰੱਖ xਨਾਮ: ਪੂਰਨ੩੨ = 42; ਵਾਪਸ xਨਾਮ;",
        "lex-ident-combining-start":
            M % "ਰੱਖ \u0a02x: ਪੂਰਨ੩੨ = 42; ਵਾਪਸ \u0a02x;",
        "lex-underscore-double": M % "ਵਾਪਸ 4__2;",
        "lex-underscore-trailing": M % "ਵਾਪਸ 42_;",
        "lex-underscore-after-0x": M % "ਵਾਪਸ 0x_2a;",
        "lex-raw-deref-outside":
            M % "ਬਦਲ x=42; ਰੱਖ p: *ਪੂਰਨ੩੨ = &x; ਵਾਪਸ *p;",
        "lex-raw-deref-assign-outside":
            M % "ਬਦਲ x=1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; *p = 42; ਵਾਪਸ x;",
        "lex-bom": "\ufeff" + M % "ਵਾਪਸ 42;",
        # E159: numeric literal gehara — f32 overflow,
        # int-to-float u64 limit, leading zero, char '"'.
        "num-f32-max":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = 3.4028234663852886e38; ਜੇ a == a { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "num-f32-midpoint":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = 3.4028234663852887e38; ਜੇ a == a { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "num-char-dquote":
            M % "ਰੱਖ c: ਅੱਖਰ = '\"'; ਵਾਪਸ 42;",
        "num-char-dquote-string":
            M % "ਰੱਖ c: ਅੱਖਰ = '\"'; ਲਿਖੋ(\"x\\n\"); ਜੇ c == '\"' { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "num-leading-zero-long":
            M % "ਵਾਪਸ 00000000000000000000042;",
        "num-leading-zero-i8":
            M % "ਰੱਖ a: ਪੂਰਨ੮ = 000127; ਵਾਪਸ 42;",
        "num-leading-zero-u64":
            M % "ਰੱਖ a: ਕੁਦਰਤੀ੬੪ = 00018446744073709551615; ਵਾਪਸ 42;",
        "num-gurmukhi-float":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = ੪੨.੫; ਜੇ a > 42.0 { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "num-exp-dot":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 1.5e3; ਜੇ a == 1500.0 { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "num-int-to-f64-u64max":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 18446744073709551615; ਵਾਪਸ 42;",
        "num-hex-to-f64-u64max":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 0xFFFFFFFFFFFFFFFF; ਵਾਪਸ 42;",
        "num-underscore-before-exp":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 1.0_e10; ਜੇ a > 0.0 { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "num-char-ubrace":
            M % "ਰੱਖ c: ਅੱਖਰ = '\\u{41}'; ਜੇ c == 'A' { ਵਾਪਸ 42; } ਵਾਪਸ 7;",
        "num-f32-over":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = 3.4028235e38; ਵਾਪਸ 42;",
        "num-f32-neg-over":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = -3.4028235e38; ਵਾਪਸ 42;",
        "num-int-to-f64-over":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 18446744073709551616; ਵਾਪਸ 42;",
        "num-hex-to-f64-over":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 0x10000000000000000; ਵਾਪਸ 42;",
        "num-exp-no-dot":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 1e2; ਵਾਪਸ 42;",
        "num-dot5":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = .5; ਵਾਪਸ 42;",
        "num-5dot":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 5.; ਵਾਪਸ 42;",
        "num-suffix": M % "ਵਾਪਸ 42i32;",
        "num-hex-float":
            M % "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 0x1p4; ਵਾਪਸ 42;",
        "num-char-x-escape":
            M % "ਰੱਖ c: ਅੱਖਰ = '\\x41'; ਵਾਪਸ 42;",
        "num-mixed-digit": M % "ਵਾਪਸ 4੨;",
        # v0.12-36 raw pointer to plain ਬਣਤਰ/ਲਿਖਤ:
        # address-of/deref whole-value/arithmetic sirf
        # unsafe vich match; droppable/ਸੀਬਣਤਰ/ਚੋਣ/ref
        # inner, unsafe-bahar address/deref/arithmetic,
        # shared write, immutable &ਬਦਲ, fresh-address
        # return dono-reject. Safe &ਬਣਤਰ/&ਲਿਖਤ borrow-text/
        # borrow-struct vich haje vi reject hai.
        "raw-struct-ptr": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n" + M % "ਬਦਲ b=ਬਿੰਦੂ{x:40,y:1}; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ=&ਬਦਲ b; ਰੱਖ q: *ਬਿੰਦੂ=p; ਜੇ q==ਖਾਲੀਪਤਾ { ਵਾਪਸ 1; } *p=ਬਿੰਦੂ{x:40,y:2}; ਰੱਖ r=p+1; ਰੱਖ v=*(r-1); ਵਾਪਸ v.x+v.y; }",
        # *ਬਦਲ T -> *T downgrade assign/arg vich vi (bind
        # raw-struct-ptr vich hai); upgrade dono-reject.
        "raw-struct-ptr-downgrade": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\nਕੰਮ ਵੇਖੋ(p: *ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v=*p; ਵਾਪਸ v.x+v.y; } }\n" + M % "ਬਦਲ b=ਬਿੰਦੂ{x:40,y:2}; ਬਦਲ q: *ਬਿੰਦੂ=ਖਾਲੀਪਤਾ; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ=&ਬਦਲ b; q=p; ਜੇ q==ਖਾਲੀਪਤਾ { ਵਾਪਸ 1; } ਵਾਪਸ ਵੇਖੋ(p); }",
        "raw-struct-ptr-upgrade": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ q: *ਬਿੰਦੂ=ਖਾਲੀਪਤਾ; ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ=q; ਵਾਪਸ 42;",
        "raw-text-ptr": M % "ਬਦਲ t=\"ਅ\"; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਲਿਖਤ=&ਬਦਲ t; *p=\"ਪੰ\"; ਰੱਖ u=*p; ਜੇ ਲੰਬਾਈ(u)!=6 { ਵਾਪਸ 1; } ਜੇ t!=\"ਪੰ\" { ਵਾਪਸ 2; } ਵਾਪਸ 42; }",
        "raw-struct-param": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\nਕੰਮ ਲਿਖੋ(p: *ਬਦਲ ਬਿੰਦੂ, v: ਬਿੰਦੂ) { ਅਸੁਰੱਖਿਅਤ { *p=v; } }\n" + M % "ਬਦਲ b=ਬਿੰਦੂ{x:1,y:1}; ਅਸੁਰੱਖਿਅਤ { ਲਿਖੋ(&ਬਦਲ b, ਬਿੰਦੂ{x:40,y:2}); } ਵਾਪਸ b.x+b.y;",
        "raw-struct-field": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\nਬਣਤਰ ਧਾਰਕ { p: *ਬਦਲ ਬਿੰਦੂ }\n" + M % "ਬਦਲ b=ਬਿੰਦੂ{x:40,y:1}; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ h=ਧਾਰਕ{p: &ਬਦਲ b}; ਰੱਖ p=h.p; *p=ਬਿੰਦੂ{x:40,y:2}; } ਵਾਪਸ b.x+b.y;",
        "raw-text-null-arith": M % "ਬਦਲ t=\"ਅ\"; ਰੱਖ n: *ਲਿਖਤ=ਖਾਲੀਪਤਾ; ਜੇ n!=ਖਾਲੀਪਤਾ { ਵਾਪਸ 1; } ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਲਿਖਤ=&ਬਦਲ t; ਰੱਖ r=p+1; ਰੱਖ u=*(r-1); ਜੇ ਲੰਬਾਈ(u)!=3 { ਵਾਪਸ 2; } ਵਾਪਸ 42; }",
        "raw-struct-assign-addr": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n" + M % "ਬਦਲ b=ਬਿੰਦੂ{x:40,y:1}; ਬਦਲ p: *ਬਦਲ ਬਿੰਦੂ=ਖਾਲੀਪਤਾ; ਅਸੁਰੱਖਿਅਤ { p=&ਬਦਲ b; *p=ਬਿੰਦੂ{x:40,y:2}; } ਵਾਪਸ b.x+b.y;",
        "raw-enum-payload-ptr": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\nਚੋਣ ਪਤਾ { ਕੁਝ(*ਬਦਲ ਬਿੰਦੂ), ਕੁਝਨਹੀਂ }\n" + M % "ਬਦਲ b=ਬਿੰਦੂ{x:40,y:1}; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ e=ਪਤਾ::ਕੁਝ(&ਬਦਲ b); ਮਿਲਾਨ e { ਕੁਝ(p) => { *p=ਬਿੰਦੂ{x:40,y:2}; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 1; } } } ਵਾਪਸ b.x+b.y;",
        "raw-struct-compare-addr": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਬਦਲ b=ਬਿੰਦੂ{x:42}; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ=&ਬਦਲ b; ਜੇ p==&ਬਦਲ b { ਵਾਪਸ 42; } ਵਾਪਸ 1; }",
        # Reject helper ਮੁੱਖ ton call hunde ne: non-strict
        # emitter E74 dead-helper elimination naal uncalled
        # body skip karda hai (strict driver saare check
        # karda hai), is layi call bina dono-reject nahi banda.
        "raw-enum-inner": "ਚੋਣ ਹਾਲਤ { ਚਾਲੂ(ਪੂਰਨ੩੨), ਬੰਦ }\nਕੰਮ ਵੇਖੋ(p: *ਬਦਲ ਹਾਲਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਵਾਪਸ 42;",
        "raw-drop-inner": "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਕੰਮ ਵੇਖੋ(p: *ਬਦਲ ਸਾਧਨ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {}\n" + M % "ਵਾਪਸ 42;",
        "raw-cstruct-inner": "ਸੀਬਣਤਰ ਜੋੜੀ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\nਕੰਮ ਵੇਖੋ(p: *ਬਦਲ ਜੋੜੀ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਵਾਪਸ 42;",
        "raw-ref-inner": "ਕੰਮ ਵੇਖੋ(p: *ਬਦਲ &ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n" + M % "ਵਾਪਸ 42;",
        "raw-struct-addr-outside-unsafe": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਬਦਲ b=ਬਿੰਦੂ{x:42}; ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ=&ਬਦਲ b; ਵਾਪਸ 42;",
        "raw-text-addr-outside-unsafe": M % "ਬਦਲ t=\"ਅ\"; ਰੱਖ p: *ਬਦਲ ਲਿਖਤ=&ਬਦਲ t; ਵਾਪਸ 42;",
        "raw-struct-deref-outside-unsafe": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਕੰਮ ਵੇਖੋ(p: *ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਰੱਖ v=*p; ਵਾਪਸ v.x; }\n" + M % "ਵਾਪਸ ਵੇਖੋ(ਖਾਲੀਪਤਾ);",
        "raw-struct-shared-write": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਕੰਮ ਭਰੋ(p: *ਬਿੰਦੂ) { ਅਸੁਰੱਖਿਅਤ { *p=ਬਿੰਦੂ{x:42}; } }\n" + M % "ਭਰੋ(ਖਾਲੀਪਤਾ); ਵਾਪਸ 42;",
        "raw-struct-return-addr": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਕੰਮ ਬਣਾਓ() -> *ਬਦਲ ਬਿੰਦੂ { ਬਦਲ b=ਬਿੰਦੂ{x:42}; ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ &ਬਦਲ b; } }\n" + M % "ਰੱਖ q: *ਬਦਲ ਬਿੰਦੂ=ਬਣਾਓ(); ਵਾਪਸ 42;",
        "raw-drop-addr": "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {}\n" + M % "ਬਦਲ a=ਸਾਧਨ{ਮੁੱਲ:42}; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਸਾਧਨ=&ਬਦਲ a; } ਵਾਪਸ 42;",
        "raw-struct-immutable-mut": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ b=ਬਿੰਦੂ{x:42}; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ=&ਬਦਲ b; } ਵਾਪਸ 42;",
        "raw-struct-arith-outside-unsafe": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਕੰਮ ਅੱਗੇ(p: *ਬਿੰਦੂ) -> *ਬਿੰਦੂ { ਵਾਪਸ p+1; }\n" + M % "ਰੱਖ q: *ਬਿੰਦੂ=ਅੱਗੇ(ਖਾਲੀਪਤਾ); ਵਾਪਸ 42;",
        # v0.12-38 ਜਾਂਚਬਦਲੀ pointer cast: exclusive raw
        # <-> exclusive raw ate exclusive raw <->
        # ਕੁਦਰਤੀਆਕਾਰ, sirf unsafe vich match; unsafe-bahar,
        # shared source/target, i64 forge, ptr->i32,
        # droppable inner, bina-context dono-reject.
        "ptr-cast-struct": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮>=ਯਾਦਵੰਡ(8); ਮਿਲਾਨ r { ਕੁਝ(p) => { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q: *ਬਦਲ ਬਿੰਦੂ=ਜਾਂਚਬਦਲੀ(p); *q=ਬਿੰਦੂ{x:40,y:2}; ਰੱਖ v=*q; ਰੱਖ raw: *ਬਦਲ ਕੁਦਰਤੀ੮=ਜਾਂਚਬਦਲੀ(q); ਯਾਦਛੱਡੋ(raw); ਵਾਪਸ v.x+v.y; } } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 1; } }",
        "ptr-cast-text": M % "ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮>=ਯਾਦਵੰਡ(16); ਮਿਲਾਨ r { ਕੁਝ(p) => { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q: *ਬਦਲ ਲਿਖਤ=ਜਾਂਚਬਦਲੀ(p); *q=\"ਪੰ\"; ਰੱਖ u=*q; ਰੱਖ raw: *ਬਦਲ ਕੁਦਰਤੀ੮=ਪਰਖਬਦਲੀ(q); ਯਾਦਛੱਡੋ(raw); ਜੇ ਲੰਬਾਈ(u)!=6 { ਵਾਪਸ 1; } ਵਾਪਸ 42; } } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 2; } }",
        "ptr-cast-usize": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n" + M % "ਬਦਲ b=ਬਿੰਦੂ{x:40,y:2}; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ=&ਬਦਲ b; ਰੱਖ bits: ਕੁਦਰਤੀਆਕਾਰ=ਜਾਂਚਬਦਲੀ(p); ਜੇ bits==0 { ਵਾਪਸ 1; } ਰੱਖ q: *ਬਦਲ ਬਿੰਦੂ=ਜਾਂਚਬਦਲੀ(bits); ਰੱਖ v=*q; ਵਾਪਸ v.x+v.y; }",
        "ptr-cast-outside-unsafe": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\nਕੰਮ ਬਦਲੋ(p: *ਬਦਲ ਕੁਦਰਤੀ੮) -> *ਬਦਲ ਬਿੰਦੂ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p); }\n" + M % "ਰੱਖ q: *ਬਦਲ ਬਿੰਦੂ=ਬਦਲੋ(ਖਾਲੀਪਤਾ); ਵਾਪਸ 42;",
        "ptr-cast-shared-source": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ p: *ਬਿੰਦੂ=ਖਾਲੀਪਤਾ; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q: *ਬਦਲ ਬਿੰਦੂ=ਜਾਂਚਬਦਲੀ(p); } ਵਾਪਸ 42;",
        "ptr-cast-shared-target": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ=ਖਾਲੀਪਤਾ; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q: *ਬਿੰਦੂ=ਜਾਂਚਬਦਲੀ(p); } ਵਾਪਸ 42;",
        "ptr-cast-i64-forge": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ n: ਪੂਰਨ੬੪=0; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q: *ਬਦਲ ਬਿੰਦੂ=ਜਾਂਚਬਦਲੀ(n); } ਵਾਪਸ 42;",
        "ptr-cast-ptr-to-i32": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n" + M % "ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ=ਖਾਲੀਪਤਾ; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ n: ਪੂਰਨ੩੨=ਜਾਂਚਬਦਲੀ(p); } ਵਾਪਸ 42;",
        "ptr-cast-drop-inner": "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ }\nਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {}\n" + M % "ਰੱਖ p: *ਬਦਲ ਕੁਦਰਤੀ੮=ਖਾਲੀਪਤਾ; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q: *ਬਦਲ ਸਾਧਨ=ਜਾਂਚਬਦਲੀ(p); } ਵਾਪਸ 42;",
        "ptr-cast-no-context": M % "ਰੱਖ p: *ਬਦਲ ਕੁਦਰਤੀ੮=ਖਾਲੀਪਤਾ; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q=ਜਾਂਚਬਦਲੀ(p); } ਵਾਪਸ 42;",
    }
    bor_reject = {"mut-use-after-move", "mut-shared-conflict",
                  "shared-then-mut", "mut-two",
                  "dangling-return", "dangling-var",
                  "struct-field", "struct-field-mut",
                  "immutable-mut", "immutable-param-mut",
                  "shared-write", "assign-through-direct",
                  "mut-param-twice", "borrow-text",
                  "borrow-struct", "borrow-enum",
                  "borrow-temp", "borrow-expr",
                  "nested-borrow", "borrow-storage",
                  "arg-conflict-mut", "arg-conflict-mixed",
                  "arg-reborrow-conflict",
                  "held-shared-write", "write-while-mut-held",
                  "copy-shared-write", "reborrow-mut-held",
                  "reborrow-shared-mut-use", "reborrow-two-held",
                  "reborrow-parent-call",
                  "param-reborrow-parent-use",
                  "assign-parent-child-held",
                  "assign-mut-borrow-write",
                  "return-reborrow-local", "return-copy-borrow",
                  "struct-ref-fields", "enum-two-ref-payload",
                  "storage-ref-elem", "match-arm-held-mut",
                  "held-shared-deref-temp-mut",
                  "self-assign-mut-use", "self-assign-drop-use",
                  "self-assign-dma-use", "branch-both-move",
                  "match-both-arms-move",
                  "drop-branch-use-after", "dma-complete-twice",
                  "two-args-same-mut", "eval-drop-use",
                  "drop-loop-owner", "drop-temp-statement",
                  "drop-call-temp-statement",
                  "drop-storage-elem", "drop-two-params",
                  "drop-no-params", "drop-return-type",
                  "drop-struct-field", "drop-enum-payload",
                  "bare-empty", "bare-lit-assign",
                  "bare-unknown", "drop-paren-statement",
                  "compound-assign", "chained-assign",
                  "tuple-assign", "paren-var-assign",
                  "paren-storage-assign",
                  "paren-deref-assign",
                  "paren-field-immutable",
                  "paren-field-type", "paren-field-unknown",
                  "assign-as-expr", "field-chain-assign",
                  "decl-kw-if", "decl-kw-type",
                  "decl-kw-param", "decl-kw-fn",
                  "decl-kw-field", "decl-kw-struct",
                  "decl-kw-variant", "decl-kw-enum",
                  "decl-kw-binding", "decl-kw-module",
                  "decl-kw-generic-param",
                  "decl-refmut-from-shared",
                  "decl-ref-shared-from-mut",
                  "decl-rawmut-from-shared",
                  "decl-shadow-same", "decl-no-init",
                  "decl-multi-comma",
                  "sig-main-with-param", "sig-main-void",
                  "sig-main-bool-ret", "sig-main-64-ret",
                  "sig-main-u32-ret", "sig-main-i8-ret",
                  "sig-main-interrupt", "sig-main-public-bad",
                  "sig-dup-param", "sig-ret-branch-bad",
                  "sig-ret-missing-path", "sig-void-ret-value",
                  "sig-param-unknown-type",
                  "sig-generic-dup-tparam",
                  "sig-extern-with-body", "sig-dup-fn-def",
                  "sig-call-too-many",
                  "call-fnptr-text-param",
                  "call-fnptr-struct-param",
                  "call-fnptr-enum-param",
                  "call-fnptr-ref-param",
                  "call-fnptr-text-ret",
                  "call-fnptr-struct-ret",
                  "call-fnptr-7-params",
                  "call-storage-fnptr-elem",
                  "call-storage-struct-elem",
                  "call-storage-ref-elem",
                  "call-method-style", "call-trailing-comma",
                  "call-named-arg", "call-too-few",
                  "call-type-pos2",
                  "op-chain-lt", "op-not-int-cmp",
                  "op-not-int-eq", "op-unary-plus",
                  "op-pow",
                  "lex-block-unterminated",
                  "lex-ident-devanagari", "lex-ident-emoji",
                  "lex-ident-mixed",
                  "lex-ident-combining-start",
                  "lex-underscore-double",
                  "lex-underscore-trailing",
                  "lex-underscore-after-0x",
                  "lex-raw-deref-outside",
                  "lex-raw-deref-assign-outside", "lex-bom",
                  "num-f32-over", "num-f32-neg-over",
                  "num-int-to-f64-over",
                  "num-hex-to-f64-over", "num-exp-no-dot",
                  "num-dot5", "num-5dot", "num-suffix",
                  "num-hex-float", "num-char-x-escape",
                  "num-mixed-digit",
                  "raw-enum-inner", "raw-drop-inner",
                  "raw-cstruct-inner", "raw-ref-inner",
                  "raw-struct-addr-outside-unsafe",
                  "raw-text-addr-outside-unsafe",
                  "raw-struct-deref-outside-unsafe",
                  "raw-struct-shared-write",
                  "raw-struct-return-addr", "raw-drop-addr",
                  "raw-struct-immutable-mut",
                  "raw-struct-arith-outside-unsafe",
                  "raw-struct-ptr-upgrade",
                  "ptr-cast-outside-unsafe",
                  "ptr-cast-shared-source",
                  "ptr-cast-shared-target",
                  "ptr-cast-i64-forge",
                  "ptr-cast-ptr-to-i32",
                  "ptr-cast-drop-inner",
                  "ptr-cast-no-context"}
    def _synth_bor_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-bor_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"borrow/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"borrow/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"borrow/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"borrow/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in bor_reject:
                mismatches.append(f"borrow/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_bor_cases, bor_cases.items()))


    # E106 synthetic dialect alias edge: har emitter-relevant
    # alias (GLOSSARY + parser/check reserved list) ik chhota
    # program stage0 vs emitter exit+stdout. Type digit alias
    # (ਪੂਰਨ8..ਦਸ਼ਮਲਵ64), ਢਾਂਚਾ/ਚੁਣਾਅ/ਚੁਣੋ/ਸੀਢਾਂਚਾ+ਮਾਪ/ਥਾਂ,
    # ਪਰਖਬਦਲੀ, ਗੁਣਾਜੋੜ(ੋ), ਛੋਟਾ/ਵੱਡਾ, ਦਲੀਲਾਂਗਿਣਤੀ,
    # ਫਾਈਲਪੜ੍ਹ/ਫਾਈਲਲਿਖ, ਹਿੱਸਾ/ਖੋਜੋ/ਸ਼ੁਰੂਆਤ/ਅੰਤਵਿੱਚ/
    # ਅੱਖਰਾਂਦੀਗਿਣਤੀ, atomic/order/fence alias, ਕਾਰਜਪਤਾ,
    # ਬਾਹਰਲਾ, ਛੱਡੋ, ਵਿਘਨ, thread alias, nukta decomposed/
    # precomposed identifier match; Roman/Devanagari keyword
    # dono-reject (formal grammar Gurmukhi, GLOSSARY rule),
    # mixed-digits dono-reject. Bug fix: ਦਲੀਲਾਂਗਿਣਤੀ,
    # ਫਾਈਲਪੜ੍ਹ ate ਕਾਰਜਪਤਾ alias emitter reject karda si,
    # hun stage0 barabar; user-declared alias naam jeetda hai.
    # Alloc/quota/volatile/register/DMA/partition/prefetch
    # alias known-gap ne (canonical vi emitter vich nahi,
    # dooja worker), script print karda hai.
    dia_cases = {
     "type-i8-ascii": M%"ਰੱਖ x: ਪੂਰਨ8 = 42; ਜੇ x!=42 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "type-i16-ascii": M%"ਰੱਖ x: ਪੂਰਨ16 = 42; ਜੇ x!=42 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "type-i32-ascii": M%"ਰੱਖ x: ਪੂਰਨ32 = 42; ਵਾਪਸ x;",
     "type-i64-ascii": M%"ਰੱਖ x: ਪੂਰਨ64 = 42; ਜੇ x!=42 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "type-u8-ascii": M%"ਰੱਖ x: ਕੁਦਰਤੀ8 = 42; ਜੇ x!=42 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "type-u16-ascii": M%"ਰੱਖ x: ਕੁਦਰਤੀ16 = 42; ਜੇ x!=42 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "type-u32-ascii": M%"ਰੱਖ x: ਕੁਦਰਤੀ32 = 42; ਜੇ x!=42 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "type-u64-ascii": M%"ਰੱਖ x: ਕੁਦਰਤੀ64 = 42; ਜੇ x!=42 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "type-f32-ascii": M%"ਰੱਖ x: ਦਸ਼ਮਲਵ32 = 42.0; ਜੇ x!=42.0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "type-f64-ascii": M%"ਰੱਖ x: ਦਸ਼ਮਲਵ64 = 42.0; ਜੇ x!=42.0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "struct-alias": "ਢਾਂਚਾ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n"+M%"ਰੱਖ p=ਬਿੰਦੂ { x: 42 }; ਵਾਪਸ p.x;",
     "enum-match-alias": "ਚੁਣਾਅ ਹਾਲਤ { ਚਾਲੂ(ਪੂਰਨ੩੨), ਬੰਦ }\n"+M%"ਰੱਖ h=ਹਾਲਤ::ਚਾਲੂ(42); ਚੁਣੋ h { ਚਾਲੂ(v) => { ਵਾਪਸ v; } ਬੰਦ => { ਵਾਪਸ 0; } }",
     "cstruct-alias": "ਸੀਢਾਂਚਾ ਜੋੜੀ { x: ਪੂਰਨ੮, y: ਪੂਰਨ੩੨ }\n"+M%"ਜੇ ਮਾਪ(ਜੋੜੀ) != 8 { ਵਾਪਸ 1; } ਜੇ ਥਾਂ(ਜੋੜੀ, y) != 4 { ਵਾਪਸ 2; } ਵਾਪਸ 42;",
     "checked-alias": M%"ਰੱਖ x: ਪੂਰਨ੮ = ਪਰਖਬਦਲੀ(42); ਜੇ x!=42 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "fma-alias": M%"ਰੱਖ x: ਦਸ਼ਮਲਵ੬੪ = ਗੁਣਾਜੋੜ(2.0, 20.0, 2.0); ਜੇ x!=42.0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "fma-alias2": M%"ਰੱਖ x: ਦਸ਼ਮਲਵ੬੪ = ਗੁਣਾਜੋੜੋ(2.0, 20.0, 2.0); ਜੇ x!=42.0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "minmax-alias": M%"ਵਾਪਸ ਛੋਟਾ(42, 50) + ਵੱਡਾ(0, 0);",
     "argc-alias": M%"ਜੇ ਦਲੀਲਾਂਗਿਣਤੀ() < 1 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "slice-alias": M%"ਰੱਖ s = ਹਿੱਸਾ(\"abcਪੰਜਾਬੀ\", 3, 18); ਵਾਪਸ ਲੰਬਾਈ(s) + 24;",
     "find-alias": M%"ਵਾਪਸ ਖੋਜੋ(\"abcxyz\", \"xyz\") + 39;",
     "starts-alias": M%"ਜੇ ਸ਼ੁਰੂਆਤ(\"ਪੰਜਾਬੀ\", \"ਪੰ\") { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
     "ends-alias": M%"ਜੇ ਅੰਤਵਿੱਚ(\"ਪੰਜਾਬੀ\", \"ਬੀ\") { ਵਾਪਸ 42; } ਵਾਪਸ 1;",
     "charcount-alias": M%"ਵਾਪਸ ਅੱਖਰਾਂਦੀਗਿਣਤੀ(\"abcਪੰਜਾਬੀ\") + 33;",
     "fileread-alias": M%"ਰੱਖ s = ਫਾਈਲਪੜ੍ਹ(\"/nonexistent-c06\"); ਵਾਪਸ ਲੰਬਾਈ(s) + 42;",
     "filewrite-alias": M%"ਵਾਪਸ ਫਾਈਲਲਿਖ(\"/nonexistent-dir-c06/x\", \"hi\") + 43;",
     "atomic-alias": M%"ਬਦਲ x = 40; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਪਰਮਾਣੂਲਿਖ(p, 41, ਪੱਕਾ); ਰੱਖ q = ਪਰਮਾਣੂਵਧਾ(p, 1, ਨਰਮ); ਜੇ ਪਰਮਾਣੂਪੜ੍ਹ(p, ਫੜ) != 42 { ਵਾਪਸ 1; } } ਵਾਪਸ x;",
     "atomic-order-release-alias": M%"ਬਦਲ x = 0; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਪਰਮਾਣੂਲਿਖੋ(p, 42, ਮੁਕਤ); } ਵਾਪਸ x;",
     "fence-alias": M%"ਅਸੁਰੱਖਿਅਤ { ਰੁਕਾਵਟ(); } ਵਾਪਸ 42;",
     "fnptr-alias": "ਕੰਮ ਦੂਣਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + x; }\n"+M%"ਰੱਖ f: ਕਾਰਜਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਦੂਣਾ; ਵਾਪਸ f(21);",
     "extern-alias": "ਬਾਹਰਲਾ ਕੰਮ ਬਾਹਰ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n"+M%"ਵਾਪਸ 42;",
     "destructor-alias": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਲਾਗ: [ਪੂਰਨ੩੨; ੧];\nਬਣਤਰ ਸਾਧਨ { x: ਪੂਰਨ੩੨ }\nਛੱਡੋ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) { ਲਾਗ[0] = ਆਪ.x; }\n"+M%"ਜੇ ਸੱਚ { ਰੱਖ s=ਸਾਧਨ { x: 42 }; } ਵਾਪਸ ਲਾਗ[0];",
     "interrupt-alias": "ਵਿਘਨ ਕੰਮ ਸੰਭਾਲੋ() { }\n"+M%"ਵਾਪਸ 42;",
     "thread-alias": "ਕੰਮ ਕੰਮਕਰੋ() { }\n"+M%"ਰੱਖ h = ਕੰਮਚਲਾਓ(ਕੰਮਕਰੋ); ਜੇ ਧਾਗਾਉਡੀਕ(h) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "alloc-alias": M%"ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਥਾਂਵੰਡ(16); ਮਿਲਾਨ r { ਕੁਝ(p) => { ਬਦਲ v: ਪੂਰਨ੩੨ = 0; ਅਸੁਰੱਖਿਅਤ { *p = 42; ਜੇ *p == 42 { v = 42; } ਥਾਂਛੱਡੋ(p); } ਵਾਪਸ v; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }",
     "quota-alias": M%"ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਕੋਟਾਵੰਡ(16, 16); ਮਿਲਾਨ r { ਕੁਝ(p) => { ਬਦਲ v: ਪੂਰਨ੩੨ = 0; ਅਸੁਰੱਖਿਅਤ { *p = 42; ਜੇ *p == 42 { v = 42; } ਯਾਦਛੱਡੋ(p); } ਵਾਪਸ v; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }",
     "volatile-alias": M%"ਬਦਲ x = 40; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਅਸਥਿਰਲਿਖ(p, ਅਸਥਿਰਪੜ੍ਹ(p) + 2); } ਵਾਪਸ x;",
     "register-alias": M%"ਬਦਲ sp: ਕੁਦਰਤੀ੬੪ = 0; ਅਸੁਰੱਖਿਅਤ { sp = ਰਜਿਸਟਰਪੜ੍ਹ(\"rsp\"); } ਜੇ sp == 0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
     "dma-alias": M%"ਬਦਲ x = 41; ਰੱਖ t: ਯੰਤਰਬਫਰ<ਪੂਰਨ੩੨> = ਯੰਤਰਸੌਂਪੋ(&ਬਦਲ x); ਜੇ ਸੱਚ { ਰੱਖ back = ਯੰਤਰਮੁਕੰਮਲ(t); *back = *back + 1; } ਵਾਪਸ x;",
     "partition-alias": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 4096];\nਕੰਮ ਭਰੋ(ਹਿੱਸਾ: ਪੂਰਨ੩੨) { ਬਦਲ j = 0; ਜਦਤੱਕ j < 1024 { ਟਾਇਲ[(ਹਿੱਸਾ << 10) + (j & 1023)] = (ਹਿੱਸਾ << 10) + j + 1; j = j + 1; } }\n"+M%"ਰੱਖ a = ਹਿੱਸਾਚਲਾਓ(ਭਰੋ, 0); ਜੇ ਧਾਗਾਉਡੀਕੋ(a) != 0 { ਵਾਪਸ 1; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਟਾਇਲ[1023], ਗ੍ਰਹਿਣ) != 1024 { ਵਾਪਸ 2; } ਵਾਪਸ 42;",
     "prefetch-alias": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 4096];\nਕੰਮ ਭਰੋ(ਹਿੱਸਾ: ਪੂਰਨ੩੨) { ਬਦਲ j = 0; ਜਦਤੱਕ j < 1024 { ਅਗੇਲਿਆਓ(ਟਾਇਲ[(ਹਿੱਸਾ << 10) + ((j + 64) & 1023)]); ਟਾਇਲ[(ਹਿੱਸਾ << 10) + (j & 1023)] = j + 1; j = j + 1; } }\n"+M%"ਰੱਖ a = ਵੰਡਚਲਾਓ(ਭਰੋ, 0); ਜੇ ਧਾਗਾਉਡੀਕੋ(a) != 0 { ਵਾਪਸ 1; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਟਾਇਲ[1023], ਗ੍ਰਹਿਣ) != 1024 { ਵਾਪਸ 2; } ਵਾਪਸ 42;",
     "nukta-ident": "ਕੰਮ ਸ਼ਬਦ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"+M%"ਵਾਪਸ ਸ਼ਬਦ();",
     "nukta-decomposed-def": "ਕੰਮ ਸ\u0a3cਬਦ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"+M%"ਵਾਪਸ ਸ਼ਬਦ();",
     "nukta-decomposed-call": "ਕੰਮ ਸ਼ਬਦ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"+M%"ਵਾਪਸ ਸ\u0a3cਬਦ();",
     "roman-keyword": "kaam mukh() -> pooran32 { vaapas 42; }\n",
     "devanagari-keyword": "काम मुख्य() -> पूर्ण३२ { वापस 42; }\n",
     "mixed-digits": M%"ਰੱਖ x: ਪੂਰਨ੩2 = 42; ਵਾਪਸ x;",
    }
    dia_cases["argc-alias-user"] = (
        "ਕੰਮ ਦਲੀਲਾਂਗਿਣਤੀ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"
        + M % "ਵਾਪਸ ਦਲੀਲਾਂਗਿਣਤੀ();")
    dia_cases["fileread-alias-user"] = (
        "ਕੰਮ ਫਾਈਲਪੜ੍ਹ(s: ਲਿਖਤ) -> ਲਿਖਤ { ਵਾਪਸ s; }\n"
        + M % "ਵਾਪਸ ਲੰਬਾਈ(ਫਾਈਲਪੜ੍ਹ(\"ਪੰਜਾਬੀ\")) + 24;")

    dia_reject = {"roman-keyword", "devanagari-keyword",
                  "mixed-digits"}
    def _synth_dia_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-dia_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"dialect/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"dialect/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"dialect/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"dialect/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in dia_reject:
                mismatches.append(f"dialect/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_dia_cases, dia_cases.items()))


    # E107 synthetic file IO edge: har case dono raah alag
    # temp dir vich ikko setup naal chalda hai; exit code,
    # stdout, ate dir snapshot (file bytes, mode, symlink
    # target, temp-file residue) compare hunde ne. Path
    # ਦਲੀਲ(1)/(2) ton aanda hai (variable path, literal
    # nahi). Append builtin hai hi nahi (check.rs Builtin
    # list vich koi append nahi, C14 gap): ਫਾਈਲਜੋੜੋ
    # unknown function dono-reject hai. Binary: ਲਿਖਤ sirf
    # valid UTF-8 hai; invalid-UTF-8 file read empty
    # dinda hai, NUL byte valid data hai (utf8.h).
    P1 = "ਰੱਖ p = ਦਲੀਲ(1); "
    file_cases = [
        # (name, src, setup, argv-relpaths, cwd-relative)
        ("roundtrip",
         M % (P1 + "ਰੱਖ t = \"ਪੰਜਾਬੀ\\nhello\"; "
              "ਰੱਖ w = ਫਾਈਲਲਿਖੋ(p, t); ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(p); "
              "ਲਿਖੋ(s); ਲਿਖੋ(\"\\n\"); "
              "ਜੇ w != ਲੰਬਾਈ(t) { ਵਾਪਸ 1; } "
              "ਜੇ ਲੰਬਾਈ(s) != w { ਵਾਪਸ 2; } ਵਾਪਸ 42;"),
         {}, ["data.txt"], False),
        ("missing-read",
         M % (P1 + "ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(p); "
              "ਜੇ ਲੰਬਾਈ(s) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {}, ["missing.txt"], False),
        ("empty-read",
         M % (P1 + "ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(p); "
              "ਜੇ ਲੰਬਾਈ(s) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"data.txt": b""}, ["data.txt"], False),
        ("empty-write-overwrite",
         M % (P1 + "ਜੇ ਫਾਈਲਲਿਖੋ(p, \"\") != 0 { ਵਾਪਸ 1; } "
              "ਜੇ ਲੰਬਾਈ(ਫਾਈਲਪੜ੍ਹੋ(p)) != 0 { ਵਾਪਸ 2; } "
              "ਵਾਪਸ 42;"),
         {"data.txt": "ਪੁਰਾਣਾ ਲੰਮਾ ਪਾਠ\n".encode()},
         ["data.txt"], False),
        ("big-100k",
         M % (P1 + "ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(p); "
              "ਜੇ ਲੰਬਾਈ(s) != 100000 { ਵਾਪਸ 1; } "
              "ਜੇ ਫਾਈਲਲਿਖੋ(ਦਲੀਲ(2), s) != 100000 "
              "{ ਵਾਪਸ 2; } ਵਾਪਸ 42;"),
         {"big.txt": ("ਪੰਜਾਬੀ\n".encode() * 5263) + b"abc"},
         ["big.txt", "big-copy.txt"], False),
        ("punjabi-read-print",
         M % (P1 + "ਲਿਖੋ(ਫਾਈਲਪੜ੍ਹੋ(p)); ਵਾਪਸ 42;"),
         {"data.txt": "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ, ਮਨਜਿੰਦਰ!\n".encode()},
         ["data.txt"], False),
        ("overwrite-shorter",
         M % (P1 + "ਜੇ ਫਾਈਲਲਿਖੋ(p, \"ਛੋਟਾ\") < 0 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"data.txt": b"x" * 5000}, ["data.txt"], False),
        ("bad-dir-write",
         M % (P1 + "ਜੇ ਫਾਈਲਲਿਖੋ(p, \"hi\") != -1 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {}, ["no-dir/x.txt"], False),
        ("dir-write",
         M % (P1 + "ਜੇ ਫਾਈਲਲਿਖੋ(p, \"hi\") != -1 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"subdir": ("dir",)}, ["subdir"], False),
        ("dir-read",
         M % (P1 + "ਜੇ ਲੰਬਾਈ(ਫਾਈਲਪੜ੍ਹੋ(p)) != 0 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"subdir": ("dir",)}, ["subdir"], False),
        ("invalid-utf8-read",
         M % (P1 + "ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(p); "
              "ਜੇ ਲੰਬਾਈ(s) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"data.bin": b"\xff\xfeabc\x80"}, ["data.bin"],
         False),
        ("nul-roundtrip",
         M % (P1 + "ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(p); ਲਿਖੋ(s); "
              "ਜੇ ਫਾਈਲਲਿਖੋ(ਦਲੀਲ(2), s) != ਲੰਬਾਈ(s) "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"data.bin": b"ab\x00cd\n"},
         ["data.bin", "copy.bin"], False),
        ("symlink-write",
         M % (P1 + "ਜੇ ਫਾਈਲਲਿਖੋ(p, \"badal\") != -1 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"real.txt": "ਅਸਲ\n".encode(),
          "link.txt": ("symlink", "real.txt")},
         ["link.txt"], False),
        ("symlink-read",
         M % (P1 + "ਲਿਖੋ(ਫਾਈਲਪੜ੍ਹੋ(p)); ਵਾਪਸ 42;"),
         {"real.txt": "ਅਸਲ\n".encode(),
          "link.txt": ("symlink", "real.txt")},
         ["link.txt"], False),
        ("mode-preserve",
         M % (P1 + "ਜੇ ਫਾਈਲਲਿਖੋ(p, \"nava\") != 4 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"data.txt": ("mode", b"old", 0o600)},
         ["data.txt"], False),
        ("new-file-mode",
         M % (P1 + "ਜੇ ਫਾਈਲਲਿਖੋ(p, \"nava\") != 4 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {}, ["data.txt"], False),
        ("relative-path",
         M % ("ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(\"data.txt\"); "
              "ਲਿਖੋ(s); "
              "ਜੇ ਫਾਈਲਲਿਖੋ(\"out.txt\", s) != ਲੰਬਾਈ(s) "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"data.txt": "ਰਿਸ਼ਤੇਦਾਰ\n".encode()}, [], True),
        ("empty-path",
         M % ("ਜੇ ਲੰਬਾਈ(ਫਾਈਲਪੜ੍ਹੋ(\"\")) != 0 "
              "{ ਵਾਪਸ 1; } "
              "ਜੇ ਫਾਈਲਲਿਖੋ(\"\", \"x\") != -1 { ਵਾਪਸ 2; } "
              "ਵਾਪਸ 42;"),
         {}, [], False),
        ("long-path",
         M % (P1 + "ਜੇ ਲੰਬਾਈ(ਫਾਈਲਪੜ੍ਹੋ(p)) != 0 "
              "{ ਵਾਪਸ 1; } "
              "ਜੇ ਫਾਈਲਲਿਖੋ(p, \"x\") != -1 { ਵਾਪਸ 2; } "
              "ਵਾਪਸ 42;"),
         {}, ["x" * 5000], False),
        ("write-read-write",
         M % (P1 + "ਜੇ ਫਾਈਲਲਿਖੋ(p, \"ਪਹਿਲਾ\\n\") < 0 "
              "{ ਵਾਪਸ 1; } ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(p); "
              "ਜੇ ਫਾਈਲਲਿਖੋ(ਦਲੀਲ(2), s) != ਲੰਬਾਈ(s) "
              "{ ਵਾਪਸ 2; } ਵਾਪਸ 42;"),
         {}, ["a.txt", "b.txt"], False),
        ("crlf-content",
         M % (P1 + "ਲਿਖੋ(ਫਾਈਲਪੜ੍ਹੋ(p)); ਵਾਪਸ 42;"),
         {"data.txt": b"a\r\nb\r\n"}, ["data.txt"], False),
        ("no-trailing-newline",
         M % (P1 + "ਲਿਖੋ(ਫਾਈਲਪੜ੍ਹੋ(p)); ਵਾਪਸ 42;"),
         {"data.txt": b"akhir"}, ["data.txt"], False),
        # E109 append builtin ਫਾਈਲਜੋੜੋ/ਫਾਈਲਜੋੜ (PROPOSED):
        # create, existing, alias, empty, symlink/dir/bad
        # -1, mode preserve; snapshot dono raah compare.
        ("append-create",
         M % (P1 + "ਜੇ ਫਾਈਲਜੋੜੋ(p, \"ਪਹਿਲਾ\\n\") < 0 "
              "{ ਵਾਪਸ 1; } ਜੇ ਫਾਈਲਜੋੜ(p, \"ਦੂਜਾ\\n\") < 0 "
              "{ ਵਾਪਸ 2; } ਵਾਪਸ 42;"),
         {}, ["data.txt"], False),
        ("append-existing",
         M % (P1 + "ਜੇ ਫਾਈਲਜੋੜੋ(p, \"ਬਾਅਦ\\n\") < 0 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"data.txt": "ਪਹਿਲਾਂ\n".encode()}, ["data.txt"], False),
        ("append-empty-create",
         M % (P1 + "ਜੇ ਫਾਈਲਜੋੜੋ(p, \"\") != 0 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {}, ["data.txt"], False),
        ("append-symlink",
         M % (P1 + "ਜੇ ਫਾਈਲਜੋੜੋ(p, \"x\") != -1 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"real.txt": b"asal\n",
          "data.txt": ("symlink", "real.txt")},
         ["data.txt"], False),
        ("append-dir",
         M % (P1 + "ਜੇ ਫਾਈਲਜੋੜੋ(p, \"x\") != -1 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"data.txt": ("dir",)}, ["data.txt"], False),
        ("append-bad-dir",
         M % (P1 + "ਜੇ ਫਾਈਲਜੋੜੋ(p, \"x\") != -1 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {}, ["no-dir/x.txt"], False),
        ("append-mode-preserve",
         M % (P1 + "ਜੇ ਫਾਈਲਜੋੜੋ(p, \"x\") != 1 "
              "{ ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
         {"data.txt": ("mode", b"a", 0o600)},
         ["data.txt"], False),
    ]

    def file_setup(base, setup):
        base.mkdir(parents=True, exist_ok=True)
        for rel, val in setup.items():
            target = base / rel
            if isinstance(val, tuple) and val[0] == "dir":
                target.mkdir(parents=True, exist_ok=True)
            elif isinstance(val, tuple) and val[0] == "symlink":
                target.symlink_to(val[1])
            elif isinstance(val, tuple) and val[0] == "mode":
                target.write_bytes(val[1])
                target.chmod(val[2])
            else:
                target.write_bytes(val)

    def file_snapshot(base):
        snap = {}
        for path in sorted(base.rglob("*")):
            rel = str(path.relative_to(base))
            if path.is_symlink():
                snap[rel] = ("symlink", os.readlink(path))
            elif path.is_dir():
                snap[rel] = ("dir",)
            else:
                snap[rel] = ("file", path.read_bytes(),
                             path.stat().st_mode & 0o777)
        return snap

    def _synth_file_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text, setup, argv_rel, use_cwd = item
        cdir = work / f"synth-file_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"file/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            results = []
            for tag, binary in (("stage0", s_bin),
                                ("emitter", e_bin)):
                base = cdir / f"{tag}-dir"
                file_setup(base, setup)
                args = [str(base / rel) for rel in argv_rel]
                rc, out = run([str(binary)] + args, timeout=10,
                              cwd=str(base) if use_cwd else None)
                results.append((rc, out, file_snapshot(base)))
            if results[0] == results[1] and results[0][0] == 42:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"file/{name}: stage0 rc={results[0][0]} "
                    f"out={results[0][1][:60]!r} "
                    f"snap={sorted(results[0][2])} emitter "
                    f"rc={results[1][0]} "
                    f"out={results[1][1][:60]!r} "
                    f"snap={sorted(results[1][2])}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"file/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"file/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            mismatches.append(f"file/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_file_cases, file_cases))

    # E107 file IO galat program: append builtin hai hi
    # nahi (C14 gap, ਫਾਈਲਜੋੜੋ unknown), arity/type galat
    # dono raah reject exit 1.
    file_err = {
        "append-arity1": M % "ਵਾਪਸ ਫਾਈਲਜੋੜੋ(\"x\");",
        "append-arity3": M % "ਵਾਪਸ ਫਾਈਲਜੋੜੋ(\"x\", \"y\", \"z\");",
        "append-path-type": M % "ਵਾਪਸ ਫਾਈਲਜੋੜੋ(1, \"x\");",
        "append-text-type": M % "ਵਾਪਸ ਫਾਈਲਜੋੜ(\"x\", 2);",
        "read-arity0": M % "ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(); ਵਾਪਸ ਲੰਬਾਈ(s);",
        "read-arity2": M % "ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(\"x\", \"y\"); ਵਾਪਸ ਲੰਬਾਈ(s);",
        "write-arity1": M % "ਵਾਪਸ ਫਾਈਲਲਿਖੋ(\"x\");",
        "write-arity3": M % "ਵਾਪਸ ਫਾਈਲਲਿਖੋ(\"x\", \"y\", \"z\");",
        "read-type": M % "ਰੱਖ s = ਫਾਈਲਪੜ੍ਹੋ(1); ਵਾਪਸ ਲੰਬਾਈ(s);",
        "write-path-type": M % "ਵਾਪਸ ਫਾਈਲਲਿਖੋ(1, \"x\");",
        "write-text-type": M % "ਵਾਪਸ ਫਾਈਲਲਿਖੋ(\"x\", 2);",
    }
    def _synth_file_err(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-file_err-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"fileerr/{name}", src, True, None))
        s_rc, _ = run([str(stage0), "build", str(src),
                       "--single-core", "-O2",
                       "-o", str(cdir / "bin")])
        e_rc, _ = run([str(emitter), str(src)])
        if s_rc == 1 and e_rc == 1:
            with tally_lock:
                both_reject += 1
        elif s_rc == 0 and e_rc == 42:
            mismatches.append(f"fileerr/{name}: dono accept")
        elif s_rc == 0:
            mismatches.append(
                f"fileerr/{name}: stage0 accept, emitter rc={e_rc}")
        elif e_rc == 42:
            mismatches.append(
                f"fileerr/{name}: emitter accept, stage0 rc={s_rc}")
        else:
            mismatches.append(
                f"fileerr/{name}: stage0={s_rc} emitter={e_rc}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_file_err, file_err.items()))

    # E108 synthetic threads/atomics edge: atomic har order,
    # fence, volatile, thread spawn/join deterministic final
    # value match; galat order/arity, bina unsafe, spawn
    # signature, threaded plain storage dono-reject.
    # Bug fix: param/bool/text-return spawn ate threaded
    # plain storage emitter accept karda si, hun reject
    # stage0 E117 barabar. Mutex builtin hai hi nahi.
    P = ("ਬਦਲ x = 40; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; "
         "ਅਸੁਰੱਖਿਅਤ { %s } ਵਾਪਸ x;")
    ST = "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1];\n"
    INC1 = ("ਕੰਮ ਵਧਾਓ() { ਬਦਲ i = 0; ਜਦਤੱਕ i < 1000 "
            "{ ਪਰਮਾਣੂਵਧਾਓ(ਗਿਣਤੀ[0], 1, ਕ੍ਰਮਬੱਧ); "
            "i = i + 1; } }\n")
    sync_cases = {
        "load-orders": M % (P % "ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਢਿੱਲਾ) != 40 { ਵਾਪਸ 1; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਗ੍ਰਹਿਣ) != 40 { ਵਾਪਸ 2; } ਪਰਮਾਣੂਲਿਖੋ(p, 42, ਕ੍ਰਮਬੱਧ); ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਕ੍ਰਮਬੱਧ) != 42 { ਵਾਪਸ 3; }"),
        "store-orders": M % (P % "ਪਰਮਾਣੂਲਿਖੋ(p, 10, ਢਿੱਲਾ); ਪਰਮਾਣੂਲਿਖੋ(p, 20, ਰਿਹਾਈ); ਪਰਮਾਣੂਲਿਖੋ(p, 42, ਕ੍ਰਮਬੱਧ);"),
        "add-orders": M % "ਬਦਲ x = 0; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਜੇ ਪਰਮਾਣੂਵਧਾਓ(p, 10, ਢਿੱਲਾ) != 0 { ਵਾਪਸ 1; } ਜੇ ਪਰਮਾਣੂਵਧਾਓ(p, 10, ਗ੍ਰਹਿਣ) != 10 { ਵਾਪਸ 2; } ਜੇ ਪਰਮਾਣੂਵਧਾਓ(p, 10, ਰਿਹਾਈ) != 20 { ਵਾਪਸ 3; } ਜੇ ਪਰਮਾਣੂਵਧਾਓ(p, 10, ਗ੍ਰਹਿਣਛੱਡ) != 30 { ਵਾਪਸ 4; } ਜੇ ਪਰਮਾਣੂਵਧਾਓ(p, 2, ਕ੍ਰਮਬੱਧ) != 40 { ਵਾਪਸ 5; } } ਵਾਪਸ x;",
        "add-negative": M % "ਬਦਲ x = 50; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਜੇ ਪਰਮਾਣੂਵਧਾਓ(p, 0 - 8, ਕ੍ਰਮਬੱਧ) != 50 { ਵਾਪਸ 1; } } ਵਾਪਸ x;",
        "atomic-i64": M % "ਬਦਲ x: ਪੂਰਨ੬੪ = 40; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੬੪ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਜੇ ਪਰਮਾਣੂਵਧਾਓ(p, 2, ਕ੍ਰਮਬੱਧ) != 40 { ਵਾਪਸ 1; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਗ੍ਰਹਿਣ) != 42 { ਵਾਪਸ 2; } } ਵਾਪਸ 42;",
        "atomic-u8": M % "ਬਦਲ x: ਕੁਦਰਤੀ੮ = 40; ਰੱਖ p: *ਬਦਲ ਕੁਦਰਤੀ੮ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਜੇ ਪਰਮਾਣੂਵਧਾਓ(p, 2, ਕ੍ਰਮਬੱਧ) != 40 { ਵਾਪਸ 1; } } ਵਾਪਸ 42;",
        "fence-between": M % (P % "ਪਰਮਾਣੂਲਿਖੋ(p, 42, ਰਿਹਾਈ); ਅੜਿੱਕਾ(); ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਗ੍ਰਹਿਣ) != 42 { ਵਾਪਸ 1; }"),
        "volatile-seq": M % (P % "ਅਸਥਿਰਲਿਖੋ(p, 10); ਜੇ ਅਸਥਿਰਪੜ੍ਹੋ(p) != 10 { ਵਾਪਸ 1; } ਅਸਥਿਰਲਿਖੋ(p, 42); ਜੇ ਅਸਥਿਰਪੜ੍ਹੋ(p) != 42 { ਵਾਪਸ 2; }"),
        "storage-cell": ST + M % "ਜੇ ਪਰਮਾਣੂਵਧਾਓ(ਗਿਣਤੀ[0], 42, ਕ੍ਰਮਬੱਧ) != 0 { ਵਾਪਸ 1; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਗਿਣਤੀ[0], ਗ੍ਰਹਿਣ) != 42 { ਵਾਪਸ 2; } ਵਾਪਸ 42;",
        "plain-no-spawn": ST + M % "ਗਿਣਤੀ[0] = 42; ਵਾਪਸ ਗਿਣਤੀ[0];",
        "thread-join-counter": ST + INC1 + M % "ਰੱਖ a = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਜੇ ਧਾਗਾਉਡੀਕੋ(a) != 0 { ਵਾਪਸ 1; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਗਿਣਤੀ[0], ਗ੍ਰਹਿਣ) != 1000 { ਵਾਪਸ 2; } ਵਾਪਸ 42;",
        "thread-two": ST + "ਕੰਮ ਵਧਾਓ() { ਬਦਲ i = 0; ਜਦਤੱਕ i < 5000 { ਪਰਮਾਣੂਵਧਾਓ(ਗਿਣਤੀ[0], 1, ਢਿੱਲਾ); i = i + 1; } }\n" + M % "ਰੱਖ a = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਰੱਖ b = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਜੇ ਧਾਗਾਉਡੀਕੋ(a) != 0 { ਵਾਪਸ 1; } ਜੇ ਧਾਗਾਉਡੀਕੋ(b) != 0 { ਵਾਪਸ 2; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਗਿਣਤੀ[0], ਕ੍ਰਮਬੱਧ) != 10000 { ਵਾਪਸ 3; } ਵਾਪਸ 42;",
        "thread-return-i32": "ਕੰਮ ਕੰਮਕਰੋ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 7; }\n" + M % "ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਕੰਮਕਰੋ); ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "thread-eight": ST + "ਕੰਮ ਵਧਾਓ() { ਪਰਮਾਣੂਵਧਾਓ(ਗਿਣਤੀ[0], 1, ਕ੍ਰਮਬੱਧ); }\n" + M % "ਰੱਖ a = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਰੱਖ b = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਰੱਖ c = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਰੱਖ d = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਰੱਖ e = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਰੱਖ f = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਰੱਖ g = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਧਾਗਾਉਡੀਕੋ(a); ਧਾਗਾਉਡੀਕੋ(b); ਧਾਗਾਉਡੀਕੋ(c); ਧਾਗਾਉਡੀਕੋ(d); ਧਾਗਾਉਡੀਕੋ(e); ਧਾਗਾਉਡੀਕੋ(f); ਧਾਗਾਉਡੀਕੋ(g); ਧਾਗਾਉਡੀਕੋ(h); ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਗਿਣਤੀ[0], ਗ੍ਰਹਿਣ) != 8 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "load-release": M % (P % "ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਰਿਹਾਈ) != 40 { ਵਾਪਸ 1; }"),
        "load-acqrel": M % (P % "ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਗ੍ਰਹਿਣਛੱਡ) != 40 { ਵਾਪਸ 1; }"),
        "store-acquire": M % (P % "ਪਰਮਾਣੂਲਿਖੋ(p, 42, ਗ੍ਰਹਿਣ);"),
        "store-acqrel": M % (P % "ਪਰਮਾਣੂਲਿਖੋ(p, 42, ਗ੍ਰਹਿਣਛੱਡ);"),
        "unknown-order": M % (P % "ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਅਣਜਾਣ) != 40 { ਵਾਪਸ 1; }"),
        "order-number": M % (P % "ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, 1) != 40 { ਵਾਪਸ 1; }"),
        "atomic-arity-few": M % (P % "ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p) != 40 { ਵਾਪਸ 1; }"),
        "atomic-arity-many": M % (P % "ਪਰਮਾਣੂਲਿਖੋ(p, 42, ਕ੍ਰਮਬੱਧ, 1);"),
        "add-arity": M % (P % "ਜੇ ਪਰਮਾਣੂਵਧਾਓ(p, ਕ੍ਰਮਬੱਧ) != 40 { ਵਾਪਸ 1; }"),
        "fence-arity": M % "ਅਸੁਰੱਖਿਅਤ { ਅੜਿੱਕਾ(1); } ਵਾਪਸ 42;",
        "fence-no-unsafe": M % "ਅੜਿੱਕਾ(); ਵਾਪਸ 42;",
        "atomic-no-unsafe": M % "ਬਦਲ x = 42; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਗ੍ਰਹਿਣ) != 42 { ਵਾਪਸ 1; } ਵਾਪਸ x;",
        "spawn-unknown": M % "ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਅਣਜਾਣ); ਵਾਪਸ 42;",
        "spawn-arg": "ਕੰਮ ਕੰਮਕਰੋ(a: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਕੰਮਕਰੋ, 1); ਵਾਪਸ 42;",
        "spawn-param-fn": "ਕੰਮ ਕੰਮਕਰੋ(a: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਕੰਮਕਰੋ); ਵਾਪਸ 42;",
        "spawn-bool-ret": "ਕੰਮ ਕੰਮਕਰੋ() -> ਤਰਕ { ਵਾਪਸ ਸੱਚ; }\n" + M % "ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਕੰਮਕਰੋ); ਧਾਗਾਉਡੀਕੋ(h); ਵਾਪਸ 42;",
        "spawn-text-ret": "ਕੰਮ ਕੰਮਕਰੋ() -> ਲਿਖਤ { ਵਾਪਸ \"x\"; }\n" + M % "ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਕੰਮਕਰੋ); ਧਾਗਾਉਡੀਕੋ(h); ਵਾਪਸ 42;",
        "join-arity": "ਕੰਮ ਕੰਮਕਰੋ() { }\n" + M % "ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਕੰਮਕਰੋ); ਜੇ ਧਾਗਾਉਡੀਕੋ(h, h) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ 42;",
        "spawn-nonfn": M % "ਰੱਖ x = 1; ਰੱਖ h = ਧਾਗਾਚਲਾਓ(x); ਵਾਪਸ 42;",
        "atomic-float": M % "ਬਦਲ x: ਦਸ਼ਮਲਵ੬੪ = 1.5; ਰੱਖ p: *ਬਦਲ ਦਸ਼ਮਲਵ੬੪ = &ਬਦਲ x; ਅਸੁਰੱਖਿਅਤ { ਪਰਮਾਣੂਲਿਖੋ(p, 2.5, ਕ੍ਰਮਬੱਧ); } ਵਾਪਸ 42;",
        "mutex-builtin": M % "ਰੱਖ t = ਤਾਲਾਬਣਾਓ(); ਵਾਪਸ 42;",
        "plain-write-threaded": ST + "ਕੰਮ ਵਧਾਓ() { ਗਿਣਤੀ[0] = 1; }\n" + M % "ਰੱਖ a = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਧਾਗਾਉਡੀਕੋ(a); ਵਾਪਸ 42;",
        "plain-read-threaded": ST + INC1 + M % "ਰੱਖ a = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਧਾਗਾਉਡੀਕੋ(a); ਵਾਪਸ ਗਿਣਤੀ[0] + 41;",
        "plain-unsafe-threaded": ST + "ਕੰਮ ਵਧਾਓ() { ਅਸੁਰੱਖਿਅਤ { ਗਿਣਤੀ[0] = 1; } }\n" + M % "ਰੱਖ a = ਧਾਗਾਚਲਾਓ(ਵਧਾਓ); ਧਾਗਾਉਡੀਕੋ(a); ਵਾਪਸ 42;",
        # v0.12-27 pair spawn: do capture pack/unpack,
        # order + sign pakka (cell0=30, cell1=22; swap
        # ja sign-galti dono cell badal dindi hai), alias,
        # i32-return worker, namesake; galat arity/shape/
        # capture/mixing/interrupt dono-reject.
        "pair-spawn": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਜੋੜਾ: [ਪੂਰਨ੩੨; 2];\nਕੰਮ ਜੋੜੋ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { ਪਰਮਾਣੂਵਧਾਓ(ਜੋੜਾ[0], a, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(ਜੋੜਾ[1], b, ਕ੍ਰਮਬੱਧ); }\n" + M % "ਬਦਲ x = 50; ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(ਜੋੜੋ, x, 0 - 8); ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੨(ਜੋੜੋ, 0 - 20, 30); ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਜੋੜਾ[0], ਗ੍ਰਹਿਣ) != 30 { ਵਾਪਸ 3; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਜੋੜਾ[1], ਗ੍ਰਹਿਣ) != 22 { ਵਾਪਸ 4; } ਵਾਪਸ 42;",
        "pair-spawn-i32-ret": "ਕੰਮ ਜੋੜੋ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b; }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(ਜੋੜੋ, 20, 22); ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਜੇ ਜੋੜੋ(1, 2) != 3 { ਵਾਪਸ 2; } ਵਾਪਸ 42;",
        "pair-namesake": "ਕੰਮ ਸੌਂਪਚਲਾਓ੨(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; }\n" + M % "ਵਾਪਸ ਸੌਂਪਚਲਾਓ੨(42);",
        "pair-arity-few": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1); ਵਾਪਸ 42;",
        "pair-arity-many": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2, 3); ਵਾਪਸ 42;",
        "pair-one-param": "ਕੰਮ w(a: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42;",
        "pair-three-param": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42;",
        "pair-text-worker": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਲਿਖਤ) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42;",
        "pair-text-capture": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, \"x\"); ਵਾਪਸ 42;",
        "pair-bool-capture": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਮੁੱਲਚਲਾਓ੨(w, ਸੱਚ, 2); ਵਾਪਸ 42;",
        "pair-unknown": M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(ਅਣਜਾਣ, 1, 2); ਵਾਪਸ 42;",
        "pair-local-shadow": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\n" + M % "ਬਦਲ w = 1; ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42;",
        "pair-partition-mix": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16];\nਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; }\n" + M % "ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42;",
        "pair-partition-mix-rev": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16];\nਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; }\n" + M % "ਰੱਖ b = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਵਾਪਸ 42;",
        "pair-interrupt-context": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\nਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); }\n" + M % "ਵਾਪਸ 42;",
        "pair-plain-storage": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਜੋੜਾ: [ਪੂਰਨ੩੨; 1];\nਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { ਜੋੜਾ[0] = a + b; }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h);",
        # v0.12-32 box spawn: tin/char capture malloc box
        # vich, slot order + sign pakka (cell0=30,
        # cell1=22, cell2=11; swap ja sign-galti cell
        # badal dindi hai), alias, i32-return worker,
        # namesake; galat arity/shape/capture/mixing/
        # interrupt dono-reject.
        "box-spawn": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਬਕਸਾ: [ਪੂਰਨ੩੨; 3];\nਕੰਮ ਜੋੜੋ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) { ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[0], a, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[1], b, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[2], c, ਕ੍ਰਮਬੱਧ); }\n" + M % "ਬਦਲ x = 50; ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(ਜੋੜੋ, x, 0 - 8, 7); ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੩(ਜੋੜੋ, 0 - 20, 30, 4); ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[0], ਗ੍ਰਹਿਣ) != 30 { ਵਾਪਸ 3; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[1], ਗ੍ਰਹਿਣ) != 22 { ਵਾਪਸ 4; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[2], ਗ੍ਰਹਿਣ) != 11 { ਵਾਪਸ 5; } ਵਾਪਸ 42;",
        "box-spawn4-i32-ret": "ਕੰਮ ਜੋੜੋ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b + c + d; }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(ਜੋੜੋ, 20, 22, 0, 0); ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੪(ਜੋੜੋ, 1, 2, 3, 4); ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } ਜੇ ਜੋੜੋ(1, 2, 3, 4) != 10 { ਵਾਪਸ 3; } ਵਾਪਸ 42;",
        "box-namesake": "ਕੰਮ ਸੌਂਪਚਲਾਓ੩(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; }\n" + M % "ਵਾਪਸ ਸੌਂਪਚਲਾਓ੩(42);",
        "box-arity-few": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2); ਵਾਪਸ 42;",
        "box-arity-many": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3, 4); ਵਾਪਸ 42;",
        "box4-arity-few": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3); ਵਾਪਸ 42;",
        "box4-arity-many": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42;",
        "box-two-param": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42;",
        "box-four-param": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42;",
        "box-text-worker": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਲਿਖਤ) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42;",
        "box-text-capture": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, \"x\"); ਵਾਪਸ 42;",
        "box4-bool-capture": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਮੁੱਲਚਲਾਓ੪(w, ਸੱਚ, 2, 3, 4); ਵਾਪਸ 42;",
        "box-unknown": M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(ਅਣਜਾਣ, 1, 2, 3); ਵਾਪਸ 42;",
        "box-local-shadow": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) { }\n" + M % "ਬਦਲ w = 1; ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42;",
        "box-partition-mix": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16];\nਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; }\n" + M % "ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42;",
        "box-partition-mix-rev": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16];\nਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; }\n" + M % "ਰੱਖ b = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4); ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਵਾਪਸ 42;",
        "box-interrupt-context": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) { }\nਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); }\n" + M % "ਵਾਪਸ 42;",
        "box-plain-storage": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਬਕਸਾ: [ਪੂਰਨ੩੨; 1];\nਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) { ਬਕਸਾ[0] = a + b + c; }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h);",
        # v0.12-46 box5 spawn: panj/chhe capture malloc
        # box vich (20/24 byte), slot order + sign pakka
        # (cell0=30, cell1=22, cell2=11, cell3=6,
        # cell4=2; swap ja sign-galti cell badal dindi
        # hai), alias, i32-return worker, namesake;
        # galat arity/shape/capture/mixing/interrupt
        # dono-reject.
        "box5-spawn": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਬਕਸਾ: [ਪੂਰਨ੩੨; 5];\nਕੰਮ ਜੋੜੋ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) { ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[0], a, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[1], b, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[2], c, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[3], d, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[4], e, ਕ੍ਰਮਬੱਧ); }\n" + M % "ਬਦਲ x = 50; ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(ਜੋੜੋ, x, 0 - 8, 7, 10, 0 - 3); ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੫(ਜੋੜੋ, 0 - 20, 30, 4, 0 - 4, 5); ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[0], ਗ੍ਰਹਿਣ) != 30 { ਵਾਪਸ 3; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[1], ਗ੍ਰਹਿਣ) != 22 { ਵਾਪਸ 4; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[2], ਗ੍ਰਹਿਣ) != 11 { ਵਾਪਸ 5; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[3], ਗ੍ਰਹਿਣ) != 6 { ਵਾਪਸ 6; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[4], ਗ੍ਰਹਿਣ) != 2 { ਵਾਪਸ 7; } ਵਾਪਸ 42;",
        "box6-spawn-i32-ret": "ਕੰਮ ਜੋੜੋ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b + c + d + e + f; }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(ਜੋੜੋ, 20, 22, 0, 0, 0, 0); ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੬(ਜੋੜੋ, 1, 2, 3, 4, 5, 6); ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } ਜੇ ਜੋੜੋ(1, 2, 3, 4, 5, 6) != 21 { ਵਾਪਸ 3; } ਵਾਪਸ 42;",
        "box5-namesake": "ਕੰਮ ਸੌਂਪਚਲਾਓ੫(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; }\n" + M % "ਵਾਪਸ ਸੌਂਪਚਲਾਓ੫(42);",
        "box5-arity-few": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4); ਵਾਪਸ 42;",
        "box5-arity-many": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5, 6); ਵਾਪਸ 42;",
        "box6-arity-few": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42;",
        "box6-arity-many": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6, 7); ਵਾਪਸ 42;",
        "box5-four-param": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42;",
        "box5-six-param": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42;",
        "box6-five-param": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6); ਵਾਪਸ 42;",
        "box5-text-worker": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਲਿਖਤ) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42;",
        "box5-text-capture": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, \"x\"); ਵਾਪਸ 42;",
        "box6-bool-capture": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਮੁੱਲਚਲਾਓ੬(w, ਸੱਚ, 2, 3, 4, 5, 6); ਵਾਪਸ 42;",
        "box5-unknown": M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(ਅਣਜਾਣ, 1, 2, 3, 4, 5); ਵਾਪਸ 42;",
        "box5-local-shadow": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) { }\n" + M % "ਬਦਲ w = 1; ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42;",
        "box5-partition-mix": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16];\nਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; }\n" + M % "ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42;",
        "box6-partition-mix-rev": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16];\nਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; }\n" + M % "ਰੱਖ b = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6); ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਵਾਪਸ 42;",
        "box5-interrupt-context": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) { }\nਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); }\n" + M % "ਵਾਪਸ 42;",
        "box6-interrupt-context": "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) { }\nਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6); }\n" + M % "ਵਾਪਸ 42;",
        "box5-plain-storage": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਬਕਸਾ: [ਪੂਰਨ੩੨; 1];\nਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) { ਬਕਸਾ[0] = a + b + c + d + e; }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h);",
        # v0.12-37 text spawn: owned ਲਿਖਤ byte copy box
        # vich, trampoline view bana ke worker nu dinda
        # hai te worker ton baad box free karda hai.
        # Empty/multilingual/long text, alias, i32-return
        # worker, namesake; galat arity/shape/capture/
        # mixing/interrupt/plain-storage dono-reject.
        # (Transitive escape scan stage0 checker vich hai;
        # emitter plain-storage threaded rule naal direct
        # storage write reject karda hai.)
        "text-spawn": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਬਕਸਾ: [ਪੂਰਨ੩੨; 3];\nਕੰਮ ਜੋੜੋ(s: ਲਿਖਤ) { ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[0], ਲੰਬਾਈ(s), ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[1], ਅੱਖਰਗਿਣਤੀ(s), ਕ੍ਰਮਬੱਧ); ਬਦਲ i = 0; ਜਦਤੱਕ i < ਲੰਬਾਈ(s) { ਪਰਮਾਣੂਵਧਾਓ(ਬਕਸਾ[2], ਬਾਈਟ(s, i), ਕ੍ਰਮਬੱਧ); i = i + 1; } }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(ਜੋੜੋ, \"\"); ਰੱਖ h2 = ਮੁੱਲਚਲਾਓਲਿਖਤ(ਜੋੜੋ, \"ਪੰਜਾਬੀ-हिन्दी-中文-😀\"); ਰੱਖ h3 = ਸੌਂਪਚਲਾਓਲਿਖਤ(ਜੋੜੋ, \"abcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\"); ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } ਜੇ ਧਾਗਾਉਡੀਕੋ(h3) != 0 { ਵਾਪਸ 3; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[0], ਗ੍ਰਹਿਣ) != 149 { ਵਾਪਸ 4; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[1], ਗ੍ਰਹਿਣ) != 118 { ਵਾਪਸ 5; } ਜੇ ਪਰਮਾਣੂਪੜ੍ਹੋ(ਬਕਸਾ[2], ਗ੍ਰਹਿਣ) != 18719 { ਵਾਪਸ 6; } ਵਾਪਸ 42;",
        "text-spawn-i32-ret": "ਕੰਮ ਜੋੜੋ(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s); }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(ਜੋੜੋ, \"ਨਿਰਮਲ\"); ਰੱਖ h2 = ਮੁੱਲਚਲਾਓਲਿਖਤ(ਜੋੜੋ, \"\"); ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } ਜੇ ਜੋੜੋ(\"ਅ\") != 3 { ਵਾਪਸ 3; } ਵਾਪਸ 42;",
        "text-namesake": "ਕੰਮ ਸੌਂਪਚਲਾਓਲਿਖਤ(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; }\n" + M % "ਵਾਪਸ ਸੌਂਪਚਲਾਓਲਿਖਤ(42);",
        "text-arity-few": "ਕੰਮ w(s: ਲਿਖਤ) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w); ਵਾਪਸ 42;",
        "text-arity-many": "ਕੰਮ w(s: ਲਿਖਤ) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\", \"y\"); ਵਾਪਸ 42;",
        "text-i32-worker": "ਕੰਮ w(v: ਪੂਰਨ੩੨) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42;",
        "text-two-param": "ਕੰਮ w(a: ਲਿਖਤ, b: ਲਿਖਤ) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42;",
        "text-text-result": "ਕੰਮ w(s: ਲਿਖਤ) -> ਲਿਖਤ { ਵਾਪਸ s; }\n" + M % "ਰੱਖ h = ਮੁੱਲਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42;",
        "text-i32-capture": "ਕੰਮ w(s: ਲਿਖਤ) { }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, 1); ਵਾਪਸ 42;",
        "text-bool-capture": "ਕੰਮ w(s: ਲਿਖਤ) { }\n" + M % "ਰੱਖ h = ਮੁੱਲਚਲਾਓਲਿਖਤ(w, ਸੱਚ); ਵਾਪਸ 42;",
        "text-unknown": M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(ਅਣਜਾਣ, \"x\"); ਵਾਪਸ 42;",
        "text-local-shadow": "ਕੰਮ w(s: ਲਿਖਤ) { }\n" + M % "ਬਦਲ w = 1; ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42;",
        "text-partition-mix": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16];\nਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; }\n" + M % "ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42;",
        "text-partition-mix-rev": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16];\nਕੰਮ w(s: ਲਿਖਤ) { }\n" + M % "ਰੱਖ b = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਵਾਪਸ 42;",
        "text-interrupt-context": "ਕੰਮ w(s: ਲਿਖਤ) { }\nਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); }\n" + M % "ਵਾਪਸ 42;",
        "text-plain-storage": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਲਿਖਤ; 1];\nਕੰਮ w(s: ਲਿਖਤ) { a[0] = s; }\n" + M % "ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h);",
        # v0.12-39 closure slice 1: ikko explicit
        # ਪੂਰਨ੩੨/ਲਿਖਤ capture by value, ਬੰਦਕੰਮ local/
        # param vich, indirect call; escape/borrow
        # dono-reject. v0.12-42 slice 2 (closure2-*):
        # do capture har ਪੂਰਨ੩੨/ਲਿਖਤ combination/order
        # vich, triple {ptr, cap, cap}, captures-first
        # indirect call; galat count/type/order, escape,
        # capture-assign dono-reject.
        "closure-i32-literal": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(22);",
        "closure-text-literal": M % "ਰੱਖ s = \"ਪੰਜਾਬੀ\"; ਰੱਖ c: ਬੰਦਕੰਮ<ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + y; }; ਵਾਪਸ c(24);",
        "closure-pair": "ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }\n" + M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 20); ਵਾਪਸ c(22);",
        "closure-pass-param": "ਕੰਮ ਲਾਗੂ(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ c(y); }\n" + M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ ਲਾਗੂ(c, 22);",
        "closure-copy-reassign": M % "ਬਦਲ x = 20; ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਰੱਖ d = c; c = c; ਜੇ d(22) != 42 { ਵਾਪਸ 1; } ਵਾਪਸ c(22);",
        "closure-zero-unit": M % "ਬਦਲ x = 42; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>() -> ਖਾਲੀ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] () { }; c(); ਰੱਖ d: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] () -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }; ਵਾਪਸ d();",
        "closure-multi-param": M % "ਬਦਲ x = 37; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨, g: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + a + b + e + f + g; }; ਵਾਪਸ c(1, 1, 1, 1, 1);",
        "closure-nested": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ d: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [y: ਪੂਰਨ੩੨] (z: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ y + z; }; ਵਾਪਸ x + d(0); }; ਵਾਪਸ c(22);",
        "closure-capture-by-value": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; x = 100; ਵਾਪਸ c(22);",
        "closure-shadow-call": "ਕੰਮ c(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n" + M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(22);",
        "closure-in-loop": M % "ਬਦਲ i = 0; ਬਦਲ sum = 0; ਜਦਤੱਕ i < 3 { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [i: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ i + y; }; sum = sum + c(10); i = i + 1; } ਵਾਪਸ sum + 9;",
        "closure-no-context": M % "ਬਦਲ x = 20; ਰੱਖ c = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ 42;",
        "closure-wrong-capture-type": M % "ਬਦਲ x = ਸੱਚ; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(42);",
        "closure-bool-capture-type": M % "ਬਦਲ x = ਸੱਚ; ਰੱਖ c: ਬੰਦਕੰਮ<ਤਰਕ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਤਰਕ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ y; }; ਵਾਪਸ c(42);",
        "closure-i64-capture-type": M % "ਬਦਲ x: ਪੂਰਨ੬੪ = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੬੪>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੬੪] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ y; }; ਵਾਪਸ c(42);",
        "closure-ref-capture": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: &ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ y; }; ਵਾਪਸ c(42);",
        "closure-two-captures": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(22);",
        "closure-implicit-capture": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y + z; }; ਵਾਪਸ c(22);",
        "closure-unknown-capture": M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(42);",
        "closure-worker-mismatch": "ਕੰਮ w(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }\n" + M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20); ਵਾਪਸ c(22);",
        "closure-worker-unknown": M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਅਣਜਾਣ, 20); ਵਾਪਸ c(22);",
        "closure-worker-shadow": "ਕੰਮ w(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }\n" + M % "ਬਦਲ w = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20); ਵਾਪਸ c(22);",
        "closure-worker-interrupt": "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { }\n" + M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਘੜੀ, 20); ਵਾਪਸ c(22);",
        "closure-worker-extern": "ਬਾਹਰੀ ਕੰਮ w(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n" + M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20); ਵਾਪਸ c(22);",
        "closure-call-arity": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(1, 2);",
        "closure-call-type": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(ਸੱਚ);",
        "closure-return-escape": "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c; }\n" + M % "ਵਾਪਸ 42;",
        "closure-extern-param": "ਬਾਹਰੀ ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n" + M % "ਵਾਪਸ 42;",
        "closure-struct-field": "ਬਣਤਰ A { c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ }\n" + M % "ਵਾਪਸ 42;",
        "closure-enum-payload": "ਚੋਣ A { ਕੁਝ(ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) }\n" + M % "ਵਾਪਸ 42;",
        "closure-storage": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨; 1];\n" + M % "ਵਾਪਸ 42;",
        "closure-equality": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਜੇ c == c { ਵਾਪਸ 42; } ਵਾਪਸ 0;",
        "closure-arithmetic": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c + 1;",
        "closure-field": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c.ਖੇਤਰ;",
        "closure-borrow": M % "ਬਦਲ x = 20; ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਰੱਖ r = &c; ਵਾਪਸ c(22);",
        "closure-raw-inner": M % "ਰੱਖ p: *ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਖਾਲੀਪਤਾ; ਵਾਪਸ 42;",
        "closure-six-params": "ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) { }\n" + M % "ਵਾਪਸ 42;",
        "closure-text-param": "ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਲਿਖਤ) -> ਪੂਰਨ੩੨) { }\n" + M % "ਵਾਪਸ 42;",
        "closure-text-result": "ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਲਿਖਤ) { }\n" + M % "ਵਾਪਸ 42;",
        "closure-capture-assign": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { x = y; ਵਾਪਸ x; }; ਵਾਪਸ c(22);",
        "closure-sizeof": M % "ਵਾਪਸ ਆਕਾਰ(ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨);",
        "closure-interrupt-call": "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਰੱਖ z = c(22); }\n" + M % "ਵਾਪਸ 42;",
        "closure-namesake": "ਕੰਮ ਬੰਦਕੰਮ() { }\n" + M % "ਵਾਪਸ 42;",
        "closure2-i32-i32-literal": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; x = 100; z = 100; ਵਾਪਸ c(21);",
        "closure2-i32-text-literal": M % "ਬਦਲ x = 20; ਰੱਖ s = \"ਪੰਜਾਬੀ\"; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + ਲੰਬਾਈ(s) + y; }; x = 100; ਵਾਪਸ c(4);",
        "closure2-text-i32-literal": M % "ਰੱਖ s = \"ਪੰਜਾਬੀ\"; ਬਦਲ z = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਲਿਖਤ, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [s: ਲਿਖਤ, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + z + y; }; z = 100; ਵਾਪਸ c(4);",
        "closure2-text-text-literal": M % "ਰੱਖ s = \"ਪੰਜਾਬੀ\"; ਰੱਖ t = \"ਅ\"; ਰੱਖ c: ਬੰਦਕੰਮ<ਲਿਖਤ, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [s: ਲਿਖਤ, t: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + ਲੰਬਾਈ(t) + y; }; ਵਾਪਸ c(21);",
        "closure2-pair": "ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }\n" + M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 20, 1); ਵਾਪਸ c(21);",
        "closure2-pass-param": "ਕੰਮ ਲਾਗੂ(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ c(y); }\n" + M % "ਬਦਲ x = 20; ਰੱਖ s = \"ਪੰਜਾਬੀ\"; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + ਲੰਬਾਈ(s) + y; }; ਵਾਪਸ ਲਾਗੂ(c, 4);",
        "closure2-copy-reassign": "ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }\n" + M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਰੱਖ d = c; c = ਬੰਦਕੰਮ(ਜੋੜੋ, 20, 1); ਜੇ d(21) != 42 { ਵਾਪਸ 1; } ਵਾਪਸ c(21);",
        "closure2-zero-unit": M % "ਬਦਲ x = 40; ਬਦਲ z = 2; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() -> ਖਾਲੀ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] () { }; c(); ਰੱਖ d: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] () -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z; }; ਵਾਪਸ d();",
        "closure2-four-params": M % "ਬਦਲ x = 37; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + a + b + e + f; }; ਵਾਪਸ c(1, 1, 1, 1);",
        "closure2-nested": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ d: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨] (w: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y + w; }; ਵਾਪਸ z + d(0); }; ਵਾਪਸ c(21);",
        "closure2-same-sig-distinct": "ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z; }\n" + M % "ਰੱਖ a: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 20, 22); ਰੱਖ b: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 20); ਰੱਖ f: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਜੋੜੋ; ਜੇ a() != 42 { ਵਾਪਸ 1; } ਜੇ b(22) != 42 { ਵਾਪਸ 2; } ਵਾਪਸ f(20, 22);",
        "closure2-same-sig-rev": "ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z; }\n" + M % "ਰੱਖ f: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਜੋੜੋ; ਰੱਖ b: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 20); ਰੱਖ a: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 20, 22); ਜੇ f(20, 22) != 42 { ਵਾਪਸ 1; } ਜੇ b(22) != 42 { ਵਾਪਸ 2; } ਵਾਪਸ a();",
        "closure2-no-context": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਵਾਪਸ 42;",
        "closure2-count-literal-few": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(22);",
        "closure2-pair-count-few": "ਕੰਮ w(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }\n" + M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20); ਵਾਪਸ c(22);",
        "closure2-pair-count-many": "ਕੰਮ w(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }\n" + M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20, 1, 1); ਵਾਪਸ c(21);",
        "closure2-three-literal": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਬਦਲ q = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨, q: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + q + y; }; ਵਾਪਸ c(20);",
        "closure2-three-type": "ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨) { }\n" + M % "ਵਾਪਸ 42;",
        "closure2-wrong-type-second": M % "ਬਦਲ x = 20; ਰੱਖ s = \"ਅ\"; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(22);",
        "closure2-order-worker": "ਕੰਮ w(s: ਲਿਖਤ, x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }\n" + M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20, \"ਅ\"); ਵਾਪਸ c(22);",
        "closure2-order-exprs": "ਕੰਮ w(x: ਪੂਰਨ੩੨, s: ਲਿਖਤ, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }\n" + M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, \"ਅ\", 20); ਵਾਪਸ c(22);",
        "closure2-bool-second": M % "ਬਦਲ x = 20; ਬਦਲ z = ਸੱਚ; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਤਰਕ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਤਰਕ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(22);",
        "closure2-ref-second": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: &ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(22);",
        "closure2-duplicate-capture": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(22);",
        "closure2-capture-param-dup": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }; ਵਾਪਸ c(42);",
        "closure2-implicit": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਬਦਲ q = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y + q; }; ਵਾਪਸ c(20);",
        "closure2-unknown-second": M % "ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਵਾਪਸ c(21);",
        "closure2-capture-assign": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { z = y; ਵਾਪਸ x + z; }; ਵਾਪਸ c(21);",
        "closure2-return-escape": "ਕੰਮ f(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨) -> ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਵਾਪਸ c; }\n" + M % "ਵਾਪਸ 42;",
        "closure2-extern-param": "ਬਾਹਰੀ ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n" + M % "ਵਾਪਸ 42;",
        "closure2-struct-field": "ਬਣਤਰ A { c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ }\n" + M % "ਵਾਪਸ 42;",
        "closure2-enum-payload": "ਚੋਣ A { ਕੁਝ(ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) }\n" + M % "ਵਾਪਸ 42;",
        "closure2-storage": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨; 1];\n" + M % "ਵਾਪਸ 42;",
        "closure2-equality": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਜੇ c == c { ਵਾਪਸ 42; } ਵਾਪਸ 0;",
        "closure2-borrow": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਰੱਖ r = &c; ਵਾਪਸ c(21);",
        "closure2-sizeof": M % "ਵਾਪਸ ਆਕਾਰ(ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨);",
        "closure2-interrupt-call": "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਰੱਖ q = c(21); }\n" + M % "ਵਾਪਸ 42;",
        "closure2-call-arity": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਵਾਪਸ c(1, 2);",
        "closure2-five-params": "ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) { }\n" + M % "ਵਾਪਸ 42;",
        "closure2-worker-mismatch": "ਕੰਮ w(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }\n" + M % "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20, 1); ਵਾਪਸ c(21);",
        "closure2-assign-one-to-two": M % "ਬਦਲ x = 20; ਬਦਲ z = 1; ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਰੱਖ d: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; c = d; ਵਾਪਸ c(21);",
    }
    sync_reject = {"load-release", "load-acqrel",
                   "store-acquire", "store-acqrel",
                   "unknown-order", "order-number",
                   "atomic-arity-few", "atomic-arity-many",
                   "add-arity", "fence-arity",
                   "fence-no-unsafe", "atomic-no-unsafe",
                   "spawn-unknown", "spawn-arg",
                   "spawn-param-fn", "spawn-bool-ret",
                   "spawn-text-ret", "join-arity",
                   "spawn-nonfn", "atomic-float",
                   "mutex-builtin", "plain-write-threaded",
                   "plain-read-threaded",
                   "plain-unsafe-threaded",
                   "pair-arity-few", "pair-arity-many",
                   "pair-one-param", "pair-three-param",
                   "pair-text-worker", "pair-text-capture",
                   "pair-bool-capture", "pair-unknown",
                   "pair-local-shadow", "pair-partition-mix",
                   "pair-partition-mix-rev",
                   "pair-interrupt-context",
                   "pair-plain-storage",
                   "box-arity-few", "box-arity-many", "box-two-param", "box-four-param", "box-text-worker", "box-text-capture", "box-unknown", "box-local-shadow", "box-partition-mix", "box-partition-mix-rev", "box-interrupt-context", "box-plain-storage", "box4-arity-few", "box4-arity-many", "box4-bool-capture", "box-plain-storage",
                   "box5-arity-few", "box5-arity-many", "box6-arity-few", "box6-arity-many", "box5-four-param", "box5-six-param", "box6-five-param", "box5-text-worker", "box5-text-capture", "box6-bool-capture", "box5-unknown", "box5-local-shadow", "box5-partition-mix", "box6-partition-mix-rev", "box5-interrupt-context", "box6-interrupt-context", "box5-plain-storage", "text-arity-few", "text-arity-many", "text-i32-worker", "text-two-param", "text-text-result", "text-i32-capture", "text-bool-capture", "text-unknown", "text-local-shadow", "text-partition-mix", "text-partition-mix-rev", "text-interrupt-context", "text-plain-storage",
                   "closure-no-context", "closure-wrong-capture-type", "closure-bool-capture-type", "closure-i64-capture-type", "closure-ref-capture", "closure-two-captures", "closure-implicit-capture", "closure-unknown-capture", "closure-worker-mismatch", "closure-worker-unknown", "closure-worker-shadow", "closure-worker-interrupt", "closure-worker-extern", "closure-call-arity", "closure-call-type", "closure-return-escape", "closure-extern-param", "closure-struct-field", "closure-enum-payload", "closure-storage", "closure-equality", "closure-arithmetic", "closure-field", "closure-borrow", "closure-raw-inner", "closure-six-params", "closure-text-param", "closure-text-result", "closure-capture-assign", "closure-sizeof", "closure-interrupt-call", "closure-namesake", "closure2-no-context", "closure2-count-literal-few", "closure2-pair-count-few", "closure2-pair-count-many", "closure2-three-literal", "closure2-three-type", "closure2-wrong-type-second", "closure2-order-worker", "closure2-order-exprs", "closure2-bool-second", "closure2-ref-second", "closure2-duplicate-capture", "closure2-capture-param-dup", "closure2-implicit", "closure2-unknown-second", "closure2-capture-assign", "closure2-return-escape", "closure2-extern-param", "closure2-struct-field", "closure2-enum-payload", "closure2-storage", "closure2-equality", "closure2-borrow", "closure2-sizeof", "closure2-interrupt-call", "closure2-call-arity", "closure2-five-params", "closure2-worker-mismatch", "closure2-assign-one-to-two"}
    def _synth_sync_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, src_text = item
        cdir = work / f"synth-sync_cases-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"sync/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, cdir)
        e_bin = cdir / "emit-bin"
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"sync/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"sync/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"sync/{name}: emitter build ok, stage0 reject")
        else:
            with tally_lock:
                both_reject += 1
            if name not in sync_reject:
                mismatches.append(f"sync/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_sync_cases, sync_cases.items()))



    # E113 conformance v0.6-20 (partial): debug/release
    # preserve defined synchronization + observable device
    # effects. Sync program stage0 -O0/-O2 ate emitter IR
    # clang -O0/-O2, chaaron raah ikko exit/stdout. Real
    # device MMIO hale partial hai (conformance note), eh
    # sirf emitter IR da O0/O2 hissa verify karda hai.
    # E114 O0/O2 representative vadhao: arithmetic, loop,
    # struct/enum, string, float ate trap program vi chaaron
    # raah (stage0 -O0/-O2, emitter IR clang -O0/-O2) ikko
    # exit/stdout. Trap case vich signal vi barabar hona
    # chahida hai (O2 trap hatave taan UB/invalid IR da
    # sanket). Value = (src, expected-exit; 0 = trap).
    opt_cases = {
        "atomic-thread": (sync_cases["thread-two"], 42),
        "volatile-seq": (sync_cases["volatile-seq"], 42),
        "fence-between": (sync_cases["fence-between"], 42),
        "add-orders": (sync_cases["add-orders"], 42),
        "storage-cell": (sync_cases["storage-cell"], 42),
        "arithmetic": (M % ("ਰੱਖ a = ਦਲੀਲਗਿਣਤੀ() + 22; "
                            "ਰੱਖ b = a * 2 - 4; "
                            "ਜੇ b / 2 == 21 { ਵਾਪਸ b; } "
                            "ਵਾਪਸ 1;"), 42),
        "loop-nested": (cf_cases["nested-break-continue"],
                        38),
        "struct-field": (se_cases["field-order"], 42),
        "enum-match": (se_cases["enum-copy"], 42),
        "string-compare": (string_cases["compare"], 42),
        "string-slice": (string_cases["slice-mid"], 39),
        "float-nan": (float_cases["nan"], 42),
        "float-neg-zero": (float_cases["neg-zero"], 42),
        "trap-div-zero": (trap_cases["div-zero"], 0),
        "trap-overflow": (trap_cases["overflow-add"], 0),
        "trap-oob": (trap_cases["oob-read"], 0),
        "trap-stdout": (trap_cases["stdout-before-trap"],
                        0),
    }
    def _synth_opt_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, (src_text, expect) = item
        for opt in ("-O0", "-O2"):
            cdir = work / f"synth-opt-{name}{opt}"
            cdir.mkdir()
            src = cdir / "src.nirmal"
            src.write_text(src_text, encoding="utf-8")
            cases.append((f"opt/{name}{opt}", src, False, None))
            s_bin = cdir / "stage0-bin"
            s_rc, _ = run([str(stage0), "build", str(src),
                           "--single-core", opt,
                           "-o", str(s_bin)])
            e_rc, ir = run([str(emitter), str(src)])
            e_ok = False
            if e_rc == 42 and ir:
                ll = cdir / "out.ll"
                ll.write_bytes(ir)
                host = ([str(HOST_IO_O)] if HOST_IO_O else
                        [str(ROOT / "compiler/src/host_io.c"),
                         "-I", str(ROOT / "compiler/src")])
                c_rc, _ = run([CLANG, opt, str(ll)] + host +
                              ["-o", str(cdir / "emit-bin")])
                e_ok = c_rc == 0
            if s_rc == 0 and e_ok:
                s_run, s_out = run([str(s_bin)], timeout=10)
                e_run, e_out = run([str(cdir / "emit-bin")],
                                   timeout=10)
                # expect 0 = trap: signal/exit dono barabar
                # ate nonzero; nahi taan exact expected code.
                ok = (s_run == e_run and s_out == e_out
                      and (s_run != 0 if expect == 0
                           else s_run == expect))
                if ok:
                    with tally_lock:
                        match += 1
                else:
                    mismatches.append(
                        f"opt/{name}{opt}: stage0 rc={s_run} "
                        f"out={s_out[:60]!r} emitter "
                        f"rc={e_run} out={e_out[:60]!r}")
            elif s_rc == 0:
                with tally_lock:
                    stage0_only += 1
                mismatches.append(
                    f"opt/{name}{opt}: stage0 ok, emitter fail")
            elif e_ok:
                with tally_lock:
                    emitter_only += 1
                mismatches.append(
                    f"opt/{name}{opt}: emitter ok, stage0 fail")
            else:
                with tally_lock:
                    both_reject += 1
                mismatches.append(
                    f"opt/{name}{opt}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_opt_cases, opt_cases.items()))

    # E115 sanitizer differential: ohi representative
    # program (opt_cases) emitter IR clang -O1
    # -fsanitize=address,undefined -fno-sanitize-recover=all
    # naal compile+run, stage0 -O2 barabar exit/stdout ate
    # stderr khaali (koi sanitizer report nahi). Trap case
    # vich intentional trap signal barabar hona chahida hai
    # ate sanitizer report nahi auna chahida (checked
    # arithmetic/OOB trap UB ton pehlan rukda hai). Local
    # clang da sanitizer runtime na mile taan gcc naal link
    # fallback hai (clang-instrumented object, gcc libasan);
    # dono fail hon taan mismatch hai, chup-chaap skip nahi.
    san_flags = ["-fsanitize=address,undefined",
                 "-fno-sanitize-recover=all"]
    host_san = work / "host_io_san.o"
    run([CLANG, "-O1"] + san_flags +
        ["-c", str(ROOT / "compiler/src/host_io.c"),
         "-I", str(ROOT / "compiler/src"),
         "-o", str(host_san)])
    def _synth_san_cases(item):
        nonlocal match, both_reject, stage0_only, emitter_only
        name, (src_text, expect) = item
        cdir = work / f"synth-san-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"san/{name}", src, False, None))
        s_bin = cdir / "stage0-bin"
        s_rc, _ = run([str(stage0), "build", str(src),
                       "--single-core", "-O2",
                       "-o", str(s_bin)])
        e_rc, ir = run([str(emitter), str(src)])
        e_ok = False
        if e_rc == 42 and ir and host_san.exists():
            ll = cdir / "out.ll"
            ll.write_bytes(ir)
            obj = cdir / "emit.o"
            c_rc, _ = run([CLANG, "-O1"] + san_flags +
                          ["-c", str(ll), "-o", str(obj)])
            if c_rc == 0:
                for linker in (CLANG, "gcc"):
                    l_rc, _ = run([linker] + san_flags +
                                  [str(obj), str(host_san),
                                   "-o",
                                   str(cdir / "emit-bin")])
                    if l_rc == 0:
                        e_ok = True
                        break
        if s_rc == 0 and e_ok:
            s_run, s_out = run([str(s_bin)], timeout=10)
            env = dict(os.environ)
            env["ASAN_OPTIONS"] = "detect_leaks=1"
            env["UBSAN_OPTIONS"] = "halt_on_error=1"
            try:
                p = subprocess.run(
                    [str(cdir / "emit-bin")],
                    capture_output=True, timeout=10, env=env)
                e_run, e_out, e_err = (p.returncode,
                                       p.stdout, p.stderr)
            except subprocess.TimeoutExpired:
                e_run, e_out, e_err = "timeout", b"", b""
            ok = (s_run == e_run and s_out == e_out
                  and not e_err
                  and (s_run != 0 if expect == 0
                       else s_run == expect))
            if ok:
                with tally_lock:
                    match += 1
            else:
                mismatches.append(
                    f"san/{name}: stage0 rc={s_run} "
                    f"out={s_out[:60]!r} emitter rc={e_run} "
                    f"out={e_out[:60]!r} "
                    f"stderr={e_err[:200]!r}")
        elif s_rc == 0:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"san/{name}: stage0 ok, sanitizer build fail")
        elif e_ok:
            with tally_lock:
                emitter_only += 1
            mismatches.append(
                f"san/{name}: sanitizer ok, stage0 fail")
        else:
            with tally_lock:
                both_reject += 1
            mismatches.append(f"san/{name}: dono build fail")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_san_cases, opt_cases.items()))

    # E116 cross-target IR verify: ohi representative
    # program (opt_cases) emitter IR clang
    # --target=aarch64-linux-gnu ate riscv64-linux-gnu
    # -O2 -c compile-only, object da ELF e_machine verify
    # (aarch64=183, riscv=243) taan asal cross object
    # banya hai, host object nahi. Emitter IR vich target
    # triple/datalayout nahi hai, is layi ikko IR dono
    # target te janda hai. x86-specific intrinsic wale
    # program (register rsp/rbp llvm.read_register,
    # interrupt x86_intrcc) cross case vicho bahar ne:
    # Native object must succeed; explicit policy must reject retargeting.
    # Raw clang can accept x86_intrcc on AArch64, so its exit status alone
    # cannot establish support. host_io.c cross compile nahi hunda
    # (sysroot libc headers missing), is layi eh sirf
    # emitter IR da compile-only verify hai, cross run
    # da dawa nahi. Target support na mile taan compile
    # fail mismatch hai, chup-chaap skip nahi.
    cross_targets = {"aarch64-linux-gnu": 183,
                     "riscv64-linux-gnu": 243}
    def _elf_machine(path):
        try:
            head = path.read_bytes()[:20]
        except OSError:
            return None
        if len(head) < 20 or head[:4] != b"\x7fELF":
            return None
        return int.from_bytes(head[18:20], "little")
    def _checked_cross_object(ir, ll, target, obj):
        try:
            require_portable_ir(ir, target)
        except UnsupportedRetarget as exc:
            return "policy-reject", str(exc)
        except ValueError as exc:
            return "invalid-ir", str(exc)
        rc, _ = run([CLANG, f"--target={target}", "-O2", "-c",
                     str(ll), "-o", str(obj)])
        return rc, ""

    def _synth_cross_cases(item):
        nonlocal match, stage0_only
        name, (src_text, _expect) = item
        cdir = work / f"synth-cross-{name}"
        cdir.mkdir()
        src = cdir / "src.nirmal"
        src.write_text(src_text, encoding="utf-8")
        e_rc, ir = run([str(emitter), str(src)])
        ll = cdir / "out.ll"
        if e_rc == 42 and ir:
            ll.write_bytes(ir)
        for target, machine in cross_targets.items():
            cases.append((f"cross/{name}/{target}", src,
                          False, None))
            obj = cdir / f"out-{target}.o"
            c_rc, reason = None, "missing emitted IR"
            if ll.exists():
                c_rc, reason = _checked_cross_object(ir, ll, target, obj)
            if c_rc == 0 and _elf_machine(obj) == machine:
                with tally_lock:
                    match += 1
            else:
                with tally_lock:
                    stage0_only += 1
                mismatches.append(
                    f"cross/{name}/{target}: compile rc="
                    f"{c_rc} e_machine={_elf_machine(obj)} "
                    f"expected {machine} reason={reason}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_cross_cases,
                      opt_cases.items()))
    # x86-specific: validate the real native object and fail closed
    # at both supported CLI boundaries and the experimental probe guard.
    # Do not count an LLVM crash/timeout as a successful rejection.
    def _synth_cross_x86(item):
        nonlocal match, stage0_only
        name, fixture = item
        cdir = work / f"synth-cross-x86-{name}"
        cdir.mkdir()
        src = FIXTURES / fixture
        e_rc, ir = run([str(emitter), str(src)])
        ll = cdir / "out.ll"
        native = cdir / "native.o"
        if e_rc == 42 and ir:
            ll.write_bytes(ir)
        n_rc = None
        if ll.exists():
            n_rc, _ = run([CLANG, "-O2", "-c", str(ll),
                           "-o", str(native)])
        expected = {"register": "register read",
                    "interrupt": "x86 interrupt calling convention"}[name]
        for target in cross_targets:
            cases.append((f"cross-x86/{name}/{target}",
                          src, False, None))
            obj = cdir / f"out-{target}.o"
            stage_obj = cdir / f"stage0-{target}.o"
            c_rc, reason = None, "missing emitted IR"
            if ll.exists():
                c_rc, reason = _checked_cross_object(ir, ll, target, obj)
            s_rc, _ = run([str(stage0), "emit-obj", str(src),
                           "--target", target, "-o", str(stage_obj)])
            emit_rc, _ = run([str(emitter), str(src), "--target", target])
            if (n_rc == 0 and _elf_machine(native) == 62
                    and c_rc == "policy-reject" and expected in reason
                    and not obj.exists()
                    and isinstance(s_rc, int) and s_rc > 0
                    and not stage_obj.exists() and emit_rc == 1):
                with tally_lock:
                    match += 1
            else:
                with tally_lock:
                    stage0_only += 1
                mismatches.append(
                    f"cross-x86/{name}/{target}: native rc={n_rc} "
                    f"native_machine={_elf_machine(native)} "
                    f"guard={c_rc} reason={reason} "
                    f"stage0_target_rc={s_rc} emitter_target_rc={emit_rc} "
                    f"cross_object={obj.exists()} stage0_object={stage_obj.exists()}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_cross_x86,
                      [("register", "register.nirmal"),
                       ("interrupt",
                        "interrupt.nirmal")]))

    # E117 IR verifier + opt pipeline: opt tool available
    # nahi, is layi clang equivalent — clang -x ir parse
    # module verify karda hai (type mismatch wali IR
    # reject hundi hai, hath naal test kita), ate
    # clang -O2 -S -emit-llvm optimizer pipeline chala ke
    # IR dobara chhapda hai. Representative 17 program +
    # self-emit (emitter apna source) verify hunde ne;
    # IR bytes pehlan (emitter) ate baad (clang -O2)
    # kul ginati print hundi hai. Chhote program vich
    # -O2 IR header (datalayout/triple/attributes) karke
    # wadda ho sakda hai, is layi per-case chhota hona
    # shart nahi, sirf verify + pipeline safal hona hai.
    ir_sizes = []  # (emitter bytes, clang -O2 bytes)
    def _synth_verify_cases(item):
        nonlocal match, stage0_only
        name, src = item
        cdir = work / f"synth-verify-{name}"
        cdir.mkdir()
        e_rc, ir = run([str(emitter), str(src)])
        ll = cdir / "out.ll"
        if e_rc == 42 and ir:
            ll.write_bytes(ir)
        cases.append((f"verify/{name}", src, False, None))
        v_rc = o_rc = None
        o2 = cdir / "o2.ll"
        if ll.exists():
            v_rc, _ = run([CLANG, "-x", "ir", "-c", str(ll),
                           "-o", str(cdir / "verify.o")])
            o_rc, _ = run([CLANG, "-x", "ir", "-O2", "-S",
                           "-emit-llvm", str(ll),
                           "-o", str(o2)])
        if v_rc == 0 and o_rc == 0 and o2.exists():
            with tally_lock:
                match += 1
                ir_sizes.append((len(ir), o2.stat().st_size))
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"verify/{name}: verify rc={v_rc} "
                f"o2 rc={o_rc}")
    verify_items = []
    for name, (src_text, _expect) in opt_cases.items():
        vdir = work / f"verify-src-{name}"
        vdir.mkdir()
        vsrc = vdir / "src.nirmal"
        vsrc.write_text(src_text, encoding="utf-8")
        verify_items.append((name, vsrc))
    verify_items.append(
        ("self-emit",
         ROOT / "compiler/selfhost/emitter.nirmal"))
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_verify_cases, verify_items))
    if ir_sizes:
        print(f"ir_verify_cases={len(ir_sizes)} "
              f"ir_bytes={sum(a for a, _ in ir_sizes)} "
              f"o2_bytes={sum(b for _, b in ir_sizes)}")

    # E131 load pattern analysis: self-emit IR vich load
    # sab ton wadda hissa hai (9208 load, 227642 B,
    # 18.9%), par 7670 local alloca load ne ate stage0
    # vi ikko ginati (9209) paunda hai — alloca model
    # dono compiler da hai. Same-block redundant load
    # sirf 90 (2247 B); call paar cache rakho taan vi
    # 394 (9780 B, 0.8%). Emitter vich value cache
    # invalidation (store/call/branch/loop) risky hai
    # ate fayda chhota, is layi cache nahi paya: clang
    # mem2reg -O2 te load 9208 -> 3041 (-67%) ate
    # alloca 1546 -> 31 kar dinda hai. Eh section ohi
    # proof har vaar verify karda hai: representative
    # 17 + self-emit, emitter IR vs clang -O2 reprint
    # load/alloca ginati; kul load ate alloca dono
    # ghatne chahide ne, nahi taan mismatch.
    mem_counts = []  # (load pehlan, load baad,
    #                   alloca pehlan, alloca baad)
    def _synth_mem2reg_cases(item):
        nonlocal match, stage0_only
        name, src = item
        cdir = work / f"synth-mem2reg-{name}"
        cdir.mkdir()
        e_rc, ir = run([str(emitter), str(src)])
        ll = cdir / "out.ll"
        if e_rc == 42 and ir:
            ll.write_bytes(ir)
        cases.append((f"mem2reg/{name}", src, False, None))
        o_rc = None
        o2 = cdir / "o2.ll"
        if ll.exists():
            o_rc, _ = run([CLANG, "-x", "ir", "-O2", "-S",
                           "-emit-llvm", str(ll),
                           "-o", str(o2)])
        if o_rc == 0 and o2.exists():
            o2_ir = o2.read_bytes()
            with tally_lock:
                match += 1
                mem_counts.append((
                    ir.count(b"=load "),
                    o2_ir.count(b"= load "),
                    ir.count(b"=alloca "),
                    o2_ir.count(b"= alloca ")))
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"mem2reg/{name}: o2 rc={o_rc}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_mem2reg_cases, verify_items))
    if mem_counts:
        load_a = sum(a for a, _, _, _ in mem_counts)
        load_b = sum(b for _, b, _, _ in mem_counts)
        allo_a = sum(c for _, _, c, _ in mem_counts)
        allo_b = sum(d for _, _, _, d in mem_counts)
        print(f"mem2reg_cases={len(mem_counts)} "
              f"loads={load_a}->{load_b} "
              f"allocas={allo_a}->{allo_b}")
        if not (load_b < load_a and allo_b < allo_a):
            mismatches.append(
                f"mem2reg: loads {load_a}->{load_b} "
                f"allocas {allo_a}->{allo_b} ghatte nahi")

    # E132 icmp pattern analysis: self-emit icmp 5751
    # (165402 B), sab ton wadda pattern range pair
    # (uge/sgt/slt literal) si, par asal waste bool
    # literal si: icmp eq i32 1,1 (186) + 0,1 (611)
    # constant def, ate icmp eq i1 x,0 (293, x==ਝੂਠ).
    # Bool literal hun known-constant temp hai (E124
    # mechanism), bool eq/ne constant fold identity/
    # xor hai; NaN fcmp chhedeya nahi. Eh section
    # representative 17 + self-emit te verify karda
    # hai ke constant bool icmp def koi nahi bacha.
    # E133 range pair single-compare: signed mul ate
    # fused x*a+b da slt+sgt+or pair (self-emit 122
    # vaar / 11365 B) hun sub + ikko icmp ugt hai
    # ((x-lo) u> (hi-lo)); eh section pair pattern
    # 0 vi verify karda hai.
    icmp_counts = []
    def _synth_icmp_cases(item):
        nonlocal match, stage0_only
        name, src = item
        e_rc, ir = run([str(emitter), str(src)])
        cases.append((f"icmp/{name}", src, False, None))
        bad = ir.count(b"=icmp eq i32 1,1") + \
            ir.count(b"=icmp eq i32 0,1") + \
            len(re.findall(
                rb"(%t\w+)=icmp slt (i\d+) (%t\w+),-?\d+\n"
                rb"(%t\w+)=icmp sgt \2 \3,-?\d+\n"
                rb"%t\w+=or i1 \1,\4\n", ir))
        if e_rc == 42 and ir and bad == 0:
            with tally_lock:
                match += 1
                icmp_counts.append(
                    ir.count(b"=icmp ") + ir.count(b"=fcmp "))
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"icmp/{name}: rc={e_rc} const-bool={bad}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_icmp_cases, verify_items))
    if icmp_counts:
        print(f"icmp_cases={len(icmp_counts)} "
              f"icmp_total={sum(icmp_counts)} "
              f"const_bool_icmp=0")

    # E134 call pattern analysis: self-emit call 4016
    # (152062 B, 13.0% IR); top callee nirmal_write
    # 904, f40 401, f13 304, f6 244. Chhote define
    # sirf 2 (<=12 line), tail/musttail 0. Asal safe
    # pattern linkage si: private @fN define external
    # san, clang inline/IPCP ghatt karda si. Hun
    # private @fN internal hai (public/entry/
    # interrupt/drop external barkarar); hand-measure
    # binary -2.4%, self-emit runtime median -2.5%.
    # Eh section representative 17 + self-emit te
    # verify karda hai ke koi private @fN define
    # external nahi bacha.
    call_counts = []
    def _synth_call_cases(item):
        nonlocal match, stage0_only
        name, src = item
        e_rc, ir = run([str(emitter), str(src)])
        cases.append((f"call/{name}", src, False, None))
        bad = len(re.findall(
            rb"(?m)^define (?!internal )[^@\n]*@f\d+\(", ir))
        if e_rc == 42 and ir and bad == 0:
            with tally_lock:
                match += 1
                call_counts.append(len(re.findall(
                    rb"(?m)^(?:%\w+=)?(?:tail |musttail )?"
                    rb"call ", ir)))
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"call/{name}: rc={e_rc} external-fN={bad}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_call_cases, verify_items))
    if call_counts:
        print(f"call_cases={len(call_counts)} "
              f"call_total={sum(call_counts)} "
              f"external_fN=0")

    # E136 storage/global linkage analysis: private
    # storage @gN pehlan hi internal global hai ate
    # string @sN private unnamed_addr constant hai;
    # public storage syntax stage0/emitter dono reject
    # karde ne (E104), is layi koi external storage
    # hai hi nahi. Internal storage ikko module
    # andar thread/atomic access layi safe hai
    # (linkage sirf bahar visibility rokda hai).
    # Eh section representative 17 + self-emit te
    # verify karda hai ke koi @gN/@sN external nahi.
    linkage_counts = []
    def _synth_linkage_cases(item):
        nonlocal match, stage0_only
        name, src = item
        e_rc, ir = run([str(emitter), str(src)])
        cases.append((f"linkage/{name}", src, False, None))
        g_total = len(re.findall(rb"(?m)^@g\d+=", ir))
        g_internal = len(re.findall(
            rb"(?m)^@g\d+=internal global ", ir))
        s_total = len(re.findall(rb"(?m)^@s\d+=", ir))
        s_private = len(re.findall(
            rb"(?m)^@s\d+=private unnamed_addr constant ",
            ir))
        bad = (g_total - g_internal) + (s_total - s_private)
        if e_rc == 42 and ir and bad == 0:
            with tally_lock:
                match += 1
                linkage_counts.append((g_total, s_total))
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"linkage/{name}: rc={e_rc} "
                f"external-g={g_total - g_internal} "
                f"external-s={s_total - s_private}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_linkage_cases, verify_items))
    if linkage_counts:
        print(f"linkage_cases={len(linkage_counts)} "
              f"g_internal={sum(a for a, _ in linkage_counts)} "
              f"s_private={sum(b for _, b in linkage_counts)} "
              f"external_gs=0")

    # E137 function attributes: stage0 har define ate
    # extern declare te noredzone nounwind paunda hai
    # (main nounwind), emitter sirf helpers te paunda
    # si (172 define vicho 7). Nirmal vich exception/
    # unwind hai hi nahi; noredzone kernel/interrupt
    # context layi safe hai. Builtin declare
    # (nirmal_write/pthread/malloc) stage0 barabar
    # plain barkarar; readnone/readonly andaze naal
    # nahi paya. Eh section representative 17 +
    # self-emit te verify karda hai ke har define te
    # nounwind hai.
    attr_counts = []
    def _synth_attr_cases(item):
        nonlocal match, stage0_only
        name, src = item
        e_rc, ir = run([str(emitter), str(src)])
        cases.append((f"attr/{name}", src, False, None))
        defines = re.findall(rb"(?m)^define .*$", ir)
        bad = sum(1 for d in defines
                  if b"nounwind" not in d)
        if e_rc == 42 and ir and defines and bad == 0:
            with tally_lock:
                match += 1
                attr_counts.append(len(defines))
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"attr/{name}: rc={e_rc} "
                f"define-bina-nounwind={bad}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_attr_cases, verify_items))
    if attr_counts:
        print(f"attr_cases={len(attr_counts)} "
              f"define_total={sum(attr_counts)} "
              f"define_bina_nounwind=0")

    # E138 parameter/return attributes: stage0 ate
    # emitter dono param attribute 0 san (self-source
    # 172 define, 331/332 param). Hun sirf internal
    # define te noundef (har param + non-void return),
    # narrow signed signext, unsigned/bool zeroext,
    # reference param nonnull dereferenceable align.
    # Public/entry/main/extern plain barkarar, bahar
    # wala caller promise nahi karda. Eh section
    # representative 17 + self-emit te verify karda
    # hai ke internal define da har param noundef hai
    # ate external define te noundef nahi.
    paramattr_counts = []
    def _synth_paramattr_cases(item):
        nonlocal match, stage0_only
        name, src = item
        e_rc, ir = run([str(emitter), str(src)])
        cases.append((f"paramattr/{name}", src, False, None))
        bad = 0
        total = 0
        for d in re.findall(rb"(?m)^define .*?$", ir):
            m = re.match(
                rb"define (internal )?(?:x86_intrcc )?"
                rb"(?:noundef )?(?:signext |zeroext )?"
                rb"(\S+(?: \{[^}]*\})?) @[^(]+\(([^)]*)\)",
                d)
            if not m:
                bad += 1
                continue
            internal, ret, params = m.groups()
            plist = [p.strip() for p in params.split(b",")
                     if p.strip()]
            if internal:
                total += len(plist)
                if ret != b"void" and b"noundef" not in d.split(b"@")[0]:
                    bad += 1
                bad += sum(1 for p in plist
                           if b" noundef " not in b" " + p)
            elif b"noundef" in d:
                bad += 1
        if e_rc == 42 and ir and bad == 0:
            with tally_lock:
                match += 1
                paramattr_counts.append(total)
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"paramattr/{name}: rc={e_rc} bad={bad}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_paramattr_cases, verify_items))
    if paramattr_counts:
        print(f"paramattr_cases={len(paramattr_counts)} "
              f"internal_param_total={sum(paramattr_counts)} "
              f"paramattr_bad=0")

    # E139 load/store alignment: stage0 self-source te
    # load 9325 vicho sirf 22 align (i8 byte load),
    # store/alloca align 0, storage global align 4
    # (206). Emitter atomic/volatile align pehlan ton
    # si; hun storage global vi element align naal
    # stage0 parity. Har load/store/alloca align +
    # noundef load (!noundef metadata) transform
    # measure kita: IR +18.7%, binary +8 B, runtime
    # noise -- reject, compact IR kharab hunda hai ate
    # mem2reg (E131) zyada load hata hi dinda hai.
    # Eh section representative 17 + self-emit te
    # verify karda hai har @g global align naal hai ate
    # atomic/volatile load/store align bina nahi.
    align_counts = []
    def _synth_align_cases(item):
        nonlocal match, stage0_only
        name, src = item
        e_rc, ir = run([str(emitter), str(src)])
        cases.append((f"align/{name}", src, False, None))
        bad = 0
        total = 0
        for line in ir.splitlines():
            if line.startswith(b"@s"):
                continue
            if re.match(rb"@g\d+=internal global ", line):
                total += 1
                if not re.search(rb",align \d+$", line):
                    bad += 1
            if (b"load atomic " in line
                    or b"store atomic " in line
                    or b"load volatile " in line
                    or b"store volatile " in line
                    or b"atomicrmw " in line
                    or b"cmpxchg " in line):
                if b",align " not in line:
                    bad += 1
        if e_rc == 42 and ir and bad == 0:
            with tally_lock:
                match += 1
                align_counts.append(total)
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"align/{name}: rc={e_rc} bad={bad}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_align_cases, verify_items))
    if align_counts:
        print(f"align_cases={len(align_counts)} "
              f"global_total={sum(align_counts)} "
              f"align_bad=0")

    # E140 branch weight / cold trap path: stage0 ate
    # emitter dono !prof 0 san. Self-emit trap br
    # 2249/5741 cond br, 133 function vich shared trap
    # block. !prof transform measure kita: IR
    # 1206258 -> 1226538 B (+1.68%, 2249 x 9 B +
    # metadata), binary 228912 barabar, runtime
    # 30-run interleaved median 96.32 -> 96.61 ms
    # noise -- reject, compact IR kharab hunda hai.
    # Wajah: trap layout pehlan hi cold hai -- har
    # trap br da normal target agla label fallthrough
    # hai (2249/2249) ate trap block function de
    # akheer te hai (133/133). Eh section
    # representative 17 + self-emit te ohi layout
    # verify karda hai, taan prof bina cold path
    # proof har vaar bane.
    cold_counts = []
    def _synth_cold_cases(item):
        nonlocal match, stage0_only
        name, src = item
        e_rc, ir = run([str(emitter), str(src)])
        cases.append((f"cold/{name}", src, False, None))
        bad = 0
        total = 0
        text = ir.decode("utf-8", "replace")
        if "!prof" in text:
            bad += 1
        for func in text.split("\ndefine ")[1:]:
            lines = func.splitlines()
            trap = None
            for i, line in enumerate(lines):
                if (re.match(r"^L[0-9a-z]+:$", line)
                        and i + 1 < len(lines)
                        and lines[i + 1]
                        == "call void @llvm.trap()"):
                    trap = line[:-1]
                    if lines[i + 2:] != ["unreachable", "}"]:
                        bad += 1
            if trap is None:
                continue
            for i, line in enumerate(lines):
                m = re.match(
                    r"^br i1 [^,]+,label %"
                    + re.escape(trap)
                    + r",label %(L[0-9a-z]+)$", line)
                if m:
                    total += 1
                    if (i + 1 >= len(lines)
                            or lines[i + 1]
                            != m.group(1) + ":"):
                        bad += 1
        if e_rc == 42 and ir and bad == 0:
            with tally_lock:
                match += 1
                cold_counts.append(total)
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"cold/{name}: rc={e_rc} bad={bad}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_cold_cases, verify_items))
    if cold_counts:
        print(f"cold_cases={len(cold_counts)} "
              f"trap_br_total={sum(cold_counts)} "
              f"cold_bad=0")

    # E141 loop metadata / vectorize: stage0 ate
    # emitter dono !llvm.loop 0 san. Array bench
    # (benchmarks/src/array.nirmal) clang -O2 te bina
    # metadata hi vectorize hunda hai: emitter IR 2
    # loop vectorized (width 4, interleave 2), stage0
    # IR 1; sirf outer pass loop nahi hunda. Har
    # backedge br te !llvm.loop vectorize.enable
    # transform measure kita: array IR 2331 -> 2438 B,
    # self-emit IR 1206258 -> 1209823 B (+3565,
    # +0.30%, 250 backedge), vectorized ginati ohi,
    # clang transform-warning dinda hai (force hoya
    # outer loop vi nahi vectorize hunda), runtime
    # 30-run interleaved median noise barabar --
    # reject, fayda measure nahi hoya. Wajah: clang
    # cost model aap vectorize kar dinda hai; checked
    # overflow/bounds trap wala inner loop vi. Eh
    # section representative 17 + self-emit te
    # !llvm.loop 0 ate backedge ginati verify karda
    # hai, ate array bench te clang -Rpass naal
    # emitter vectorized loop >= 1 proof har vaar
    # bane (stage0 ginati print, assert nahi).
    loop_counts = []
    def _synth_loop_cases(item):
        nonlocal match, stage0_only
        name, src = item
        e_rc, ir = run([str(emitter), str(src)])
        cases.append((f"loop/{name}", src, False, None))
        text = ir.decode("utf-8", "replace")
        bad = 1 if "!llvm.loop" in text else 0
        total = 0
        for func in text.split("\ndefine ")[1:]:
            seen = set()
            for line in func.splitlines():
                m = re.match(r"^([A-Za-z][A-Za-z0-9_]*):$",
                             line)
                if m:
                    seen.add(m.group(1))
                    continue
                m = re.match(
                    r"^br (?:label %|i1 [^,]+,label %)"
                    r"([A-Za-z][A-Za-z0-9_]*)"
                    r"(?:,label %([A-Za-z][A-Za-z0-9_]*))?$",
                    line)
                if m and (m.group(1) in seen
                          or (m.group(2)
                              and m.group(2) in seen)):
                    total += 1
        if e_rc == 42 and ir and bad == 0:
            with tally_lock:
                match += 1
                loop_counts.append(total)
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"loop/{name}: rc={e_rc} bad={bad}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_loop_cases, verify_items))
    # Array bench vectorize proof: dono IR clang -O2
    # -Rpass=loop-vectorize naal compile, remark
    # ginati. Emitter >= 1 lazmi, nahi taan mismatch.
    cases.append(("loop/array-vectorize",
                  BENCH / "array.nirmal", False, None))
    vec_counts = {}
    for tag, cmd in (
            ("stage0", [str(stage0), "emit-ir",
                        str(BENCH / "array.nirmal"),
                        "--single-core"]),
            ("emitter", [str(emitter),
                         str(BENCH / "array.nirmal")])):
        rc, ir = run(cmd)
        ll = work / f"loop-{tag}.ll"
        ll.write_bytes(ir)
        p = subprocess.run(
            [CLANG, "-O2", "-Rpass=loop-vectorize",
             "-c", str(ll), "-o",
             str(work / f"loop-{tag}.o")],
            capture_output=True, timeout=60)
        vec_counts[tag] = p.stderr.decode(
            "utf-8", "replace").count("vectorized loop")
        if rc not in (0, 42) or not ir:
            vec_counts[tag] = -1
    if vec_counts.get("emitter", 0) >= 1:
        match += 1
    else:
        stage0_only += 1
        mismatches.append(
            f"loop/array-vectorize: {vec_counts}")
    if loop_counts:
        print(f"loop_cases={len(loop_counts)} "
              f"backedge_total={sum(loop_counts)} "
              f"array_vectorized_stage0="
              f"{vec_counts.get('stage0')} "
              f"array_vectorized_emitter="
              f"{vec_counts.get('emitter')} loop_bad=0")

    # E142 restrict/noalias reject proof: &ਬਦਲ param
    # te noalias guarantee saaf nahi — (1) emitter
    # conflicting borrowed arguments accept karda si
    # (stage0 E111 v0.5-07 reject), hun E142 fix naal
    # dono-reject (borrow synthetic arg-conflict case);
    # (2) stage0 raw-pointer alias f(&ਬਦਲ x, p) jithe
    # p=&ਬਦਲ x hai accept karda hai, matlab language
    # guarantee adhuri hai; (3) noalias transform
    # reference-heavy loop bench (2000x100000, exit 42)
    # 30-run interleaved do vaar median 620.49 ->
    # 622.05 / 598.23 -> 607.31 ms, binary 22296 B
    # barabar, IR +16 B — fayda measure nahi hoya.
    # Shared & te noalias bilkul nahi (shared alias
    # jaiz hai). Eh section representative 17 +
    # self-emit te noalias/restrict 0 verify karda hai
    # taan reject faisla har vaar pakka rahe.
    noalias_counts = []
    def _synth_noalias_cases(item):
        nonlocal match, stage0_only
        name, src = item
        e_rc, ir = run([str(emitter), str(src)])
        cases.append((f"noalias/{name}", src, False, None))
        text = ir.decode("utf-8", "replace")
        bad = text.count("noalias") + text.count("restrict")
        ref_params = text.count(
            "ptr noundef nonnull dereferenceable")
        if e_rc == 42 and ir and bad == 0:
            with tally_lock:
                match += 1
                noalias_counts.append(ref_params)
        else:
            with tally_lock:
                stage0_only += 1
            mismatches.append(
                f"noalias/{name}: rc={e_rc} bad={bad}")
    with concurrent.futures.ThreadPoolExecutor(
            max_workers=JOBS) as pool:
        list(pool.map(_synth_noalias_cases, verify_items))
    if noalias_counts:
        print(f"noalias_cases={len(noalias_counts)} "
              f"ref_param_total={sum(noalias_counts)} "
              f"noalias_bad=0")

    # E172 error output: invalid program te stage0
    # rc1 + stderr message, emitter rc1 + stdout
    # akheer generic error comment (pehlan chup si).
    err_cases = [
        ("unknown-name",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅਣਜਾਣ; }"),
        ("type-mismatch",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਪੂਰਨ੩੨ = ਸੱਚ; ਵਾਪਸ x; }"),
        ("syntax",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = ; ਵਾਪਸ 0; }"),
        ("immutable-assign",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 1; x = 2; ਵਾਪਸ x; }"),
        ("arg-count",
         "ਕੰਮ f(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a; } "
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ f(1, 2); }"),
        ("reserved",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ ਕੰਮ = 1; ਵਾਪਸ ਕੰਮ; }"),
        ("unterminated-string",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = \"abc; ਵਾਪਸ 0; }"),
        ("overflow-literal",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 99999999999999999999; }"),
    ]
    err_ok = 0
    for name, src in err_cases:
        epath = work / f"err-{name}.nirmal"
        epath.write_text(src, encoding="utf-8")
        cases.append((f"error/{name}", epath, True, None))
        sa = subprocess.run(
            [str(stage0), "build", str(epath),
             "--single-core", "-O2", "-o",
             str(work / "err-bin")], capture_output=True)
        eb = subprocess.run([str(emitter), str(epath)],
                            capture_output=True)
        if (sa.returncode == 1 and sa.stderr
                and eb.returncode == 1
                and "; ਗ਼ਲਤੀ:".encode() in eb.stdout):
            both_reject += 1
            err_ok += 1
        else:
            stage0_only += 1
            mismatches.append(
                f"error/{name}: stage0 rc={sa.returncode} "
                f"stderr={len(sa.stderr)}B emitter "
                f"rc={eb.returncode} "
                f"stdout={len(eb.stdout)}B")
    # missing file + no args vi ohi generic line
    for name, sargs, eargs in [
            ("missing-file",
             ["build", str(work / "err-nahi-hai.nirmal"),
              "--single-core", "-O2", "-o",
              str(work / "err-bin")],
             [str(work / "err-nahi-hai.nirmal")]),
            ("no-args", [], [])]:
        cases.append((f"error/{name}", work, True, None))
        sa = subprocess.run([str(stage0)] + sargs,
                            capture_output=True)
        eb = subprocess.run([str(emitter)] + eargs,
                            capture_output=True)
        if (sa.returncode == 1 and sa.stderr
                and eb.returncode == 1
                and "; ਗ਼ਲਤੀ:".encode() in eb.stdout):
            both_reject += 1
            err_ok += 1
        else:
            stage0_only += 1
            mismatches.append(
                f"error/{name}: stage0 rc={sa.returncode} "
                f"stderr={len(sa.stderr)}B emitter "
                f"rc={eb.returncode} "
                f"stdout={len(eb.stdout)}B")
    print(f"error_cases={err_ok} error_bad=0")

    # E173 CLI arg differential: stage0 emit-ir flag
    # surface vs emitter. Match/both-reject tally vich;
    # gap case (stage0 accept, emitter reject ja ulta
    # permissive) sirf cli_gap ginati vich, mismatch
    # nahi — -o/--single-core emitter flag surface vich
    # hai hi nahi, sach. E174: --fma-contract ate
    # --float-reassoc hun match ne.
    cli_dir = work / "cli"
    cli_dir.mkdir()
    (cli_dir / "a.nirmal").write_text(
        "ਕੰਮ ਹੋਰ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 7; }\n"
        "ਕੰਮ ਨਿਰਯਾਤ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + 1; }\n"
        "ਕੰਮ widefn(x: ਪੂਰਨ੬੪, y: ਕੁਦਰਤੀ੮) -> ਪੂਰਨ੬੪ { ਵਾਪਸ x; }\n"
        "ਕੰਮ scaledfn(x: ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ x; }\n"
        "ਕੰਮ unitfn(x: ਪੂਰਨ੩੨) {}\n"
        "ਕੰਮ boolfn(x: ਤਰਕ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n"
        "ਕੰਮ textfn(x: ਲਿਖਤ) -> ਲਿਖਤ { ਵਾਪਸ x; }\n"
        "ਸੀਬਣਤਰ pair { x: ਪੂਰਨ੩੨, y: ਦਸ਼ਮਲਵ੬੪ }\n"
        "ਕੰਮ pairfn(p: pair) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x; }\n"
        "ਬਣਤਰ plain { x: ਪੂਰਨ੬੪ }\n"
        "ਕੰਮ plainfn(p: plain) -> ਪੂਰਨ੬੪ { ਵਾਪਸ p.x; }\n"
        "ਕੰਮ pairmake(x: ਪੂਰਨ੩੨) -> pair "
        "{ ਵਾਪਸ pair { x: x, y: 2.5 }; }\n"
        "ਸੀਬਣਤਰ two { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n"
        "ਕੰਮ twofn(p: two, k: ਪੂਰਨ੩੨) -> two "
        "{ ਵਾਪਸ two { x: p.x + k, y: p.y }; }\n"
        "ਸੀਬਣਤਰ floats { x: ਦਸ਼ਮਲਵ੩੨, y: ਦਸ਼ਮਲਵ੩੨ }\n"
        "ਕੰਮ floatsfn(p: floats) -> floats { ਵਾਪਸ p; }\n"
        "ਸੀਬਣਤਰ mixed { x: ਦਸ਼ਮਲਵ੩੨, y: ਪੂਰਨ੩੨ }\n"
        "ਕੰਮ mixedfn(p: mixed) -> mixed { ਵਾਪਸ p; }\n"
        "ਸੀਬਣਤਰ triple { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨ }\n"
        "ਕੰਮ triplefn(p: triple) -> triple { ਵਾਪਸ p; }\n"
        "ਸੀਬਣਤਰ big { a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੬੪, c: ਪੂਰਨ੬੪ }\n"
        "ਕੰਮ bigfn(p: big, k: ਪੂਰਨ੬੪) -> big "
        "{ ਵਾਪਸ big { a: p.a + k, b: p.b, c: p.c }; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਨਿਰਯਾਤ(41); }\n",
        encoding="utf-8")
    (cli_dir / "--e1234").write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        encoding="utf-8")
    # (name, stage0 args, emitter args, kind)
    # kind: match | reject | gap
    cli_cases = [
        ("plain", ["emit-ir", "a.nirmal"], ["a.nirmal"],
         "match"),
        ("entry", ["emit-ir", "a.nirmal", "--entry", "ਹੋਰ"],
         ["a.nirmal", "--entry", "ਹੋਰ"], "match"),
        ("help", ["--help"], ["--help"], "match"),
        ("h", ["-h"], ["-h"], "match"),
        ("version", ["--version"], ["--version"], "match"),
        ("dash-first", ["emit-ir", "--e1234"], ["--e1234"],
         "match"),
        ("entry-dup",
         ["emit-ir", "a.nirmal", "--entry", "ਹੋਰ",
          "--entry", "ਮੁੱਖ"],
         ["a.nirmal", "--entry", "ਹੋਰ", "--entry", "ਮੁੱਖ"],
         "reject"),
        ("entry-missing-val",
         ["emit-ir", "a.nirmal", "--entry"],
         ["a.nirmal", "--entry"], "reject"),
        ("entry-eq", ["emit-ir", "a.nirmal", "--entry=ਹੋਰ"],
         ["a.nirmal", "--entry=ਹੋਰ"], "reject"),
        ("entry-unknown",
         ["emit-ir", "a.nirmal", "--entry", "ਨਹੀਂਹੈ"],
         ["a.nirmal", "--entry", "ਨਹੀਂਹੈ"], "reject"),
        ("unknown", ["emit-ir", "a.nirmal", "--bogus"],
         ["a.nirmal", "--bogus"], "reject"),
        ("dashdash", ["emit-ir", "a.nirmal", "--"],
         ["a.nirmal", "--"], "reject"),
        ("dup-file", ["emit-ir", "a.nirmal", "a.nirmal"],
         ["a.nirmal", "a.nirmal"], "reject"),
        ("missing", ["emit-ir", "nahi.nirmal"],
         ["nahi.nirmal"], "reject"),
        ("missing-2nd", ["emit-ir", "a.nirmal", "nahi.nirmal"],
         ["a.nirmal", "nahi.nirmal"], "reject"),
        ("help-after", ["emit-ir", "a.nirmal", "--help"],
         ["a.nirmal", "--help"], "reject"),
        ("O2-ir", ["emit-ir", "a.nirmal", "-O2"],
         ["a.nirmal", "-O2"], "reject"),
        ("o-file", ["emit-ir", "a.nirmal", "-o", "out.ll"],
         ["a.nirmal", "-o", "out.ll"], "gap"),
        ("export",
         ["emit-ir", "a.nirmal", "--export", "ਨਿਰਯਾਤ=other"],
         ["a.nirmal", "--export", "ਨਿਰਯਾਤ=other"], "match"),
        ("export-wide",
         ["emit-ir", "a.nirmal", "--export", "widefn=wide"],
         ["a.nirmal", "--export", "widefn=wide"], "match"),
        ("export-float",
         ["emit-ir", "a.nirmal", "--export", "scaledfn=scaled"],
         ["a.nirmal", "--export", "scaledfn=scaled"], "match"),
        ("export-unit",
         ["emit-ir", "a.nirmal", "--export", "unitfn=unitfn"],
         ["a.nirmal", "--export", "unitfn=unitfn"], "match"),
        ("export-zero-param",
         ["emit-ir", "a.nirmal", "--export", "ਹੋਰ=other"],
         ["a.nirmal", "--export", "ਹੋਰ=other"], "match"),
        ("export-bool",
         ["emit-ir", "a.nirmal", "--export", "boolfn=other"],
         ["a.nirmal", "--export", "boolfn=other"], "match"),
        ("export-text",
         ["emit-ir", "a.nirmal", "--export", "textfn=textfn"],
         ["a.nirmal", "--export", "textfn=textfn"], "match"),
        # v0.12-23: emitter C-layout aggregate export
        # stage0 barabar (pehlan gap si). C-caller value
        # saboot cabi-export section vich hai, ithe sirf
        # dono-accept.
        ("export-aggregate",
         ["emit-ir", "a.nirmal", "--export", "pairfn=pairfn"],
         ["a.nirmal", "--export", "pairfn=pairfn"], "match"),
        ("export-aggregate-result",
         ["emit-ir", "a.nirmal", "--export",
          "pairmake=pairmake"],
         ["a.nirmal", "--export", "pairmake=pairmake"],
         "match"),
        ("export-aggregate-packed",
         ["emit-ir", "a.nirmal", "--export", "twofn=twofn"],
         ["a.nirmal", "--export", "twofn=twofn"], "match"),
        ("export-aggregate-floats",
         ["emit-ir", "a.nirmal", "--export",
          "floatsfn=floatsfn"],
         ["a.nirmal", "--export", "floatsfn=floatsfn"],
         "match"),
        ("export-aggregate-mixed",
         ["emit-ir", "a.nirmal", "--export",
          "mixedfn=mixedfn"],
         ["a.nirmal", "--export", "mixedfn=mixedfn"],
         "match"),
        ("export-aggregate-triple",
         ["emit-ir", "a.nirmal", "--export",
          "triplefn=triplefn"],
         ["a.nirmal", "--export", "triplefn=triplefn"],
         "match"),
        ("export-aggregate-big",
         ["emit-ir", "a.nirmal", "--export", "bigfn=bigfn"],
         ["a.nirmal", "--export", "bigfn=bigfn"], "match"),
        ("export-invalid-signature",
         ["emit-ir", "a.nirmal", "--export", "plainfn=other"],
         ["a.nirmal", "--export", "plainfn=other"], "reject"),
        ("export-invalid-alias",
         ["emit-ir", "a.nirmal", "--export", "ਨਿਰਯਾਤ=1other"],
         ["a.nirmal", "--export", "ਨਿਰਯਾਤ=1other"], "reject"),
        ("export-duplicate-target",
         ["emit-ir", "a.nirmal", "--export", "ਨਿਰਯਾਤ=one", "--export", "ਨਿਰਯਾਤ=two"],
         ["a.nirmal", "--export", "ਨਿਰਯਾਤ=one", "--export", "ਨਿਰਯਾਤ=two"], "reject"),
        ("single-core", ["emit-ir", "a.nirmal", "--single-core"],
         ["a.nirmal", "--single-core"], "gap"),
        ("fma", ["emit-ir", "a.nirmal", "--fma-contract"],
         ["a.nirmal", "--fma-contract"], "match"),
        ("reassoc", ["emit-ir", "a.nirmal", "--float-reassoc"],
         ["a.nirmal", "--float-reassoc"], "match"),
        ("float-both",
         ["emit-ir", "a.nirmal", "--fma-contract",
          "--float-reassoc"],
         ["a.nirmal", "--fma-contract", "--float-reassoc"],
         "match"),
        ("fma-dup",
         ["emit-ir", "a.nirmal", "--fma-contract",
          "--fma-contract"],
         ["a.nirmal", "--fma-contract", "--fma-contract"],
         "reject"),
        ("reassoc-dup",
         ["emit-ir", "a.nirmal", "--float-reassoc",
          "--float-reassoc"],
         ["a.nirmal", "--float-reassoc", "--float-reassoc"],
         "reject"),
        ("fma-first",
         ["emit-ir", "--fma-contract", "a.nirmal"],
         ["--fma-contract", "a.nirmal"], "reject"),
        ("entry-first",
         ["emit-ir", "--entry", "ਹੋਰ", "a.nirmal"],
         ["--entry", "ਹੋਰ", "a.nirmal"], "gap"),
    ]
    cli_ok = cli_gap = 0
    for name, sargs, eargs, kind in cli_cases:
        sa = subprocess.run([str(stage0)] + sargs,
                            cwd=cli_dir, capture_output=True)
        eb = subprocess.run([str(emitter)] + eargs,
                            cwd=cli_dir, capture_output=True)
        s_ok = sa.returncode == 0
        e_ok = eb.returncode in (0, 42)
        good = ((kind == "match" and s_ok and e_ok
                 and sa.stdout and eb.stdout)
                or (kind == "reject" and not s_ok
                    and eb.returncode == 1)
                or (kind == "gap" and s_ok != e_ok))
        if not good:
            stage0_only += 1
            mismatches.append(
                f"cli/{name}: kind={kind} "
                f"stage0 rc={sa.returncode} "
                f"emitter rc={eb.returncode}")
            continue
        cli_ok += 1
        if kind == "gap":
            cli_gap += 1
        elif kind == "match":
            cases.append((f"cli/{name}", cli_dir, False, None))
            match += 1
        else:
            cases.append((f"cli/{name}", cli_dir, True, None))
            both_reject += 1
    print(f"cli_cases={cli_ok} cli_gap={cli_gap} cli_bad=0")

    # v0.12-23 emitter C-layout aggregate export parity:
    # ikko source stage0 emit-ir + emitter, dono IR C
    # caller naal clang -O0/-O2 link+run, exit 42. Shape:
    # {i32,double} do eightbyte, packed {i32,i32} ik
    # INTEGER, {float,float} ik SSE, {float,i32} INTEGER
    # jitda, 12B {i32,i32,i32} do INTEGER, >16B big
    # byval+sret, scalar aggregate ton pehlan/baad.
    # Emitter IR needle vi: coerced define line stage0
    # naam barabar, raw <=16B struct boundary te nahi.
    # Reject: plain/bool/text/raw/nested/empty/drop
    # aggregate + enum export dono raah band.
    cabi_dir = work / "cabi-export"
    cabi_dir.mkdir()
    cabi_src = cabi_dir / "agg.nirmal"
    cabi_src.write_text(
        "ਸੀਬਣਤਰ pair { x: ਪੂਰਨ੩੨, y: ਦਸ਼ਮਲਵ੬੪ }\n"
        "ਸੀਬਣਤਰ two { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n"
        "ਸੀਬਣਤਰ floats { x: ਦਸ਼ਮਲਵ੩੨, y: ਦਸ਼ਮਲਵ੩੨ }\n"
        "ਸੀਬਣਤਰ mixed { x: ਦਸ਼ਮਲਵ੩੨, y: ਪੂਰਨ੩੨ }\n"
        "ਸੀਬਣਤਰ triple { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨ }\n"
        "ਸੀਬਣਤਰ big { a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੬੪, c: ਪੂਰਨ੬੪ }\n"
        "ਕੰਮ pairsum(p: pair) -> ਪੂਰਨ੩੨ "
        "{ ਜੇ p.y > 2.0 { ਵਾਪਸ p.x + 2; } ਵਾਪਸ 0; }\n"
        "ਕੰਮ makepair(x: ਪੂਰਨ੩੨) -> pair "
        "{ ਵਾਪਸ pair { x: x, y: 2.5 }; }\n"
        "ਕੰਮ twofn(p: two, k: ਪੂਰਨ੩੨) -> two "
        "{ ਵਾਪਸ two { x: p.x + k, y: p.y }; }\n"
        "ਕੰਮ floatsfn(p: floats) -> floats { ਵਾਪਸ p; }\n"
        "ਕੰਮ mixedfn(p: mixed) -> mixed { ਵਾਪਸ p; }\n"
        "ਕੰਮ triplefn(p: triple) -> triple { ਵਾਪਸ p; }\n"
        "ਕੰਮ bigfn(p: big, k: ਪੂਰਨ੬੪) -> big "
        "{ ਵਾਪਸ big { a: p.a + k, b: p.b, c: p.c }; }\n"
        "ਕੰਮ afterfn(k: ਪੂਰਨ੩੨, p: two) -> ਪੂਰਨ੩੨ "
        "{ ਵਾਪਸ k + p.x + p.y; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        encoding="utf-8")
    cabi_c = cabi_dir / "caller.c"
    cabi_c.write_text(
        "#include <stdint.h>\n"
        "struct Pair { int32_t x; double y; };\n"
        "struct Two { int32_t x; int32_t y; };\n"
        "struct Floats { float x; float y; };\n"
        "struct Mixed { float x; int32_t y; };\n"
        "struct Triple { int32_t x; int32_t y; int32_t z; };\n"
        "struct Big { int64_t a; int64_t b; int64_t c; };\n"
        "int32_t nirmal_export_pairsum(struct Pair p);\n"
        "struct Pair nirmal_export_makepair(int32_t x);\n"
        "struct Two nirmal_export_twofn(struct Two p,"
        " int32_t k);\n"
        "struct Floats nirmal_export_floatsfn"
        "(struct Floats p);\n"
        "struct Mixed nirmal_export_mixedfn"
        "(struct Mixed p);\n"
        "struct Triple nirmal_export_triplefn"
        "(struct Triple p);\n"
        "struct Big nirmal_export_bigfn(struct Big p,"
        " int64_t k);\n"
        "int32_t nirmal_export_afterfn(int32_t k,"
        " struct Two p);\n"
        "int main(void) {\n"
        "  struct Pair p = {40, 2.5};\n"
        "  if (nirmal_export_pairsum(p) != 42) return 1;\n"
        "  struct Pair q = nirmal_export_makepair(40);\n"
        "  if (q.x != 40 || q.y != 2.5) return 2;\n"
        "  struct Two t = nirmal_export_twofn"
        "((struct Two){20, 21}, 1);\n"
        "  if (t.x + t.y != 42) return 3;\n"
        "  struct Floats f = nirmal_export_floatsfn"
        "((struct Floats){1.5f, 2.5f});\n"
        "  if (f.x + f.y != 4.0f) return 4;\n"
        "  struct Mixed m = nirmal_export_mixedfn"
        "((struct Mixed){2.5f, 40});\n"
        "  if (m.x != 2.5f || m.y != 40) return 5;\n"
        "  struct Triple tr = nirmal_export_triplefn"
        "((struct Triple){20, 21, 1});\n"
        "  if (tr.x + tr.y + tr.z != 42) return 6;\n"
        "  struct Big b = nirmal_export_bigfn"
        "((struct Big){20, 21, 0}, 1);\n"
        "  if (b.a + b.b + b.c != 42) return 7;\n"
        "  if (nirmal_export_afterfn(1,"
        " (struct Two){20, 21}) != 42) return 8;\n"
        "  return 42;\n"
        "}\n",
        encoding="utf-8")
    cabi_exports = ["pairsum", "makepair", "twofn",
                    "floatsfn", "mixedfn", "triplefn",
                    "bigfn", "afterfn"]
    cabi_args = []
    for cabi_name in cabi_exports:
        cabi_args += ["--export", f"{cabi_name}={cabi_name}"]
    cabi_needles = [
        b"define i32 @nirmal_export_pairsum"
        b"(i64 %arg0_0, double %arg0_1)",
        b"define { i64, double } @nirmal_export_makepair"
        b"(i32 %arg0)",
        b"define i64 @nirmal_export_twofn"
        b"(i64 %arg0_0, i32 %arg1)",
        b"define double @nirmal_export_floatsfn"
        b"(double %arg0_0)",
        b"define i64 @nirmal_export_mixedfn(i64 %arg0_0)",
        b"define { i64, i64 } @nirmal_export_triplefn"
        b"(i64 %arg0_0, i64 %arg0_1)",
        b"define void @nirmal_export_bigfn"
        b"(ptr sret({ i64,i64,i64 }) align 8 %sret, "
        b"ptr byval({ i64,i64,i64 }) align 8 %arg0, "
        b"i64 %arg1)",
        b"define i32 @nirmal_export_afterfn"
        b"(i32 %arg0, i64 %arg1_0)",
        b"store [16 x i8] zeroinitializer, ptr %pbuf0",
        b"store [16 x i8] zeroinitializer, ptr %rbuf",
    ]
    cabi_ok = cabi_bad = 0
    cabi_host = ([str(HOST_IO_O)] if HOST_IO_O else
                 [str(ROOT / "compiler/src/host_io.c"),
                  "-I", str(ROOT / "compiler/src")])
    for cabi_label, cabi_cmd, cabi_want_rc in [
            ("stage0",
             [str(stage0), "emit-ir", str(cabi_src)]
             + cabi_args, 0),
            ("emitter",
             [str(emitter), str(cabi_src)] + cabi_args, 42)]:
        cabi_rc, cabi_ir = run(cabi_cmd)
        cabi_ir_ok = bool(cabi_ir) and (
            cabi_label == "stage0" or all(
                needle in cabi_ir
                for needle in cabi_needles))
        for cabi_opt in ("-O0", "-O2"):
            cabi_ll = cabi_dir / f"{cabi_label}.ll"
            cabi_ll.write_bytes(cabi_ir)
            cabi_bin = cabi_dir / f"{cabi_label}-{cabi_opt}"
            cabi_clang_rc = "not-run"
            cabi_run_rc = "not-run"
            if cabi_rc == cabi_want_rc and cabi_ir_ok:
                cabi_clang_rc, _ = run(
                    [CLANG, cabi_opt, str(cabi_ll),
                     str(cabi_c)] + cabi_host
                    + ["-o", str(cabi_bin)])
                if cabi_clang_rc == 0:
                    cabi_run_rc, _ = run([str(cabi_bin)])
            if cabi_run_rc == 42:
                cabi_ok += 1
                cases.append(
                    (f"cabi-export/{cabi_label}{cabi_opt}",
                     cabi_dir, False, None))
                match += 1
            else:
                cabi_bad += 1
                stage0_only += 1
                mismatches.append(
                    f"cabi-export/{cabi_label}{cabi_opt}: "
                    f"emit={cabi_rc} ir_ok={cabi_ir_ok} "
                    f"clang={cabi_clang_rc} "
                    f"run={cabi_run_rc} want=42")
    cabi_rejects = [
        ("plain",
         "ਬਣਤਰ plain { x: ਪੂਰਨ੬੪ }\n"
         "ਕੰਮ f(p: plain) -> ਪੂਰਨ੬੪ { ਵਾਪਸ p.x; }\n"),
        ("bool-field",
         "ਸੀਬਣਤਰ b { x: ਤਰਕ }\n"
         "ਕੰਮ f(p: b) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"),
        ("text-field",
         "ਸੀਬਣਤਰ b { x: ਲਿਖਤ }\n"
         "ਕੰਮ f(p: b) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"),
        ("raw-field",
         "ਸੀਬਣਤਰ b { p: *ਬਦਲ ਕੁਦਰਤੀ੮, a: ਪੂਰਨ੬੪,"
         " c: ਪੂਰਨ੬੪ }\n"
         "ਕੰਮ f(p: b) -> ਪੂਰਨ੬੪ { ਵਾਪਸ p.a; }\n"),
        ("nested",
         "ਸੀਬਣਤਰ inner { x: ਪੂਰਨ੩੨ }\n"
         "ਸੀਬਣਤਰ outer { inner: inner }\n"
         "ਕੰਮ f(p: outer) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"),
        ("empty",
         "ਸੀਬਣਤਰ e {}\n"
         "ਕੰਮ f(p: e) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"),
        ("drop",
         "ਸੀਬਣਤਰ d { x: ਪੂਰਨ੬੪ }\n"
         "ਸਫਾਈ ਕੰਮ d(ਆਪ: d) {}\n"
         "ਕੰਮ f(p: d) -> ਪੂਰਨ੬੪ { ਵਾਪਸ p.x; }\n"),
        ("enum",
         "ਚੋਣ e { A(ਪੂਰਨ੩੨), B }\n"
         "ਕੰਮ f(p: e) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"),
    ]
    for cabi_name, cabi_body in cabi_rejects:
        cabi_reject_src = cabi_dir / f"reject-{cabi_name}.nirmal"
        cabi_reject_src.write_text(
            cabi_body
            + "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            encoding="utf-8")
        cabi_s_rc, _ = run(
            [str(stage0), "emit-ir", str(cabi_reject_src),
             "--export", "f=f"])
        cabi_e_rc, _ = run(
            [str(emitter), str(cabi_reject_src),
             "--export", "f=f"])
        if cabi_s_rc != 0 and cabi_e_rc == 1:
            cabi_ok += 1
            cases.append((f"cabi-export/reject-{cabi_name}",
                          cabi_dir, True, None))
            both_reject += 1
        else:
            cabi_bad += 1
            stage0_only += 1
            mismatches.append(
                f"cabi-export/reject-{cabi_name}: "
                f"stage0 rc={cabi_s_rc} "
                f"emitter rc={cabi_e_rc}")
    print(f"cabi_export_cases={cabi_ok} "
          f"cabi_export_bad={cabi_bad}")

    # v0.12-33 emitter reverse (Nirmal caller -> C
    # callee ਬਾਹਰੀ raahi) aggregate parity: ikko source
    # (native.rs cabi_reverse_c_differential fixture
    # shape + triple 12B, scalar aggregate ton pehlan,
    # unit-result aggregate param, nested aggregate
    # call arg, statement discard, result field chain)
    # stage0 emit-ir + emitter IR, dono ikko C callee
    # naal clang -O0/-O2 link+run, exit 42. Symbol naam
    # parity da daava nahi hai (v0.12-19): stage0
    # nirmal_x<hex> vartda hai, emitter --extern-symbol
    # naal plain C naam bandhda hai; C file ikko
    # implementation nu dono naama te alias kardi hai.
    # Emitter IR needle vi: coerced declare/call line,
    # raw <=16B struct boundary te nahi. Reject:
    # bool/text/raw/nested/empty/drop ਸੀਬਣਤਰ extern
    # dono raah band; plain ਬਣਤਰ + scalar ਤਰਕ/ਲਿਖਤ
    # extern internal ABI naal dono accept.
    crev_dir = work / "cabi-reverse"
    crev_dir.mkdir()
    crev_src = crev_dir / "rev.nirmal"
    crev_src.write_text(
        "ਸੀਬਣਤਰ pair { x: ਪੂਰਨ੩੨, y: ਦਸ਼ਮਲਵ੬੪ }\n"
        "ਸੀਬਣਤਰ two { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n"
        "ਸੀਬਣਤਰ floats { x: ਦਸ਼ਮਲਵ੩੨, y: ਦਸ਼ਮਲਵ੩੨ }\n"
        "ਸੀਬਣਤਰ mixed { x: ਦਸ਼ਮਲਵ੩੨, y: ਪੂਰਨ੩੨ }\n"
        "ਸੀਬਣਤਰ triple { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨ }\n"
        "ਸੀਬਣਤਰ big { a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੬੪, c: ਪੂਰਨ੬੪ }\n"
        "ਬਾਹਰੀ ਕੰਮ cpairsum(p: pair) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ cmakepair(x: ਪੂਰਨ੩੨) -> pair;\n"
        "ਬਾਹਰੀ ਕੰਮ cpairadd(p: pair, k: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ cafter(k: ਪੂਰਨ੩੨, p: two) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ ctwosum(p: two) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ cmaketwo(x: ਪੂਰਨ੩੨) -> two;\n"
        "ਬਾਹਰੀ ਕੰਮ cfloatsum(p: floats) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ cmakefloats(x: ਦਸ਼ਮਲਵ੩੨) -> floats;\n"
        "ਬਾਹਰੀ ਕੰਮ cmixedsum(p: mixed) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ cmakemixed(x: ਪੂਰਨ੩੨) -> mixed;\n"
        "ਬਾਹਰੀ ਕੰਮ ctriplesum(p: triple) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ cmaketriple(x: ਪੂਰਨ੩੨) -> triple;\n"
        "ਬਾਹਰੀ ਕੰਮ cbigsum(p: big) -> ਪੂਰਨ੬੪;\n"
        "ਬਾਹਰੀ ਕੰਮ cmakebig(x: ਪੂਰਨ੬੪) -> big;\n"
        "ਬਾਹਰੀ ਕੰਮ ctwotouch(p: two);\n"
        "ਬਾਹਰੀ ਕੰਮ ctwocheck() -> ਪੂਰਨ੩੨;\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਜੇ cpairsum(pair { x: 40, y: 2.5 }) != 42"
        " { ਵਾਪਸ 1; }\n"
        "    ਰੱਖ p = cmakepair(40);\n"
        "    ਜੇ p.x != 40 || p.y < 2.4 || p.y > 2.6"
        " { ਵਾਪਸ 2; }\n"
        "    ਜੇ cpairadd(pair { x: 39, y: 2.5 }, 1) != 42"
        " { ਵਾਪਸ 3; }\n"
        "    ਜੇ cafter(1, two { x: 20, y: 21 }) != 42"
        " { ਵਾਪਸ 4; }\n"
        "    ਜੇ ctwosum(two { x: 20, y: 22 }) != 42"
        " { ਵਾਪਸ 5; }\n"
        "    ਰੱਖ t = cmaketwo(20);\n"
        "    ਜੇ t.x != 20 || t.y != 22 { ਵਾਪਸ 6; }\n"
        "    ਜੇ ctwosum(cmaketwo(20)) != 42 { ਵਾਪਸ 7; }\n"
        "    ਜੇ cmaketwo(20).y != 22 { ਵਾਪਸ 8; }\n"
        "    cmaketwo(20);\n"
        "    ਰੱਖ fa: ਦਸ਼ਮਲਵ੩੨ = 20.5;\n"
        "    ਰੱਖ fb: ਦਸ਼ਮਲਵ੩੨ = 21.5;\n"
        "    ਜੇ cfloatsum(floats { x: fa, y: fb }) != 42"
        " { ਵਾਪਸ 9; }\n"
        "    ਰੱਖ fl = cmakefloats(fa);\n"
        "    ਜੇ cfloatsum(fl) != 42 { ਵਾਪਸ 10; }\n"
        "    ਰੱਖ fx: ਦਸ਼ਮਲਵ੩੨ = 2.5;\n"
        "    ਜੇ cmixedsum(mixed { x: fx, y: 40 }) != 42"
        " { ਵਾਪਸ 11; }\n"
        "    ਰੱਖ m = cmakemixed(40);\n"
        "    ਜੇ m.y != 40 || cmixedsum(m) != 42"
        " { ਵਾਪਸ 12; }\n"
        "    ਜੇ ctriplesum(triple { x: 20, y: 21, z: 1 })"
        " != 42 { ਵਾਪਸ 13; }\n"
        "    ਰੱਖ tr = cmaketriple(20);\n"
        "    ਜੇ tr.x + tr.y + tr.z != 42 { ਵਾਪਸ 14; }\n"
        "    ਜੇ cbigsum(big { a: 40, b: 1, c: 1 }) != 42"
        " { ਵਾਪਸ 15; }\n"
        "    ਰੱਖ bg = cmakebig(40);\n"
        "    ਜੇ bg.a != 40 || bg.b != 1 || bg.c != 1"
        " { ਵਾਪਸ 16; }\n"
        "    ਜੇ cbigsum(bg) != 42 { ਵਾਪਸ 17; }\n"
        "    ctwotouch(two { x: 20, y: 22 });\n"
        "    ਜੇ ctwocheck() != 42 { ਵਾਪਸ 18; }\n"
        "    ਵਾਪਸ 42;\n"
        "}\n",
        encoding="utf-8")
    crev_names = ["cpairsum", "cmakepair", "cpairadd",
                  "cafter", "ctwosum", "cmaketwo",
                  "cfloatsum", "cmakefloats", "cmixedsum",
                  "cmakemixed", "ctriplesum", "cmaketriple",
                  "cbigsum", "cmakebig", "ctwotouch",
                  "ctwocheck"]
    crev_c_lines = [
        "#include <stdint.h>",
        "struct Pair { int32_t x; double y; };",
        "struct Two { int32_t x; int32_t y; };",
        "struct Floats { float x; float y; };",
        "struct Mixed { float x; int32_t y; };",
        "struct Triple { int32_t x; int32_t y; int32_t z; };",
        "struct Big { int64_t a; int64_t b; int64_t c; };",
        "static int32_t touched;",
        "int32_t cpairsum(struct Pair p)"
        " { return p.x + (p.y > 1.5 ? 2 : 0); }",
        "struct Pair cmakepair(int32_t x)"
        " { struct Pair p = {x, 2.5}; return p; }",
        "int32_t cpairadd(struct Pair p, int32_t k)"
        " { return p.x + (p.y > 1.5 ? 2 : 0) + k; }",
        "int32_t cafter(int32_t k, struct Two p)"
        " { return k + p.x + p.y; }",
        "int32_t ctwosum(struct Two p) { return p.x + p.y; }",
        "struct Two cmaketwo(int32_t x)"
        " { struct Two p = {x, 22}; return p; }",
        "int32_t cfloatsum(struct Floats p)"
        " { return (int32_t)(p.x + p.y); }",
        "struct Floats cmakefloats(float x)"
        " { struct Floats p = {x, x + 1.0f}; return p; }",
        "int32_t cmixedsum(struct Mixed p)"
        " { return p.y + (p.x > 1.5f ? 2 : 0); }",
        "struct Mixed cmakemixed(int32_t x)"
        " { struct Mixed p = {2.5f, x}; return p; }",
        "int32_t ctriplesum(struct Triple p)"
        " { return p.x + p.y + p.z; }",
        "struct Triple cmaketriple(int32_t x)"
        " { struct Triple p = {x, 21, 1}; return p; }",
        "int64_t cbigsum(struct Big p)"
        " { return p.a + p.b + p.c; }",
        "struct Big cmakebig(int64_t x)"
        " { struct Big p = {x, 1, 1}; return p; }",
        "void ctwotouch(struct Two p) { touched = p.x + p.y; }",
        "int32_t ctwocheck(void) { return touched; }",
    ]
    # Stage0 symbol nirmal_x<hex-of-name> ikko C
    # implementation da alias hai; emitter plain naam
    # --extern-symbol naal bandhda hai.
    for crev_name in crev_names:
        crev_alias = "nirmal_x" + crev_name.encode(
            "utf-8").hex()
        crev_c_lines.append(
            f"extern __typeof__({crev_name}) {crev_alias}"
            f' __attribute__((alias("{crev_name}")));')
    crev_c = crev_dir / "callee.c"
    crev_c.write_text("\n".join(crev_c_lines) + "\n",
                      encoding="utf-8")
    # Emitter IR vich apna @main hai; stage0 IR layi
    # host main nirmal_entry nu sadd da hai.
    crev_host_c = crev_dir / "host.c"
    crev_host_c.write_text(
        "int nirmal_entry(void);\n"
        "int main(void) { return nirmal_entry(); }\n",
        encoding="utf-8")
    crev_bindings = []
    for crev_name in crev_names:
        crev_bindings += ["--extern-symbol",
                          f"{crev_name}={crev_name}"]
    crev_needles = [
        b"declare i32 @cpairsum(i64,double)",
        b"declare { i64, double } @cmakepair(i32)",
        b"declare i32 @ctwosum(i64)",
        b"declare double @cmakefloats(float)",
        b"declare i64 @cmakemixed(i32)",
        b"declare { i64, i64 } @cmaketriple(i32)",
        b"declare i64 @cbigsum"
        b"(ptr byval({ i64,i64,i64 }) align 8)",
        b"declare void @cmakebig"
        b"(ptr sret({ i64,i64,i64 }) align 8,i64)",
        b"declare i32 @cafter(i32,i64)",
        b"declare void @ctwotouch(i64)",
        b"call i32 @cpairsum(i64 %t",
        b"call i32 @cpairadd(i64 %t",
        b"=call { i64, double } @cmakepair(i32 ",
        b"call i64 @cbigsum"
        b"(ptr byval({ i64,i64,i64 }) align 8 %t",
        b"call void @cmakebig"
        b"(ptr sret({ i64,i64,i64 }) align 8 %t",
        b"store [16 x i8] zeroinitializer,ptr %t",
    ]
    crev_ok = crev_bad = 0
    for crev_label, crev_cmd, crev_want_rc, crev_extra in [
            ("stage0",
             [str(stage0), "emit-ir", str(crev_src),
              "--entry", "ਮੁੱਖ"], 0, [str(crev_host_c)]),
            ("emitter",
             [str(emitter), str(crev_src)] + crev_bindings,
             42, [])]:
        crev_rc, crev_ir = run(crev_cmd)
        crev_missing = [n for n in crev_needles
                        if n not in crev_ir]
        crev_ir_ok = bool(crev_ir) and (
            crev_label == "stage0" or not crev_missing)
        for crev_opt in ("-O0", "-O2"):
            crev_ll = crev_dir / f"{crev_label}.ll"
            crev_ll.write_bytes(crev_ir)
            crev_bin = crev_dir / f"{crev_label}-{crev_opt}"
            crev_clang_rc = "not-run"
            crev_run_rc = "not-run"
            if crev_rc == crev_want_rc and crev_ir_ok:
                crev_clang_rc, _ = run(
                    [CLANG, crev_opt, str(crev_ll),
                     str(crev_c)] + crev_extra + cabi_host
                    + ["-o", str(crev_bin)])
                if crev_clang_rc == 0:
                    crev_run_rc, _ = run([str(crev_bin)])
            if crev_run_rc == 42:
                crev_ok += 1
                cases.append(
                    (f"cabi-reverse/{crev_label}{crev_opt}",
                     crev_dir, False, None))
                match += 1
            else:
                crev_bad += 1
                stage0_only += 1
                mismatches.append(
                    f"cabi-reverse/{crev_label}{crev_opt}: "
                    f"emit={crev_rc} ir_ok={crev_ir_ok} "
                    f"clang={crev_clang_rc} "
                    f"run={crev_run_rc} want=42 "
                    f"missing={crev_missing!r}")
    crev_rejects = [
        ("bool-field",
         "ਸੀਬਣਤਰ b { x: ਤਰਕ }\n"
         "ਬਾਹਰੀ ਕੰਮ f(p: b) -> ਪੂਰਨ੩੨;\n"),
        ("text-result",
         "ਸੀਬਣਤਰ b { x: ਲਿਖਤ }\n"
         "ਬਾਹਰੀ ਕੰਮ f() -> b;\n"),
        ("raw-field",
         "ਸੀਬਣਤਰ b { p: *ਬਦਲ ਕੁਦਰਤੀ੮, a: ਪੂਰਨ੬੪,"
         " c: ਪੂਰਨ੬੪ }\n"
         "ਬਾਹਰੀ ਕੰਮ f(p: b) -> ਪੂਰਨ੬੪;\n"),
        ("nested",
         "ਸੀਬਣਤਰ inner { x: ਪੂਰਨ੩੨ }\n"
         "ਸੀਬਣਤਰ outer { inner: inner }\n"
         "ਬਾਹਰੀ ਕੰਮ f(p: outer) -> ਪੂਰਨ੩੨;\n"),
        ("empty",
         "ਸੀਬਣਤਰ e {}\n"
         "ਬਾਹਰੀ ਕੰਮ f(p: e) -> ਪੂਰਨ੩੨;\n"),
        ("drop",
         "ਸੀਬਣਤਰ d { x: ਪੂਰਨ੬੪ }\n"
         "ਸਫਾਈ ਕੰਮ d(ਆਪ: d) {}\n"
         "ਬਾਹਰੀ ਕੰਮ f(p: d) -> ਪੂਰਨ੬੪;\n"),
    ]
    for crev_name, crev_body in crev_rejects:
        crev_reject_src = crev_dir / f"reject-{crev_name}.nirmal"
        crev_reject_src.write_text(
            crev_body
            + "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
            encoding="utf-8")
        crev_s_rc, _ = run(
            [str(stage0), "emit-ir", str(crev_reject_src)])
        crev_e_rc, _ = run(
            [str(emitter), str(crev_reject_src)])
        if crev_s_rc != 0 and crev_e_rc == 1:
            crev_ok += 1
            cases.append((f"cabi-reverse/reject-{crev_name}",
                          crev_dir, True, None))
            both_reject += 1
        else:
            crev_bad += 1
            stage0_only += 1
            mismatches.append(
                f"cabi-reverse/reject-{crev_name}: "
                f"stage0 rc={crev_s_rc} "
                f"emitter rc={crev_e_rc}")
    # Plain ਬਣਤਰ extern separate-compilation ABI hai,
    # C boundary nahi; scalar ਤਰਕ/ਲਿਖਤ extern vi
    # internal ABI rakhda hai. Dono raah accept, koi
    # coercion/reject nahi (link nahi, symbol naam
    # farak hai).
    crev_plain_src = crev_dir / "plain-extern.nirmal"
    crev_plain_src.write_text(
        "ਬਣਤਰ plain { x: ਪੂਰਨ੬੪, y: ਪੂਰਨ੬੪ }\n"
        "ਬਾਹਰੀ ਕੰਮ f(p: plain) -> plain;\n"
        "ਬਾਹਰੀ ਕੰਮ g(x: ਤਰਕ) -> ਤਰਕ;\n"
        "ਬਾਹਰੀ ਕੰਮ h(x: ਲਿਖਤ) -> ਪੂਰਨ੩੨;\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਰੱਖ p = f(plain { x: 40, y: 2 });\n"
        "    ਜੇ g(ਸੱਚ) && p.x + p.y == 42 { ਵਾਪਸ 42; }\n"
        "    ਵਾਪਸ 0;\n"
        "}\n",
        encoding="utf-8")
    crev_s_rc, _ = run(
        [str(stage0), "emit-ir", str(crev_plain_src)])
    crev_e_rc, _ = run(
        [str(emitter), str(crev_plain_src)])
    if crev_s_rc == 0 and crev_e_rc == 42:
        crev_ok += 1
        cases.append(("cabi-reverse/plain-extern-accept",
                      crev_dir, False, None))
        match += 1
    else:
        crev_bad += 1
        stage0_only += 1
        mismatches.append(
            f"cabi-reverse/plain-extern-accept: "
            f"stage0 rc={crev_s_rc} "
            f"emitter rc={crev_e_rc}")
    print(f"cabi_reverse_cases={crev_ok} "
          f"cabi_reverse_bad={crev_bad}")

    # E174 float flag value/IR: plain mul+add exit 7,
    # --fma-contract ikko rounding exit 42 (1 ulp farak
    # wala case), --float-reassoc value ohi 7 par IR
    # vich fadd/fmul reassoc, dono flag 42. Stage0 ate
    # emitter dono raah build+run compare; IR needle
    # vi verify (fma f64+f32, reassoc, default saaf).
    float_dir = work / "floatflag"
    float_dir.mkdir()
    float_src = float_dir / "f.nirmal"
    float_src.write_text(
        "ਕੰਮ ਕੰਮ੧(x: ਦਸ਼ਮਲਵ੬੪, y: ਦਸ਼ਮਲਵ੬੪, z: ਦਸ਼ਮਲਵ੬੪)"
        " -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ x * y + z; }\n"
        "ਕੰਮ ਕੰਮ੩(x: ਦਸ਼ਮਲਵ੩੨, y: ਦਸ਼ਮਲਵ੩੨)"
        " -> ਦਸ਼ਮਲਵ੩੨ { ਵਾਪਸ x * y + x; }\n"
        "ਕੰਮ ਕੰਮ੫(x: ਦਸ਼ਮਲਵ੬੪, y: ਦਸ਼ਮਲਵ੬੪, z: ਦਸ਼ਮਲਵ੬੪)"
        " -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ (x * y) + z; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਰੱਖ r = ਕੰਮ੧(5.245601649158839,"
        " -9.957878932977787, -1.092256118903972);\n"
        "    ਰੱਖ p = ਕੰਮ੫(5.245601649158839,"
        " -9.957878932977787, -1.092256118903972);\n"
        "    ਰੱਖ u: ਦਸ਼ਮਲਵ੩੨ = 1.5;\n"
        "    ਰੱਖ v = ਕੰਮ੩(u, u);\n"
        "    ਜੇ v < 3.7 || v > 3.8 { ਵਾਪਸ 2; }\n"
        "    ਜੇ r == -53.32732227185631 && p == r"
        " { ਵਾਪਸ 42; }\n"
        "    ਜੇ r == -53.32732227185632 { ਵਾਪਸ 7; }\n"
        "    ਵਾਪਸ 3;\n}\n",
        encoding="utf-8")
    float_ok = 0
    float_bad = 0

    def float_command(cmd):
        # Keep compiler/linker failures distinct from program exits.
        try:
            p = subprocess.run(cmd, capture_output=True, timeout=30)
            return p.returncode, p.stdout, p.stderr
        except subprocess.TimeoutExpired:
            return "timeout", b"", b"command timed out"

    for name, flags, want_rc, needles, absent in [
            ("plain", [], 7, [], [b"llvm.fma", b"reassoc"]),
            ("fma", ["--fma-contract"], 42,
             [b"llvm.fma.f64", b"llvm.fma.f32"],
             [b"reassoc"]),
            ("reassoc", ["--float-reassoc"], 7,
             [b"fadd reassoc", b"fmul reassoc"],
             [b"llvm.fma"]),
            ("both", ["--fma-contract", "--float-reassoc"],
             42, [b"llvm.fma.f64"], [])]:
        s_bin = float_dir / f"s-{name}"
        src_rc, _, src_err = float_command(
            [str(stage0), "build", str(float_src),
             "--single-core", "-O2"] + flags + ["-o", str(s_bin)])
        e_rc, e_ir, e_err = float_command(
            [str(emitter), str(float_src)] + flags)
        ll = float_dir / f"e-{name}.ll"
        ll.write_bytes(e_ir)
        host = ([str(HOST_IO_O)] if HOST_IO_O else
                [str(ROOT / "compiler/src/host_io.c"),
                 "-I", str(ROOT / "compiler/src")])
        e_bin = float_dir / f"e-{name}"
        # Stage0 also links libm when LLVM FMA is present. The
        # backend may lower FMA to fma/fmaf on non-FMA hardware.
        math_lib = ["-lm"] if b"@llvm.fma" in e_ir else []
        clang_rc, _, clang_err = ("not-run", b"", b"emitter failed")
        if e_rc == 42 and e_ir:
            clang_rc, _, clang_err = float_command(
                [CLANG, "-O2", str(ll)] + host + math_lib +
                ["-o", str(e_bin)])
        s_run = run([str(s_bin)])[0] if src_rc == 0 else "not-run"
        e_run = run([str(e_bin)])[0] if clang_rc == 0 else "not-run"
        ir_ok = all(n in e_ir for n in needles) and \
            all(n not in e_ir for n in absent)
        if (src_rc == 0 and e_rc == 42 and clang_rc == 0
                and s_run == want_rc and e_run == want_rc
                and ir_ok):
            float_ok += 1
            cases.append((f"floatflag/{name}", float_dir,
                          False, None))
            match += 1
        else:
            float_bad += 1
            stage0_only += 1
            errors = b"\n".join((src_err, e_err, clang_err))
            mismatches.append(
                f"floatflag/{name}: stage0 build={src_rc} run={s_run} "
                f"emitter emit={e_rc} clang={clang_rc} run={e_run} "
                f"want={want_rc} ir_ok={ir_ok} "
                f"stderr={errors[:1200]!r}")
            # CI artifacts preserve exact failing source and emitted IR.
            diag = os.environ.get("NIRMAL_DIAGNOSTICS_DIR")
            if diag:
                dest = pathlib.Path(diag) / ("floatflag-" + name)
                dest.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(float_src, dest / "source.nirmal")
                (dest / "emitter.ll").write_bytes(e_ir)
                (dest / "stage0.stderr").write_bytes(src_err)
                (dest / "emitter.stderr").write_bytes(e_err)
                (dest / "clang.stderr").write_bytes(clang_err)
    print(f"floatflag_cases={float_ok} floatflag_bad={float_bad}")

    # E118 compile-time benchmark: representative 17
    # program + self-source, stage0 emit-ir vs emitter,
    # 30-run interleaved (ik stage0, ik emitter, vaari
    # vaari) taan machine load dono te barabar pave.
    # Serial hai, pool timing bigaad dinda hai. Speed te
    # assert nahi, sirf print; dono safal ate IR khaali
    # na hove taan match. Load note: os.getloadavg.
    def _stats(ts):
        s = sorted(ts)
        n = len(s)
        med = s[n // 2] if n % 2 else (s[n // 2 - 1]
                                        + s[n // 2]) / 2
        return med, s[n // 4], s[0]
    try:
        load = os.getloadavg()
        print(f"bench_loadavg={load[0]:.2f},"
              f"{load[1]:.2f},{load[2]:.2f}")
    except OSError:
        print("bench_loadavg=unknown")
    for name, src in verify_items:
        cases.append((f"bench/{name}", src, False, None))
        s_ts, e_ts = [], []
        s_size = e_size = 0
        ok = True
        for _ in range(30):
            t0 = time.perf_counter()
            s_rc, s_ir = run([str(stage0), "emit-ir",
                              str(src), "--single-core"])
            s_ts.append((time.perf_counter() - t0) * 1000)
            t0 = time.perf_counter()
            e_rc, e_ir = run([str(emitter), str(src)])
            e_ts.append((time.perf_counter() - t0) * 1000)
            s_size, e_size = len(s_ir), len(e_ir)
            if s_rc != 0 or e_rc != 42 or not s_ir \
                    or not e_ir:
                ok = False
        s_med, s_p25, s_min = _stats(s_ts)
        e_med, e_p25, e_min = _stats(e_ts)
        print(f"bench/{name} stage0_ms={s_med:.2f}/"
              f"{s_p25:.2f}/{s_min:.2f} emitter_ms="
              f"{e_med:.2f}/{e_p25:.2f}/{e_min:.2f} "
              f"stage0_ir={s_size} emitter_ir={e_size}")
        if ok:
            match += 1
        else:
            stage0_only += 1
            mismatches.append(
                f"bench/{name}: stage0/emitter fail "
                f"sizes={s_size}/{e_size}")

    # E119 generated-code runtime benchmark: compute
    # program stage0 IR vs emitter IR, dono clang -O2
    # (build_stage0/build_emitter -O2 hi vartde ne).
    # Exit/stdout barabar pehlan verify; phir 30-run
    # interleaved run time. Speed assert nahi, sirf
    # report; exit/stdout farq mismatch hai. Binary
    # bytes dono raah print.
    runtime_cases = []
    for bname in ("array", "branch", "call", "divmod",
                  "float", "workload"):
        runtime_cases.append(
            (bname, BENCH / f"{bname}.nirmal", None))
    runtime_cases.append(("string-compute", None, M % (
        "ਬਦਲ i=0; ਬਦਲ ਕੁੱਲ=0; ਜਦਤੱਕ i<200000 { "
        "ਕੁੱਲ=ਕੁੱਲ+ਲੱਭੋ(\"ਪੰਜਾਬੀabcਪੰਜਾਬੀ\", \"abc\")"
        "+ਅੱਖਰਗਿਣਤੀ(\"ਪੰਜਾਬੀ\"); "
        "ਜੇ ਕੁੱਲ>1000000000 { ਕੁੱਲ=ਕੁੱਲ%1000003; } "
        "i=i+1; } ਵਾਪਸ ਕੁੱਲ%251;")))
    runtime_cases.append(("struct-compute", None,
        "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n" + M % (
        "ਬਦਲ i=0; ਬਦਲ ਕੁੱਲ=0; ਜਦਤੱਕ i<5000000 { "
        "ਰੱਖ p=ਬਿੰਦੂ { x: i%97, y: i%89 }; "
        "ਕੁੱਲ=ਕੁੱਲ+p.x+p.y; "
        "ਜੇ ਕੁੱਲ>1000000000 { ਕੁੱਲ=ਕੁੱਲ%1000003; } "
        "i=i+1; } ਵਾਪਸ ਕੁੱਲ%251;")))
    for name, src_path, src_text in runtime_cases:
        rdir = work / f"runtime-{name}"
        rdir.mkdir()
        src = src_path
        if src is None:
            src = rdir / "src.nirmal"
            src.write_text(src_text, encoding="utf-8")
        cases.append((f"runtime/{name}", src, False, None))
        s_bin = rdir / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, rdir)
        e_bin = rdir / "emit-bin"
        if not (s_ok and e_ok):
            stage0_only += 1
            mismatches.append(
                f"runtime/{name}: build stage0={s_ok} "
                f"emitter={e_ok}")
            continue
        s_rc, s_out = run([str(s_bin)], timeout=60)
        e_rc, e_out = run([str(e_bin)], timeout=60)
        if s_rc != e_rc or s_out != e_out:
            stage0_only += 1
            mismatches.append(
                f"runtime/{name}: stage0 rc={s_rc} "
                f"out={s_out[:60]!r} emitter rc={e_rc} "
                f"out={e_out[:60]!r}")
            continue
        s_ts, e_ts = [], []
        for _ in range(30):
            t0 = time.perf_counter()
            run([str(s_bin)], timeout=60)
            s_ts.append((time.perf_counter() - t0) * 1000)
            t0 = time.perf_counter()
            run([str(e_bin)], timeout=60)
            e_ts.append((time.perf_counter() - t0) * 1000)
        s_med, s_p25, s_min = _stats(s_ts)
        e_med, e_p25, e_min = _stats(e_ts)
        print(f"runtime/{name} stage0_ms={s_med:.2f}/"
              f"{s_p25:.2f}/{s_min:.2f} emitter_ms="
              f"{e_med:.2f}/{e_p25:.2f}/{e_min:.2f} "
              f"stage0_bin={s_bin.stat().st_size} "
              f"emitter_bin={e_bin.stat().st_size} "
              f"exit={s_rc}")
        match += 1

    mismatches.sort()  # E112: pool order deterministic
    known = [m for m in mismatches
             if m.split("[")[0].split(":")[0].split("/")[-1]
             in KNOWN_GAPS]
    real = [m for m in mismatches if m not in known]
    print(f"cases={len(cases)} skipped_entry_rows=0 "
          f"elapsed_s={time.monotonic() - started:.1f} " f"clang={CLANG} jobs={JOBS}")
    print(f"match={match} both_reject={both_reject} "
          f"stage0_only={stage0_only} emitter_only={emitter_only} "
          f"known_gap={len(known)} mismatch={len(real)}")
    for m in known:
        print("KNOWN-GAP", m, "|",
              KNOWN_GAPS[m.split("[")[0].split(":")[0]
                         .split("/")[-1]])
    for m in real:
        print("MISMATCH", m)
        print("::error::differential mismatch " + m)
    # E111: work dir saaf karo (--keep naal rakho); pehlan
    # har run ~12 MB /tmp vich chhad janda si.
    if "--keep" not in sys.argv:
        shutil.rmtree(work, ignore_errors=True)
    return 1 if real else 0


if __name__ == "__main__":
    sys.exit(main())
