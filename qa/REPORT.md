# Release testing: pgchangeling-inflection 0.2.0

Port of inflection 0.5.1 to rust. Verdict: **pass**, 2026-12-04.

| Technique | Family | Result | Cases | Passed | Measure |
|---|---|---|---:|---:|---|
| ep | black | ok | 358 | 358 | cases matching the original: 358 of 358 |
| bva | black | ok | 125 | 125 | cases matching the original: 125 of 125 |
| decision | black | ok | 44 | 44 | cases matching the original: 44 of 44 |
| state | black | not applicable | 0 | 0 |  |
| usecase | black | ok | 25 | 25 | cases matching the original: 25 of 25 |
| errorguess | black | ok | 173 | 173 | cases matching the original: 173 of 173 |
| pairwise | black | ok | 141 | 141 | value pairs covered by the rows: 72 of 72 |
| fuzz | black | ok | 2400 | 2400 | cases matching the original: 2400 of 2400 |
| statement | white | ok | 17427 | 17427 | lines of the ported functions run on the original: 41 of 42 |
| branch | white | ok | 17427 | 17427 | branches of the ported functions taken on the original: 19 of 20 |
| path | white | ok | 17427 | 17427 | basis paths taken (V = cyclomatic complexity per function): 21 of 22 |
| condition | white | ok | 17427 | 17427 | condition outcomes seen (each atomic condition true and false): 16 of 16 |
| mcc | white | ok | 17427 | 17427 | condition combinations seen (short-circuit vectors, decisions with at most 4 conditions): 15 of 15 |
| mcdc | white | ok | 17427 | 17427 | conditions shown to independently affect their decision: 8 of 8 |
| loop | white | ok | 17427 | 17427 | loop iteration classes reached (0, 1, 2, many): 9 of 12 |
| dataflow | white | ok | 17427 | 17427 | def-use pairs exercised (all-uses: c-uses, and p-uses per branch): 59 of 60 |
| mutation | white | ok | 499 | 405 | mutants killed: 405 of 461 |
| static | white | ok | 1 | 1 | open findings (of all findings): 0 of 0 |
| matrix | gray | ok | 12 | 12 | functions at the depth their risk requires: 12 of 12 |
| regression | gray | ok | 17427 | 17427 | calls matching on every tape: 17427 of 17427 |
| pattern | gray | ok | 502 | 502 | cases matching the original: 502 of 502 |
| oat | gray | ok | 18 | 18 | cases matching the original: 18 of 18 |
| artifact | gray | ok | 17428 | 17428 | tape calls and examples passing on the installed artifact: 17428 of 17428 |
| security | gray | ok | 105 | 105 | security checks passed: 4 of 4 |

## Details

### ep

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/ep.jsonl`. Side: both.


### bva

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/bva.jsonl`. Side: both.


### decision

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/decision.jsonl`. Side: both.


### state

Not applicable: No ported function changes any state: each answer depends only on the arguments and on the module's rule lists and UNCOUNTABLES set, which no function of the package writes, and the port's API takes the set as an argument (pluralize_with, singularize_with, tableize_with) instead of keeping one. A caller who edits UNCOUNTABLES by hand is covered by the suite-state and edge tapes in shadow/, which carry the set with every call (the edge tape adds and removes 74 words, patterns among them); a machine here could only make such an edit through a helper outside the twelve functions, and the white-box replay on the original skips calls to anything but them, so the calls after the edit would not reproduce.

### usecase

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/usecase.jsonl`. Side: both.


### errorguess

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/errorguess.jsonl`. Side: both.

- 1 case(s) excluded because the original's arguments or result cannot be written to a JSON tape (inf, NaN, bytes, objects): inflection:ordinal guess: a float too large for JSON's double comes back as infinity

### pairwise

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/pairwise.jsonl`. Side: both.

- the rows cover 72 of 72 value pairs

