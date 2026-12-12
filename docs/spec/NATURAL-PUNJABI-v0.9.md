# Nirmal — Natural Punjabi interface (RFC v0.9)
Status: proposed design, not implemented. Apache-2.0. Owner direction: understand natural Punjabi, including short and long paraphrases, indirect references, humour and third-person self-reference. Preserve the existing formal native compiler and K5.1 behaviour.

## Owner requirement (2026-12-12) — har boli, har tareeka

Owner da hukam hai: **Nirmal duniya bhar di Punjabi de saare roop/boliyaan
samjhegi** — Punjab de har ilake di boli, Pakistan wali Punjabi, te diaspora
(Canada, UK, Australia, hor desh) vich boli jaan wali Punjabi, ohde navein
shabad, code-switching te accent samet. **Ikko gall jiven vi kahi jave** —
vakhre shabad, vakhra lehja, chhoti ya lambi gall, seedhi ya ghuma ke —
matlab ikko canonical intent vich badalna hai (Canonical Meaning Registry +
Dialect Alias Layer: har variant ik canonical ID naal judda hai, compiler
sirf canonical form samajhda hai).

**Sure na hove taan clarification puchegi, guess nahi karegi.** Do matlab
banan, confidence thalla hove, ya shabad anjaan hove taan system ruk ke
puchega: "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?" — options naal. Destructive/irreversible kam
te hamesha confirm, chahe confidence high hove.

**System logical te galti-mukt hovega:** same input + same context = same
result, hamesha. Execution sirf typed intent, capability check te validated
arguments to baad; natural text kade seedha shell/code nahi banda. Galti da
chance khatam karna hi design hai — ambiguity vich act karna banned hai.
Eh requirement hai, hale implemented nahi; saboot corpus + per-boli test
naal hi milega (thalle gates dekho), bina saboot de coverage da claim nahi.

## Architecture
1. Unicode-aware input (typed first; speech recognition is a separate optional adapter). Preserve source and original spelling. Normalize comparison keys without changing quoted data, filenames or identifiers. Support Majhi, Malwai, Doabi and other dialect variants through reviewed lexicons and tests.
2. Morphology and syntax: recognize inflection, agreement, pronouns, postpositions, flexible word order, omitted subjects/objects, particles, negation, questions, imperatives and reported speech.
3. Dialogue context: explicitly scoped speaker, addressee, recent referents, focused object, aliases, discourse history, time and provenance. Track candidate entities and confidence; invalidate stale references and never infer ownership or permissions from speech alone.
4. Semantic interpretation: produce typed candidate intents rather than arbitrary executable code. Distinguish assertion, question, request, quotation, joke, hypothetical and correction. Rank candidates using agreement, context, discourse salience and rules. A deterministic offline baseline is required; optional learned interpretation may supplement it but never bypass validation.
5. Resolution: if material ambiguity remains, ask a short Punjabi question. Never silently guess destructive actions, destinations, authorization or ambiguous referents.
6. Execution: a typed intent maps to an allowlisted OS service or checked formal Nirmal AST. Validate parameters, capabilities, file permissions and effects. Preview consequential operations and require appropriate confirmation. No natural text is passed to a shell as executable syntax. No privileged actions from assertions, quotations, humour or untrusted file contents.
7. Return structured results and explain errors in Punjabi.

## Example semantic representation
Ownership claim: {kind: "assertion", relation: "claimed_owner", entity: "cup_1", claimant: "speaker_1", provenance: "utterance"}.
This is a discourse claim, NOT proof of legal ownership or a change to filesystem permissions. Tea and cup are distinct entities; context may link them but does not make them identical.

## Acceptance fixtures (proposed, not executed)
| Input | Context | Expected |
| --- | --- | --- |
| ਇਹ ਚਾਹ ਦਾ ਕੱਪ ਮੇਰਾ ਹੈ | one identified cup | claim speaker owns cup |
| ਮੇਰਾ ਏ | cup is sole salient referent | same claim |
| ਮੇਰਾ ਏ | two equally salient objects | ask ਕਿਹੜਾ? |
| ਚਾਹ ਮੇਰੀ ਆ | tea and cup distinct | claim about tea; do not automatically infer cup ownership |
| ਇਹ ਆਪਣੀ ਆ | no established group | resolve speaker/group or ask |
| ਆਪਣਾ ਹੀ ਆ | shared group established | group ownership candidate |
| ਇਹ ਦਾਸ ਦਾ ਹੈ | speaker uses ਦਾਸ as self-reference | speaker claim |
| ਇਹ ਦਾਸ ਦਾ ਹੈ | third person named Das is salient | distinguish third person or ask |
| ਮਹਾਰਾਜ, ਇਹ ਸਾਡਾ ਹੈ | established honorific/plural context | speaker or group candidate, resolve using context |
| ਇਹ ਮੇਰਾ ਨਹੀਂ | cup salient | negative claim; not positive ownership |
| ਕੀ ਇਹ ਮੇਰਾ ਏ? | cup salient | question, not assertion |
| ਉਹ ਕਹਿੰਦਾ ਇਹ ਮੇਰਾ ਏ | quoted speech | attribute to reported speaker; no action |
| ਇਹ ਕੱਪ ਮੇਰੇ ਬਿਨਾਂ ਕਿਸੇ ਹੋਰ ਦਾ ਹੋ ਸਕਦਾ? | joking/rhetorical context | candidate rhetorical claim, not verified fact |
| ਉਹਨੂੰ ਖੋਲ੍ਹ ਦੇ | one salient permitted file | OPEN intent |
| ਉਹਨੂੰ ਖੋਲ੍ਹ ਦੇ | two files salient | ask which file |
| ਪਿਛਲੀ ਵਾਲੀ ਦੀ ਨਕਲ ਬਣਾ | unambiguous recent file, missing destination | ask destination |
| ਇਹ ਨਾ ਮਿਟਾਈਂ | file salient | prohibition; never delete |
| ਉਹ ਕਹਿੰਦਾ ਸੀ ਮਿਟਾ ਦੇ | reported speech | no execution |
| ਚੱਲ ਇਹਦਾ ਵੀ ਭੋਗ ਪਾ ਦੇ | ambiguous idiom/joke | clarify; never delete by inference |
| ਮਿਟਾ ਦੇ | ambiguous referent | clarify and require appropriate confirmation |

## Implementation gates
A: annotated Punjabi paraphrase corpus, dialect and ambiguity cases, speaker/referent state, explicit intent schema.
B: offline tokenizer, morphology and rule-based intent parser, scored candidate resolution, no execution.
C: integrate read-only commands, context reset and correction, exact regression tests.
D: introduce guarded mutations with permission checks, structured previews, explicit confirmation where needed, no side effects on rejected inputs.
E: optional local learned model for idiom and broader paraphrase coverage; evaluate separately against held-out human-reviewed Punjabi. No claim of complete natural-language understanding.
F: speech adapter and accessibility; measure recognition and interpretation independently.
Report exact-match intent, slot accuracy, ambiguity abstention, incorrect execution rate, dialect coverage, latency, memory, and failure examples. Hold-out paraphrases must not leak into rules/training. Require zero unauthorized side effects in the security suite. Existing compiler grammar and native execution remain deterministic and independent of the natural interface. 