### fuzz

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/fuzz.jsonl`. Side: both.

- seed 0, 200 case(s) per function

### statement

Bar: Every reachable line of each ported function runs on the original under the tapes, or is listed with a reason; the port's unreached lines are listed.
Tape: `shadow/qa/*.jsonl`. Side: both.

- 41 of 42 lines of the ported functions run on the original. Unreached, 0 without a reason: qa/work/orig/inflection/__init__.py:306. On the port (lcov): 949 of 978 lines, 279 of 296 branches
- 29 unreached block(s) listed in the detail. Detail: qa/white/statement.json.

### branch

Bar: Every branch of each ported function is taken on the original, or listed with a reason; the port's branch coverage is reported where its tool has it.
Tape: `shadow/qa/*.jsonl`. Side: both.

- 19 of 20 branches of the ported functions taken on the original. Unreached, 0 without a reason: qa/work/orig/inflection/__init__.py:303->306. On the port (lcov): 949 of 978 lines, 279 of 296 branches
- 29 unreached block(s) listed in the detail. Detail: qa/white/branch.json.

### path

Bar: Each ported function's basis set (V linearly independent paths, McCabe) is taken, or each path not taken is listed with a reason. Full path coverage is infinite once a loop can repeat, so the basis set is the measure.
Tape: `shadow/qa/*.jsonl`. Side: original.

- 21 of 22 basis paths taken (V = cyclomatic complexity per function). Unreached, 0 without a reason: inflection:pluralize#P4. 1371 call(s) left through an exception or a finally block and are not counted as paths. Detail: qa/white/path.json.

### condition

Bar: Every atomic condition in the ported functions is seen both true and false on the original, or listed with a reason.
Tape: `shadow/qa/*.jsonl`. Side: original.

- 16 of 16 condition outcomes seen (each atomic condition true and false). Detail: qa/white/condition.json.

### mcc

Bar: Every feasible combination of condition values (as Python's short-circuit evaluation can produce them) is seen for each decision with at most 4 conditions, or listed with a reason; larger decisions are reported.
Tape: `shadow/qa/*.jsonl`. Side: original.

- 15 of 15 condition combinations seen (short-circuit vectors, decisions with at most 4 conditions). A vector shows T, F or - (not evaluated) per condition. Detail: qa/white/mcc.json.

### mcdc

Bar: Each atomic condition has an independence pair on the original: unique-cause MC/DC (other conditions equal, short-circuited ones as don't-care), else masking MC/DC; or it is listed with a reason. Measured on the original only.
Tape: `shadow/qa/*.jsonl`. Side: original.

- 8 of 8 conditions shown to independently affect their decision. 8 unique-cause, 0 masking. Measured on the original only: no MC/DC tool for the port's language is wired in. Detail: qa/white/mcdc.json.

### loop

Bar: Each for and while loop in the ported functions runs 0, 1, 2 and many (3 or more) times on the original where feasible; an infeasible class is listed with a reason. Comprehensions are not counted as loops.
Tape: `shadow/qa/*.jsonl`. Side: original.

- 9 of 12 loop iteration classes reached (0, 1, 2, many). Unreached, 0 without a reason: inflection:pluralize@L303:0, inflection:singularize@L331:0, inflection:singularize@L327:0. Most iterations seen in one entry: 42. Detail: qa/white/loop.json.

### dataflow

Bar: All-uses: every def-use pair of a local variable in the ported functions is exercised on the original, or listed with a reason (all-defs follows).
Tape: `shadow/qa/*.jsonl`. Side: original.

- 59 of 60 def-use pairs exercised (all-uses: c-uses, and p-uses per branch). Unreached, 0 without a reason: inflection:pluralize:word@entry->L306. All-defs: 33 of 33 definitions reach a use. Detail: qa/white/dataflow.json.

### mutation

Bar: the mutation score is reported and every surviving mutant is classified as equivalent or unreachable with a reason.
Tape: `shadow/qa/*.jsonl`. Side: port.

- 499 mutant(s): 405 killed, 56 survived, 12 unviable, 26 timed out; score 87.8%
- classified survivor src/bin/pgchangeling-adapter.rs:57 '>' -> '>=': unreachable, Only an infinite float reaches it, and a JSON tape cannot carry one.
- classified survivor src/bin/pgchangeling-adapter.rs:82 '<' -> '<=': equivalent, The exponent form is used only for exponents below -4 or above 15, so the exponent is never 0 here.
- classified survivor src/bin/pgchangeling-adapter.rs:82 '0' -> '1': equivalent, The exponent form is used only for exponents below -4 or above 15, so the exponent is never 0 or 1 here.
- classified survivor src/bin/pgchangeling-adapter.rs:98 '<' -> '<=': equivalent, 9e18 is below 2**64, so the direct path and the bit-by-bit path give the same remainder for it.
- classified survivor src/bin/pgchangeling-adapter.rs:104 '1' -> '2': equivalent, The wider mask only keeps bit 52, which the following | (1 << 52) sets anyway.
- classified survivor src/bin/pgchangeling-adapter.rs:104 '52' -> '53': equivalent, The wider mask only keeps bit 52, which the following | (1 << 52) sets anyway.
- classified survivor src/bin/pgchangeling-adapter.rs:220 'true' -> 'false': unreachable, It answers a request that is not JSON; every recorded call is JSON.
- classified survivor src/bin/pgchangeling-adapter.rs:224 'true' -> 'false': unreachable, It answers a function name outside inflection:, which no recorded call has.
- classified survivor src/bin/pgchangeling-adapter.rs:239 'true' -> 'false': unreachable, It answers an unknown function of inflection:, which no recorded call names.
- classified survivor src/lib.rs:120 'true' -> 'false': equivalent, A ']' right after '[' then closes an empty class, and the ']' and the rest are copied as they are, so regex reads the same characters, and it too reads a ']' first in a class as a member.
- classified survivor src/lib.rs:132 'true' -> 'false': equivalent, Python's \w class already holds U+0130 and U+0131, so the flag changes nothing there.
- classified survivor src/lib.rs:255 '1' -> '2': equivalent, Only whether the count is 0 is read: the first '$' names its newline group, every later one does not.
- classified survivor src/lib.rs:305 '0' -> '1': equivalent, The buffer's starting bytes are written over by encode_utf8 before they are read.
- classified survivor src/lib.rs:305 '4' -> '5': equivalent, A larger buffer than the four bytes any character needs changes nothing.
- classified survivor src/lib.rs:321 '2' -> '1': equivalent, Starting one place earlier reads the '0' of the escape as the first octal digit: it adds nothing to the code, and the loop still stops at index k + 4, so code and end come out the same.
- classified survivor src/lib.rs:372 '3' -> '2': equivalent, chars[k + 2] is the '#', which is neither ')' nor '\', so starting the scan on it only steps over it.
- classified survivor src/lib.rs:381 '3' -> '4': equivalent, Every '(?<' group is refused either way: by this guard, or by regex, which has no lookbehind; a '=' or '!' after a one-letter name is no valid regex name either.
- classified survivor src/lib.rs:381 '3' -> '2': equivalent, chars[k + 2] is '<', so the guard refuses every '(?<' group, and the ones it let through before (lookbehinds) are refused by regex, which has none.
- classified survivor src/lib.rs:383 '2' -> '3': equivalent, chars[k + 2] is already known to be a flag letter or '-', so the loop would step over it anyway.
- classified survivor src/lib.rs:460 '8' -> '9': equivalent, Only the starting capacity of the output string changes.
- classified survivor src/lib.rs:460 '8' -> '7': equivalent, Only the starting capacity of the output string changes.
- classified survivor src/lib.rs:462 'false' -> 'true': equivalent, When the loop found no match, the search at the end of the string finds none either.
- classified survivor src/lib.rs:510 '0' -> '1': equivalent, encode_utf8 writes every byte it uses, so a pre-filled buffer changes nothing.
- classified survivor src/lib.rs:510 '4' -> '5': equivalent, encode_utf8 writes every byte it uses, so a larger buffer changes nothing.
- classified survivor src/lib.rs:532 '!=' -> '==': equivalent, titleize lowercases the text first, so the only character whose lowering depends on its context is the capital sigma, which never reaches this point.
- classified survivor src/lib.rs:698 '0' -> '1': equivalent, Inserting an irregular word's rule one place later puts it behind only the rule added just before it, and no word matches both.
- classified survivor src/lib.rs:699 '0' -> '1': equivalent, Inserting an irregular word's rule one place later puts it behind only the rule added just before it, and no word matches both.
- classified survivor src/lib.rs:700 '0' -> '1': equivalent, Inserting an irregular word's rule one place later puts it behind only the rule added just before it, and no word matches both.
- classified survivor src/lib.rs:702 '0' -> '1': equivalent, Inserting an irregular word's rule one place later puts it behind only the rule added just before it, and no word matches both.
- classified survivor src/lib.rs:704 '0' -> '1': equivalent, Inserting an irregular word's rule one place later puts it behind only the rule added just before it, and no word matches both.
- classified survivor src/lib.rs:706 '0' -> '1': equivalent, Inserting an irregular word's rule one place later puts it behind only the rule added just before it, and no word matches both.
- classified survivor src/lib.rs:708 '0' -> '1': equivalent, Inserting an irregular word's rule one place later puts it behind only the rule added just before it, and no word matches both.
- classified survivor src/lib.rs:710 '0' -> '1': equivalent, Inserting an irregular word's rule one place later puts it behind only the rule added just before it, and no word matches both.
- classified survivor src/lib.rs:712 '0' -> '1': equivalent, Inserting an irregular word's rule one place later puts it behind only the rule added just before it, and no word matches both.
- classified survivor src/lib.rs:841 '1' -> '0': equivalent, The pattern is one group around the whole match, so group 1 and group 0 are the same text.
- classified survivor src/lib.rs:848 '11' -> '10': equivalent, 10 ends in th through the general rule as well.
- classified survivor src/lib.rs:848 '13' -> '14': equivalent, 14 ends in th through the general rule as well.
- classified survivor src/lib.rs:875 '100' -> '101': unreachable, lib::ordinal takes an i64 and the adapter never calls it (it computes the remainder itself for Python ints of any size); cargo test checks ordinal directly.
- classified survivor src/lib.rs:875 '100' -> '99': unreachable, lib::ordinal takes an i64 and the adapter never calls it (it computes the remainder itself for Python ints of any size); cargo test checks ordinal directly.
- classified survivor src/lib.rs:940 '8' -> '9': equivalent, to_digit runs only on characters already checked to be 0 to 7.
- classified survivor src/lib.rs:952 '8' -> '9': equivalent, to_digit runs only on characters already checked to be 0 to 7.
- classified survivor src/lib.rs:953 '8' -> '9': equivalent, to_digit runs only on characters already checked to be 0 to 7.
- classified survivor src/lib.rs:954 '8' -> '9': equivalent, to_digit runs only on characters already checked to be 0 to 7.
- classified survivor src/lib.rs:1035 '1' -> '2': equivalent, The run table only gains a slot past the end that is never read.
- classified survivor src/lib.rs:1049 '2' -> '1': equivalent, A run of one means the match is the separator's own text, replaced by the separator's expansion, which equals that text unless the separator holds a backslash escape; the text being searched never holds such an escape's text. A search of 4,000 random strings and separators built from escapes, group references and non-ASCII letters, replayed on this mutant, found no answer that changes.
- classified survivor src/lib.rs:1050 '*' -> '/': equivalent, It differs only for a non-ASCII last character repeated two or more times after the separator's head, which never occurs: the searched text is ASCII outside the separator's expansions, which are never adjacent. The same 4,000 random cases found no answer that changes.
- classified survivor src/lib.rs:1116 '0' -> '1': equivalent, encode_utf8 writes every byte it uses, so a pre-filled buffer changes nothing.
- classified survivor src/lib.rs:1116 '4' -> '5': equivalent, encode_utf8 writes every byte it uses, so a larger buffer changes nothing.
- classified survivor src/lib.rs:1122 '0' -> '1': equivalent, encode_utf8 writes every byte it uses, so a pre-filled buffer changes nothing.
- classified survivor src/lib.rs:1122 '4' -> '5': equivalent, encode_utf8 writes every byte it uses, so a larger buffer changes nothing.
- classified survivor src/lib.rs:1122 '4' -> '3': unreachable, Only a character four bytes long overflows a three-byte buffer, and the characters compared here that differ from the separator's come from the ASCII transliterated text or from the separator's expansion, whose four-byte characters are the separator's own and so never differ.
- classified survivor src/lib.rs:1135 '0' -> '1': unreachable, Both end positions match only when the text ends in one more newline than the separator holds, and parameterize never makes that: a newline in the input is replaced first, so every newline comes from one expansion of the separator.
- classified survivor src/lib.rs:1135 '1' -> '0': unreachable, The place just before a final newline never matches in parameterize: a newline in the input is replaced first, so a final newline is the separator's own last character, and the separator can end one character earlier as well only if it is all newlines, which its expansion never supplies one more of.
- classified survivor src/lib.rs:1138 '0' -> '1': equivalent, With no cut yet every candidate is above 0 anyway (p > 0 is checked), so starting from 1 changes nothing.
- classified survivor src/lib.rs:1139 '>' -> '>=': equivalent, p is 0 only when the text is exactly as long as the separator, and then the start check has already compared the same characters: if they matched, p is below the free point; if not, they fail again.
- classified survivor src/lib.rs:1221 '>' -> '>=': equivalent, In the release build p - 1 wraps for p = 0, and word_at of that index is false, as p > 0 && ... was.
- timed-out mutants count as neither killed nor survived

### static

Bar: Zero findings at the strict setting on the port, or each one suppressed with a reason; every tool ran.

- 0 open finding(s) of 0. Tools: clippy clippy 0.1.99. Detail: qa/white/static.json.

### matrix

Bar: each function has at least the cases its risk level requires (low 5, medium 20, high 50), and every one of them matches.

- inflection:camelize risk 2x3=6 high: needs 50, has 778, 778 match
- inflection:dasherize risk 1x2=2 low: needs 5, has 674, 674 match
- inflection:humanize risk 2x2=4 medium: needs 20, has 663, 663 match
- inflection:ordinal risk 3x2=6 high: needs 50, has 1653, 1653 match
- inflection:ordinalize risk 3x2=6 high: needs 50, has 1602, 1602 match
- inflection:parameterize risk 3x3=9 high: needs 50, has 1756, 1756 match
- inflection:pluralize risk 3x3=9 high: needs 50, has 3078, 3078 match
- inflection:singularize risk 3x3=9 high: needs 50, has 3391, 3391 match
- inflection:tableize risk 2x2=4 medium: needs 20, has 1760, 1760 match
- inflection:titleize risk 3x2=6 high: needs 50, has 684, 684 match
- inflection:transliterate risk 2x2=4 medium: needs 20, has 654, 654 match
- inflection:underscore risk 2x3=6 high: needs 50, has 734, 734 match

### regression

Bar: the impacted functions' calls replay first, then every tape replays, and every call matches.
Tape: `shadow/qa/*.jsonl`. Side: both.

- since v0.1.0: 54 file(s) changed
- impacted: inflection:camelize, inflection:dasherize, inflection:humanize, inflection:ordinal, inflection:ordinalize, inflection:parameterize, inflection:pluralize, inflection:singularize, inflection:tableize, inflection:titleize, inflection:transliterate, inflection:underscore
- impacted first: 17427 of 17427 call(s) match
- then everything: 17427 of 17427 call(s) on 13 tape(s) match

### pattern

Bar: every generated case runs on the original and the port gives the same answer.
Tape: `shadow/qa/pattern.jsonl`. Side: both.

- regex from README.md: 'a final newline, `(?i)` treats U+0130 and U+0131 as forms of `i`, `\\w` and `\\b` use'
- unicode from README.md: '`src/tables.rs`, generated from Python 3.14, Unicode 16.0), and a `\\g<name>` in a'
- float from README.md: '- `ordinal` and `ordinalize` of a string of non-ASCII decimal digits'
- locale from README.md: 'the edge tape: the truthiness of `uppercase_first_letter` and of falsy non-strings in'
- bigint from README.md: 'which JSON cannot carry, and 2 are in `ordinal(i64)`, which the adapter does not call (it'

### oat

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/oat.jsonl`. Side: both.

- inflection:camelize: L9, 9 runs for levels [3, 3]
- inflection:dasherize: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- inflection:humanize: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- inflection:ordinal: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- inflection:ordinalize: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- inflection:parameterize: L9, 9 runs for levels [3, 3]
- inflection:pluralize: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- inflection:singularize: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- inflection:tableize: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- inflection:titleize: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- inflection:transliterate: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- inflection:underscore: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)

### artifact

Bar: the release artifact builds, installs in a fresh environment, and the installed copy passes every tape and README example.
Tape: `shadow/qa/*.jsonl`. Side: artifact.

- build: cargo package --quiet --allow-dirty --no-verify --target-dir "{work}/target" -> exit 0
- prepare: cargo build --release --quiet --features adapter --bin pgchangeling-adapter -> exit 0
- tapes on the installed copy: 17427 of 17427 call(s) match
- cargo test --doc in the packaged crate -> exit 0
- README examples: 1 of 1 pass

### security

Bar: no known vulnerable dependency, no input taking over 1 s on a 100 KB adversarial string, no crash or hang on a 10 MB input within the time and memory limits, no secret or stray file in the package.

- cargo audit -> exit 0
- original also slow: inflection:parameterize separator=a then !: ok in 3.82s (reported, not a port failure)
- original also slow: inflection:parameterize separator=spaces then x: ok in 3.71s (reported, not a port failure)
- original also slow: inflection:parameterize separator=a-space pairs: ok in 1.95s (reported, not a port failure)
- original also slow: inflection:parameterize separator=tabs and newlines: ok in 1.93s (reported, not a port failure)
- original also slow: inflection:parameterize separator=dashes: ok in 3.76s (reported, not a port failure)
- original also slow: inflection:parameterize separator=digits then x: ok in 3.70s (reported, not a port failure)
- original also slow: inflection:parameterize separator=dots: ok in 3.74s (reported, not a port failure)
- original also slow: inflection:parameterize separator=nested words: ok in 2.04s (reported, not a port failure)
- inflection:camelize string at about 10 MB: answered in 0.0s, peak 46 MiB
- inflection:dasherize word at about 10 MB: answered in 0.0s, peak 46 MiB
- inflection:humanize word at about 10 MB: answered in 0.2s, peak 75 MiB
- inflection:ordinal number at about 10 MB: answered in 0.0s, peak 6 MiB
- inflection:ordinalize number at about 10 MB: answered in 0.0s, peak 6 MiB
- inflection:parameterize string at about 10 MB: answered in 0.2s, peak 294 MiB
- inflection:parameterize separator at about 10 MB: answered in 0.1s, peak 571 MiB
- inflection:pluralize word at about 10 MB: answered in 0.0s, peak 46 MiB
- inflection:singularize word at about 10 MB: answered in 0.0s, peak 46 MiB
- inflection:tableize word at about 10 MB: answered in 0.0s, peak 75 MiB
- inflection:titleize word at about 10 MB: answered in 0.4s, peak 161 MiB
- inflection:transliterate string at about 10 MB: answered in 0.1s, peak 46 MiB
- inflection:underscore word at about 10 MB: answered in 0.0s, peak 75 MiB
- backtracking probe: 88 of 88 adversarial 100 KB input(s) answered within 1s
- scanned pgchangeling-inflection-0.2.0.crate: no secrets or stray files

## Tools

- cargo: cargo 1.99.0 (5f94df478 2026-08-27) (Homebrew)
- cargo-audit: 0.23.0
- clippy: clippy 0.1.99
- coverage: 7.18.0
- coverage.py: 7.18.0
- git: git version 2.50.1 (Apple Git-155)
- lcov: lcov
- pgchangeling: 0.3.0
- pydantic: 2.14.4
- python: 3.14.7
- uv: uv 0.13.6 (329bf9448 2026-10-26 aarch64-apple-darwin)
