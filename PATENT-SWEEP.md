# Patent sweep: redactant 0.1.1 @ b502904

Date: 2026-11-09; Run by: redactant lane, Sonnet 5.5; Method: AI-assisted web search (US-only `WebSearch`, patents.google.com),
then the independent claims of the closest hits read with `tools/patent-claims.py` (Google Patents pages); NOT legal advice; NOT a
freedom-to-operate opinion. There is no attorney. Process: `C:\Projects\PATENT-SWEEP-PROCESS.md`.

**Status: first pass COMPLETE for the routes run; no `needs-review`. A second pass on the (unbuilt) detector family is appended at the end (2026-11-14): one decision on the entropy class, answered: not built.** Routes NOT run: USPTO full-text, Espacenet, WIPO, assignee
searches, non-US grants. The PM accepted this scope as enough for the first publish under the portfolio rule (PM message to the lane, 2026-11-09; a reading, not legal advice); the limits below stand.

Scope: everything in the crate at 0.1.1: `Secret<T>`, `Scrubber`, `Fingerprint`/`FingerprintKey`, the `serde` feature, and the
canary test method in `tests/`.

## Ideas swept
1. A wrapper type whose `Display` and `Debug` print a fixed placeholder, whose value is reachable only through one explicit
   accessor, and which has no `Clone`, `Deref`, `AsRef` or `Into` that would release it.
2. The wrapper overwrites (zeroizes) its contents when it is dropped.
3. A short tag of a secret, computed as the first 4 bytes of HMAC-SHA-256 under a caller-held key, printed as `fp:` plus hex, so
   log lines can be correlated without revealing the secret.
4. A scrubber holding a set of registered secret strings that replaces every occurrence in a text, longest secret first, with
   the placeholder; it also renders an error and its whole `source()` chain before cleaning; and it refuses to register an empty,
   under-4-byte or non-UTF-8 secret.
5. Serialization of the wrapper writes the placeholder, and deserialization refuses a value equal to the placeholder (so a
   write-then-read round trip cannot silently turn the placeholder into the secret).
6. A test method: push a canary value through every formatting path, assert on bytes, and prove each assertion can fail with a
   negative control (a deliberately leaking mutation).
7. A "whole-message drop": if any registered secret appears in a message, the entire message is replaced by a fixed notice.

Ideas 1, 2, 3 and 7 are old and heavily published in practice (secret types in many languages, `memset`/zeroize on free, HMAC
fingerprints, log redaction); they were searched to cite the nearest claims, not because novelty is claimed.

## Queries (source: WebSearch limited to patents.google.com, US-only; date 2026-11-09)
| # | Idea | Query |
|---|---|---|
| Q1 | 1 | `patent wrapper object sensitive value masks string representation prevents logging, value accessible only through explicit accessor method` |
| Q2 | 2 | `patent overwrite secret data in memory with zeros when object destroyed or released to prevent sensitive data remaining in memory` |
| Q3 | 3 | `patent keyed hash truncated fingerprint of password or secret written to log to correlate occurrences without revealing the secret` |
| Q4 | 4, 7 | `patent redact known secret values from log messages and error messages by searching text for registered secret strings and replacing with placeholder` |
| Q5 | 5 | `patent serialization of sensitive data field replaced with placeholder when serialized to JSON, prevent secret in configuration dump or log` |
| Q6 | 6 | `patent testing method inserting canary string into sensitive field and verifying canary absent from all log outputs, mutation to verify test detects leak` |
| Q7 | 5 | `patent reject configuration value equal to redaction placeholder when loading, redacted value read back as credential, error detecting masked value` |
| Q8 | 1 | `patent sensitive data type class overrides toString to return masked text, value retrievable only by explicit method, programming language secret string type` (domains: patents.google.com, patft.uspto.gov, ppubs.uspto.gov) |

Positive control: every query returned patent pages (Google Patents / USPTO print pages), and Q4 surfaced US11341270B2, a real
log-redaction patent, so the search reaches the field. A null for one idea means no hit surfaced, not that none exists: Q6
(canary plus mutation control) and Q7 (placeholder refusal on read-back) surfaced nothing close.

## Hits
Claims read: every independent claim, from Google Patents text (machine-converted; check the official record before quoting).
For the active patents the limitation relied on appears early in each independent claim; I read that part and did not need the
dependent claims. Status is Google Patents' field, not the official record; "est." is Google's expiry estimate.

| # | patent | title | assignee | status | claims read | overlap | our difference | verdict |
|---|---|---|---|---|---|---|---|---|
| 1 | US11341270B2 | Automatically redacting logs | IBM | Active; est. 2040-04-18 | 1, 9, 17 | a logging service searches log entries for registered secret-derived strings and redacts them | every independent claim needs registration of a secret **fingerprint** (claim 1: a first portion of a split secret, chosen when the second portion's entropy exceeds a threshold), a **protection time window** during which the logging service monitors, an optimized search list, and removal and re-optimisation of the list when a window expires. We have no split, no entropy test, no time window, no expiry, no logging service: the scrubber is a call on text the caller already has | clear (watch: do not add time-windowed protection with expiry-driven search-list regeneration, or entropy-split registration) |
| 2 | US10073980B1 | System for assuring security of sensitive data on a host | Amazon | Active; est. 2036-08-07 | 1, 6, 18 | values found in messages are searched for in log data and prevented from being included | every independent claim needs a **data classification tag** in a message and parsing the message to find the tagged value, adding it to watch data, then **searching log data** for it. We register secrets by hand from a `Secret`, read no messages, parse no tags and search no logs | clear (watch: do not add tag-driven discovery of secrets from messages plus a log-search monitor) |
| 3 | US9910994B1 | System for assuring security of sensitive data on a host (sibling) | Amazon | Active; est. 2036-08-07 | 1, 2, 5, 16 | same family | same: classification tag in an API message, watch data, counting occurrences in log data against a threshold (claim 1 also samples messages by a pseudorandom generator) | clear (same watch) |
| 4 | US9589146B2 | Hiding sensitive data in log files | IBM, now Airbnb | Expired (fee); est. 2034-06-02 | 1, 5, 9 | masks sensitive data before it reaches a log | needs an OS-embedded log interceptor daemon, an analytics engine with a confidence index, and a knowledge base of log-file names and customer data updated on masking. We intercept nothing and score nothing | clear |
| 5 | US9721094B2 | Determining privacy leaks | IBM | Expired (fee); est. 2035-07-16 | 1, 7, 13 | inserts a unique signature (canary) into private data and looks for it in outputs | claims are a mobile device application given private data, with the signature monitored in the public portions of the device file system. Ours is a unit test that formats a value in-process and checks the bytes; no device, no application sandbox, no file-system monitor, and no negative-control mutation step | clear (idea 6) |
| 6 | US8204929B2 | Hiding sensitive information | IBM, now Kyndryl | Active; est. 2029-04-06 | 1, 10, 19 | masks sensitive input | needs a masking factor combining a masking number generated at a second terminal, securely transmitted and then deleted. Nothing like it here | clear |
| 7 | US20170149793A1 | Anonymizing log entries | Symantec, now CA | Active (per Google; an application number, confirm the grant on the official record) | 1, 10, 19 | applies an anonymization policy to sensitive fields in logs | claims need detecting a data pattern across many log entries (message-template learning), finding variable fields and evaluating them as sensitive. We run no analysis of logs | clear |
| 8 | US11080164B2 | Time travel source code debugger incorporating redaction of sensitive information | Ozcode | Active; est. 2040-03-06 | 1, 14, 20 | replaces field values of sensitive variables | a production debugger simulating execution out of process with a memory delta buffer and checkpoints | clear |
| 9 | US8590034B2 | Stateful information redaction | individual | Expired (fee); est. 2026-08-10 | 1, 5 | substitutes sensitive information with fixed characters | a database-protocol redaction appliance intercepting requests and responses with per-session rules | clear |
| 10 | US20160379010A1 | Masking sensitive data in mobile applications | IBM | Active; est. 2035-07-19 | 1, 9, 15 | masks data by rule | masks at display time in a mobile app by instrumenting the application binary | clear |
| 11 | US20140164405A1 | Dynamic data masking | Institute for Information Industry | Abandoned | 1, 6 | marks sensitive keys and masks | a database writes sensitive keys and builds a filtering rule on write | clear (abandoned) |
| 12 | US20130167192A1 | Data pattern matching, masking and removal of sensitive data | Elevance Health | Abandoned | 1, 2, 3 | removes or masks sensitive data in a response | request-context policy enforcement over structured and unstructured repositories | clear (abandoned) |
| 13 | WO2015175649A1 | Handling value types | Oracle | Ceased | 1 | value types behind access methods | a VM storing value types in containers of different sizes via lower-level instructions; unrelated to secrecy | clear |
| 14 | US5249231A | Memory tagging for object reuse protection | Motorola, now General Dynamics | Expired (lifetime) | 1, 11, 16 | protects freed memory from reuse by another process | tag fields compared on read to deny a different subject; no zeroing on drop | clear (idea 2) |
| 15 | US10102383B2 | Permanently erasing mechanism for encryption information | QuintessenceLabs | Active | 1, 15 | zeroisation of key material | a hardware security device with a one-time-pad encryption subsystem and a bypass channel | clear (idea 2) |
| 16 | US8130554B1 | Securely erasing flash-based memory | EMC | Active; est. 2031-01-05 | 1, 15 | overwrites old data | flash logical-to-physical remapping and an "obscure operation" on the old physical location | clear (idea 2) |
| 17 | US10209907B2 | Secure removal of sensitive data | Microsoft | Active; est. 2036-07-23 | 1, 9, 17 | removal of spilled data | a cloud-storage workflow copying the data structure without remnants and redirecting connections | clear |

Idea 3 (a keyed truncated fingerprint for log correlation): the search surfaced only patents about fingerprinting biometrics,
DNS and generic keyed hashing (WO2020150880A1, EP3076584A1, US10903997B2, US20170272251A1) plus a non-patent paper (arXiv
2603.06540) that describes stable keyed hashes for device logs. I did not read those claims: their subject is unrelated, so they
are listed as **unread**, not `clear`. HMAC itself (RFC 2104, 1997) is not ours; we claim nothing in it.

Seen in results and NOT read (unread, no verdict): US10140296B2, US9892278B2, US8458487B1, US7778419B2, US8086615B2,
US8943332B2, US9338013B2, US20060085761A1, US20110113050A1, US20090048997A1, US20060074897A1, US20100205189A1, US12657337,
US12212578B2, US20240289490A1, US11042525B2, US4974167A, US9317218B1, US9983642B2, US6182223B1.

## Design constraints that come out of the sweep (so a later change does not walk into a claim)
- **Scrubber (hits 1, 2, 3):** keep registration manual and explicit (`register(&Secret)`). Do not add a protection time window
  with expiry, an entropy-split or prefix registration, a classification-tag parser that discovers secrets in messages, or a monitor
  that searches existing log data. Any of those needs a re-sweep first.
- **Canary tests (hit 5):** keep them in-process unit tests; no device file-system monitoring.

## Needs review (to the PM)
None.

## Limitations
- AI-assisted; eight general-web queries plus claim reads of 17 documents. A "clear" means no overlap on any independent claim
  that I read, with the reason given; it is not a clearance. Not legal advice.
- Routes NOT run: USPTO full-text and assignee searches, Espacenet, WIPO, non-US grants, and Google Patents' own query endpoint.
  The vendor angle (secret-management products, logging vendors: Splunk, Datadog, HashiCorp, 1Password, CyberArk) was not
  searched by assignee, so absence of their patents here proves nothing.
- Statuses and expiry dates are Google Patents' fields, not the official record; confirm anything that matters (US11341270B2,
  US10073980B1, US9910994B1 are Active and the closest).
- Software idioms (secret wrapper types, zeroize on drop, HMAC) are widely published as prior art in open-source libraries in many
  languages; that is not a patent search and is not relied on for any verdict.
- Re-sweep when a new family of capability is added (see the constraints above) and at least yearly after release.


---

# Re-sweep 2: the detector family (design only) @ 6f3a653

Date: 2026-11-14; Run by: redactant lane, Sonnet 5.5; scope of this pass: the **detector** described in `docs/DETECT.md` (PR #20),
which is **not built**. Same method and same limits as the first pass: AI-assisted search, independent claims read whole with the
shared claims tool (Google Patents text, machine-converted), **NOT legal advice, NOT a freedom-to-operate opinion, no attorney**.
Scope approved by the PM 2026-11-14 (wider routes). **Verdict wording (PM 2026-11-14): "outside as read", with the limitation
quoted; never "clear".** Gate: no detector code until the PM has read this.

## Ideas swept (detector family)
8. Screening text for secret-shaped strings by anchored patterns (PEM header, URL credentials, JWT structure, vendor token
   prefixes) and refusing the write on a match.
9. Classifying a candidate token as a credential by a **fixed** Shannon-entropy threshold (opt-in class `HighEntropy`).
10. Classifying by key name plus assignment plus value shape (`password=...`; opt-in class `KeyValueSecret`).
11. A result that carries only a class (and optionally a byte range), never the matched text, so it can be logged.

## Routes actually run, and not run
Run: Google Patents through the web-search tool, six queries (below); full independent claims of eleven documents read with the
claims tool. **Not run, and why:** USPTO full-text search and Espacenet are interactive applications my tools cannot query (the
search surfaced `image-ppubs.uspto.gov` PDF links only; those were not read); WIPO and non-US grants not searched; **assignee
searches** were attempted by name (GitGuardian, GitHub, Trufflesec) in one query and found no patent under those names in the
results, which proves nothing about their portfolios. So the PM's wider scope was tried, and the part my tools could not do is
stated, not skipped silently.

## Queries (source: WebSearch limited to patents.google.com unless stated; 2026-11-14)
| # | Idea | Query |
|---|---|---|
| Q9 | 8, 9 | `patent detecting secrets credentials in text using regular expression patterns and entropy of candidate string, source code repository secret scanning` |
| Q10 | 9 | `patent determine string is credential by Shannon entropy threshold and prefix pattern, API key token detection in documents` |
| Q11 | 8, 11 | `patent scanning data for private key PEM header, password assignment key-value, URL embedded credentials before storing, block storage of sensitive information, report category without revealing the value` |
| Q12 | 8 (vendors) | `GitGuardian OR GitHub OR Trufflesec patent secret detection credentials leakage method assignee` (domains: patents.google.com, patents.justia.com) |
| Q13 | 11 | `patent sensitive data detection result reports type of sensitive data found and location without including the sensitive value itself, data loss prevention match report masked` |
| Q14 | 10 | `patent identify password or API key in text by variable name keyword such as password secret token followed by assignment and value pattern, classify as secret` |

Positive control: Q9 and Q10 returned real secret-detection patents (US9619670B1 and others), so the search reaches the field. A
null for one idea means no hit surfaced: Q11 found nothing for **URL-embedded credentials** and nothing for a **class-only
result**; that is an absence of hits, not of patents.

## Hits (independent claims read whole; status and dates are Google Patents' fields, not the official record)
| # | patent | title | assignee | status | claims read | overlap | what the independent claim requires that we do not do | verdict |
|---|---|---|---|---|---|---|---|---|
| 18 | US9619670B1 | Detecting user credentials from inputted data | GitHub, now Microsoft | Active; est. 2035-02-25 | 1, 18, 19 | decides whether data is a credential by a run of ASCII bytes of at least a threshold length and a credential test (claims 2, 7-9 add entropy, pattern and prefix) | claim 1: "storing, in a data chunk storage, the data chunk"; "analyzing each byte from a last N data chunks"; "determining, from the last N data chunks, a credential address range corresponding to the continuous number of bytes". We scan one `&str` with no chunk storage, no last-N-chunk run tracking and no address range | **outside as read** (watch: a streaming scanner that carries a byte run across the last N chunks is this claim) |
| 19 | US9336381B1 | Entropy-based detection of sensitive information in code | Amazon | Active; est. 2034-03-23 | 1, 5, 13 | flags a part of a document whose entropy is at least a threshold as a security risk | claim 1: "analyzing an information entropy of a first document", "determining ... a baseline information entropy for the first document", "from the baseline ... determining a threshold information entropy", and "generating a second document ... disabled, removed, or replaced". Our entropy class would use a **fixed** threshold, with no document baseline and no second document | **outside as read for a fixed threshold**; **would read on a threshold derived from the input's own baseline entropy** (watch) |
| 20 | US20230063214A1 | Secret detection on computing platform | Google | Active per Google; **a published application, confirm the grant** | 1, 15, 20 | detects secrets in a data stream by comparing it with a repository of known secrets, which is what `Scrubber::appears_in` does (the v1 route, **already shipped**) | claim 1: each secret "is associated with one or more entities", and "in response to the detection, send an indication of the presence of the detected secrets to the one or more entities associated with the detected secrets". We keep no entity per secret and notify no one | **outside as read** (watch: do not add per-secret owners with notification on a hit; this touches SageAnt's put path too) |
| 21 | US11288376B2 | Identifying hard-coded secret vulnerability inside application source code | IBM | Active; est. 2040-04-23 | 1 | a rule set over a string's value and characteristics (length, name) to indicate a hard-coded secret | claim 1: "applying a lexical analysis to the source code", a first rule keyed on "a specified function with which it is associated" (an API call) **and** a second rule on value or characteristic, then "a likelihood and location in the source code" | **outside as read** (watch: no source-code lexing, no rule that treats a string passed to a named API as a secret) |
| 22 | US12299131B2 | Method, device, and computer readable medium for detecting vulnerability in source code | Samsung | Active; est. 2041-09-01 | 1 | keyword detection and credential patterns "requir[ing] an entropy verification" over value-assignment lines | claim 1: source code identified "based on a file extension or a file signature", "a different type of parser" per file type, "keywords ... obtained, by a keyword extractor based on a pre-configured formula", and a line-similarity condition "to reduce a false positivity" | **outside as read** (watch: no per-file-type parsing of assignments; no similarity-based false-positive filter) |
| 23 | US11550569B2 | Discovering and remediating hidden secrets in code files | CyberArk | Active | 1, 11 | detects hidden secrets in source files | claim 1: a control flow representation of the code, verification that the secret is "a live variable", a probability, ML-system feedback | outside as read |
| 24 | US11868768B2 | Detecting secrets in source code | JPMorgan Chase | Active; est. 2042-04-07 | 1, 10 | identifies secrets in source code | claim 1: trained ML model on labelled features, a GUI test file, and obsolete/usable/deprecated and production/development characteristics | outside as read (watch: no ML classifier) |
| 25 | US12500756B2 | Automated secret secure repositioning | DigiCert | Active; est. 2043-12-08 | 1, 13, 20 | scans for secrets by regex and file extension | claim 1: a policy engine mapping secret type to a FIPS PUB 140-2 level and automatically repositioning the secret and reconfiguring dependent services | outside as read |
| 26 | US12705381B2 | Smart result filtration for secret scanning | Microsoft | Active; est. 2044-05-20 | 1, 8, 15 | secret scanning results | claim 1: ML relevance scores from metadata features other than the text or patterns, removal below a threshold | outside as read |
| 27 | US8156159B2 | Data masking and unmasking of sensitive data | Verizon | Active; est. 2030-10-07 | 1 | records the type of sensitive elements | claim 1: a dynamic table per sensitive type loaded and masked in parallel into an output file or table. A search snippet (not read) says its sibling application US20100205189A1 records type with start and end positions, which is what our `Finding` would carry; claim 1 itself is about masking tables | outside as read |
| 28 | US10762192B2 | Cleartext password detection using machine learning | PayPal | Active; est. 2039-02-27 | 1 | flags textual data as a password anomaly | claim 1: a predictive text classifier predicting following characters from a corpus-trained model | outside as read (watch: no language-model classifier) |

Seen in results and **not read** (unread, no verdict): US10671750B2, US20170091680A1, US9268947B1, US11263335, US12073000B2, US12321496,
US20120272329A1, US9104878B1, US8799671B2, US20080184367A1, CN117708876B, US20170272251A1 (earlier), and the `image-ppubs.uspto.gov`
PDFs for 12705381, 12500756, 9619670, 9336381, 11868768, 11550569, 11288376 and 12299131 (read through Google Patents instead).
**Q11 specifically found nothing on URL-embedded credentials or a class-only result type**: treat idea 11 as unsearched to a
useful depth, not as free.

## Design constraints that come out of this pass (so a later change does not walk into a claim)
- **Entropy (hits 19, 18, 22; the IBM US11341270B2 watch item stands):** if `HighEntropy` is built, its threshold is a **fixed
  constant**, never derived from the scanned text's own entropy (hit 19), and the detector never writes a rewritten copy of the
  document (hit 19's "second document"). **Decided below: it is not built.**
- **Streaming (hit 18):** the detector scans one complete `&str` per call. No state is carried between calls, no "last N chunks",
  no byte-run bitmaps, no address ranges. A caller that chunks its input (SageAnt says its chunks are UTF-8 NFC) screens each
  chunk on its own; carrying a run across chunk boundaries inside redactant would be hit 18's claim.
- **Registered secrets (hit 20):** `Scrubber` keeps secrets without owners. Do not add an entity per secret or a notification to
  that entity on a match.
- **Key-name and source code (hits 21, 22):** no lexing or per-file-type parsing of source, no rule keyed on the API a string is
  passed to, no keyword-extraction formula, no similarity-based false-positive reduction.
- **No ML or language-model classifier (hits 24, 26, 28).**
- **Results (hit 27):** a `Finding` is a class and at most a range; it never holds the text.
- These add to the first pass's constraints (no time window, no entropy-split registration, no tag parser, no log monitor).

## Needs review (to the PM, then CireSnave): DECIDED 2026-11-14
**PM decision (patent-cautious, listed for CireSnave): `HighEntropy` is NOT built.** Nobody asked and four entropy-related patents are
Active (US9619670B1 to 2035, US9336381B1 to 2034, US12299131B2, US11341270B2). **Standing non-goal (PM): no owner notification in the
`Scrubber` or any put path (US20230063214A1).** The PM and CireSnave cannot run USPTO full text or Espacenet either, so the limit
stated under "Routes actually run, and not run" stands and the work moves on. The reasoning that led to the decision follows.

The **entropy** idea is the thin one. Two Active patents (hits 18 and 19,
Microsoft to 2035 and Amazon to 2034) claim entropy-based credential detection, a third (hit 22) requires "entropy verification",
and the first pass's IBM US11341270B2 claim turns on an entropy threshold. A fixed-threshold class sits outside each as read,
but the margin is the difference between a fixed and a derived threshold and between one `&str` and stored chunks, which a
reader with a lawyer's eye should see. **Decision asked: do not build `HighEntropy`, or build it only after CireSnave has read hits 18, 19 and 22. Answered: do not build it.** The default classes (PEM header, URL
credentials, JWT structure, provider prefixes) rest on anchored patterns and are outside every independent claim read here as I read them; that is a
reading of 11 documents, not a clearance.

## Limitations of this pass
- Six queries, eleven documents read; the routes in "Routes actually run, and not run" were not available to me. Absence of
  hits for URL credentials and for a class-only result is absence of hits.
- Statuses and expiry dates are Google Patents' fields; US20230063214A1 is an application and may not be granted.
- Software idioms (regex scanning, entropy as a heuristic) are widely published in open-source tools; that is not a patent search
  and is not relied on for any verdict.
- Re-sweep again before any detector code merges if the design changes, and at the latest by 2027-11-09 with the rest.

---

# Re-sweep 3: structured redaction / field-level derive (slice 1 built) @ f41322e

Date: 2026-11-19; Run by: redactant lane, Sonnet 5.5; scope: the capability family added by `docs/DERIVE.md` slice 1 (PM condition:
re-sweep at slice 1). Same method and limits as the earlier passes: AI-assisted search, **NOT legal advice, NOT a freedom-to-operate
opinion, no attorney**. **Verdict wording (PM 2026-11-14): "outside as read", never "clear".** ⚠️ **Claims below were read by a
fetch subagent that was barred from quoting more than 125 characters, so each independent claim is an element-by-element
paraphrase, not verbatim text; a reader who relies on a verdict should open the claims on the page.** PM read this section 2026-11-19 (the document, not the patents).

## Ideas swept (structured redaction)
12. A type declares, per field, whether its value is withheld, replaced by a keyed tag, or shown, and a writer receives each
    field's path with that disposition (hand-written now, derived later; no inference from the data).
13. A keyed-hash tag of a field value so equal values correlate without the value, withheld (not hashed bare) when no key is supplied.
14. Walking a nested record (struct, sequence, map) and reporting field paths to a log or audit writer.

## Routes actually run, and not run
Run: three Google Patents queries through the web-search tool (below) and the independent claims of six documents read by the fetch
agent. **Not run:** USPTO full text, Espacenet, WIPO, assignee searches. Absence of a hit is absence of a hit.

## Queries (WebSearch limited to patents.google.com; 2026-11-19)
| # | Idea | Query |
|---|---|---|
| Q15 | 12 | `patent per-field annotation of data structure fields as sensitive, redact or hash field when serializing log record, compile-time enforcement every field must declare disposition` |
| Q16 | 13 | `patent masking sensitive fields in audit log event replacing with keyed hash pseudonym so equal values can be correlated, withhold field when key unavailable` |
| Q17 | 14 | `patent traversing object fields by reflection or attributes to produce sanitized representation with sensitive attribute values removed before logging, field path reported to writer` |

Positive control: each query returned real log-redaction and field-masking patents, so the search reaches the field. **No hit
surfaced for a compile-time requirement that every field declare a disposition, nor for "withhold when no key".** That is absence of
hits, not of patents.

## Hits (independent claims paraphrased from the page; status and dates are Google Patents' fields)
| # | patent | title | assignee | status | overlap | what the independent claim requires that we do not do | verdict |
|---|---|---|---|---|---|---|---|
| 29 | US20170149793A1 (granted as US10326772B2) | Systems and methods for anonymizing log entries | Symantec, now CA Inc | Active; adj. expiry 2036-02-01 | applies an anonymization policy to a field of log entries, options include one-way hash | claims 1, 10, 19: **detect a data pattern across a plurality of log entries**, identify a field holding variable data, **evaluate that field to decide whether it contains sensitive data**, then apply the policy. We do not look at data or across entries: the author states each field's disposition | **outside as read** (watch: no runtime inference of which fields are sensitive from the data or from repeated entries) |
| 30 | US9552272B1 | Utility to instantly protect sensitive information for an application log at runtime | Symantec, now DigiCert | Active; anticipated expiry 2031-07-29 | recursive walk of a composite message, protects sensitive values before logging | claims 1, 8, 15: **intercept a log-method call of a second application at runtime**, decide simple vs composite, **identify sensitive information without tagging by format pattern, validate it to remove false positives and check exceptional-case patterns**, modify and log. We intercept nothing and identify nothing by pattern inside `describe` | **outside as read** (watch: no interception of other code's log calls; no pattern-based identification in the structured path) |
| 31 | US10747889B2 | Time window encryption tokenization of data | Salesforce | Active; expiry 2038-12-29 | per-field tokenization of log records | claims 1, 9, 17: a **symmetric-encryption token** under a key with a tokenizing window and a **detokenizing window**, a second key for a later window. Our fingerprint is a one-way 4-byte HMAC tag, not reversible, and RedactAnt holds no keys or windows | **outside as read** (watch: no time-windowed keys, no reversible tokens in RedactAnt; AuditAnt owns rotation and `key_id`) |
| 32 | EP2728508B1 | Dynamic data masking | Tata Consultancy Services | Active (EP); anticipated expiry 2033-10-29 | location paths identify sensitive nodes | claim 1: a response parsed to a **DOM tree**, a masking specification with a corruption flag and a fallback master specification, an intermediate tree with per-node rules | **outside as read** (watch: no DOM or document-tree masking, no masking-specification files with corruption fallback) |
| 33 | US8539597B2 | Securing sensitive data for cloud computing | IBM | **Expired** (fees), 2031-09-15 | per-field hashing directive marking fields sensitive or transactional | claims 1, 3, 4, 5: cloud round trip and **reconstituting** the record by reversing the obfuscation | expired; outside as read in any case |
| 34 | US9589146B2 | Hiding sensitive data in log files | IBM, now Airbnb | **Expired** (fees), 2034-06-02 | masks log content | claims 1, 5, 9: an **OS-level interceptor daemon** with a confidence-index analytics engine and a knowledge base updated on each masking | expired; outside as read in any case |

Seen in results and **not read** (no verdict): US9338013B2 / US20150188715A1 / EP2897051A2 (verifiable redactable audit log: hash
chain and commitments over redacted entries; relevant only to AuditAnt's chain, not to RedactAnt), US7770032B2 / EP1759258A1
(secure logging with decoy keys), US20090016534A1 (HMAC-chained audit records), US5978475A, US9672347B2, WO2013136324A1,
US20150302206A1 (sibling of hit 34), US11074366 (automatic masking), and the arXiv paper *Proteus* (not a patent; keyed
HMAC tokens for correlation in logs, prior art for idea 13).

## Design constraints that come out of this pass (so a later change does not walk into a claim)
- **No inference (hit 29):** which fields are sensitive is always stated by the author or the field's type. The derive and `redacted()`
  never examine a value or compare entries to decide; no "detect a pattern across log entries".
- **No interception (hits 30, 34):** nothing hooks another crate's log calls or writes; the structured path never scans a value for a
  sensitive format (that stays in `Scrubber`, whose own constraints are above).
- **No reversible tokens, windows or key custody (hit 31):** fingerprints stay one-way and keyless in RedactAnt; time-windowed keys
  or a detokenize path would be that claim's shape. Rotation lives in AuditAnt.
- **No document-tree masking (hit 32):** no DOM, JSON-tree or XML masking specification with path rules and a fallback; the serde
  adapter (slice 4) writes dispositions through a `Serializer`, it does not mask a parsed tree by rule.
- **No reconstitution (hit 33, expired):** nothing restores a redacted value.
- These add to the earlier passes' constraints.

## Needs review (to the PM)
No verdict needs a decision: all four Active hits are outside as read on a stated element. The thinnest margin is **hit 29**: one
claim element ("evaluate that field to decide whether it contains sensitive data") is the whole difference from a per-field
anonymization policy, so any future "auto-detect sensitive fields" feature in the derive is that claim's shape. I recommend the
standing non-goal: **no data-driven classification inside the structured path.**

## Limitations of this pass
- Three queries, six documents; claims paraphrased by a subagent under a quoting cap (stated at the top), not read verbatim by me.
- Statuses and expiries are Google Patents' fields (its status line is "an assumption, not a legal conclusion").
- Not searched: USPTO full text, Espacenet, WIPO, assignee searches. Absence of hits for a compile-time per-field requirement and for
  withhold-without-key is absence of hits.
- Re-sweep before slice 4 (serde adapter) if its design touches tree masking, and at the latest by 2027-11-09 with the rest.

---

# Re-sweep 4: serde sink adapter (slice 4 design only) @ cd87bb4

Date: 2026-11-21; Run by: redactant lane, Sonnet 5.5; scope: DERIVE.md section 8 slice 4, a `Sink` that writes each reported field (path + disposition) into a caller-supplied `serde::Serializer`. Same method and limits as the earlier passes: AI-assisted search, **NOT legal advice, NOT a freedom-to-operate opinion, no attorney**. Verdict wording: "outside as read", never "clear". **No claims were read in this pass**; the lines below are what the search tool's result summaries said, so no verdict is given.

## Idea swept
15. A writer that receives (field path, disposition) from a type's own `describe` and emits them through a streaming serializer, with no parsed document tree and no masking rule file.

## Queries (WebSearch limited to patents.google.com; 2026-11-21)
| # | Idea | Query |
|---|---|---|
| Q18 | 15 | `patent serializer adapter writes field path and disposition to JSON serializer, redacting sensitive fields during serialization of data structure, per-field masking in serializer output` |
| Q19 | 15 | `patent streaming serialization of object to JSON with sensitive field values replaced by placeholder or keyed hash, visitor callback receives field path, without parsing document tree` |

Positive control: both returned real masking patents (EP2728508B1, US8539597B2, already hits 32 and 33), so the search reaches the field. No result described a serializer-side writer fed by the type's own per-field dispositions; that is absence of hits, not of patents.

## Newly seen, NOT read (no verdict)
US12367314B1 (dynamic database redaction using an HMAC key-dependent hash), US20090164515A1 (serializing data with path information; DOM/SAX processing), US20200293685A1 (guided redaction, placeholders), GB2506489A, US20100205189A1 / US8156159B2 (column masking), US20110239113A1 (descriptor labels on export), WO2013101723A1 (pattern matching and masking).

## Design constraints for slice 4
- Unchanged from Re-sweep 3 and held by construction: the adapter writes dispositions as they are reported; it never parses or walks a document tree, applies no path-rule or masking-specification file (hit 32), infers nothing from values (hit 29), intercepts nothing (hits 30, 34), and has no reverse path (hits 31, 33).
- Add: the adapter is an output of `describe`, never a transform of an already-serialized JSON/XML tree.

## Needs review (to the PM)
US12367314B1 and US20090164515A1 should be read before slice 4 is built if the PM wants a verdict; the design above is shaped to avoid tree masking and key custody regardless.

## Limitations
Two queries, summaries only, no claims read; USPTO, Espacenet, WIPO and assignee searches not run.

## Reads of two of the unread documents (appended 2026-12-02)

The text quoted below is pasted whole from the reading lane's report. It supersedes "NOT read" and "Needs review" above for US12367314B1 and US20090164515A1 only. These are findings, not a clearance.

> # redactant PATENT-SWEEP Re-sweep 4: reads of the two documents flagged "needs review" (2026-12-02)
>
> By: unpopped-patents-1 lane (pm-kernels TASK). AI-assisted; not legal advice, not a freedom-to-operate opinion, no attorney.
> Findings, not advice; not a clearance. Source: claims sections of Google Patents pages fetched 2026-12-02; status/expiry fields are
> Google's, not checked at the USPTO. Compared with redactant origin/main d550f7c (0.1.17): src/serde_sink.rs, src/redact.rs.
>
> ## US12367314B1 (Amazon; issued 2025-07-22; Google: Active, expiry 2043-09-14): outside as read
> Independent claims 1, 4, 15. Each requires a database service executing a query on a column of a relation, modifying column values
> with a secret material obtained, by its identifier, from a separate system (claim 1 adds masking policy, leader/compute node copies
> and deletions; claim 15 a secrets manager service in a multi-tenant provider network).
> redactant has no database service, query or column, and fetches no secret: the FingerprintKey is passed in by the caller.
> Caveat: claim 4 is short. A DATABASE SERVICE built on redactant that fingerprints query columns with a key fetched by identifier
> from a separate secrets store would be a different subject and needs its own reading (HMAC is only dependent claim 3).
> Not read: any family member or continuation (none noticed on the page; not searched).
>
> ## US20090164515A1 (IBM; granted as US8301726B2, 2012-10-30; Google: Expired - Fee Related): outside as read
> Granted independent claims 1, 7, 13. Each requires transfer from a source Java Content Repository, serializing XML node files, and for
> a binary node an identifier of a streaming property plus a path to the binary data, with the data left in the source and not serialized.
> serde_sink has no repository, XML node files, streaming identifier or retrieval path: its "path" is a field name used as a map key, and
> no value is fetched later. The published application's claims (1-17, read) are also JCR-limited.
> Lapse not verified at the USPTO (reinstatement not checked); the verdict does not rest on it.
>
> Still unread from the same list: US20200293685A1, GB2506489A, US20100205189A1 / US8156159B2, US20110239113A1, WO2013101723A1.
> Slice 4 is already merged (#28), so "read before slice 4 is built" was not met in time.
>
> — lane: unpopped-patents-1

The "Still unread" line inside the quote above was true when it was written; the reads below supersede it.

## Reads of the remaining listed documents (appended 2026-12-02)

The text quoted below is pasted whole from the reading lane's second report. It supersedes "NOT read" above for the rest of the Re-sweep 4 list. These are findings, not a clearance.

> # redactant PATENT-SWEEP Re-sweep 4: reads of the remaining listed documents (2026-12-02)
>
> By: unpopped-patents-1 lane (pm-kernels TASK). AI-assisted; not legal advice, not a freedom-to-operate opinion, no attorney.
> Findings only, not a clearance. Claims text, family, status and expiry are Google Patents' fields (pages fetched 2026-12-02),
> not checked at the USPTO or any other office. Compared with redactant origin/main d550f7c (0.1.17): src/serde_sink.rs,
> src/redact.rs, src/scrubber.rs, src/lib.rs, and the head of redactant-derive/src/lib.rs. No detector source exists at that ref.
>
> **Count.** The six numbers are five applications: US20100205189A1 is the publication of the application granted as US8156159B2.
> Re-sweep 4 lists them all as newly seen and not read. US8156159B2 had one earlier read, of claim 1 only (Re-sweep 2, hit 27);
> the other five numbers had no claims read. With this file and the earlier two-document file, the Re-sweep 4 list is read.
>
> ## US20200293685A1 (guided redaction; Google: Abandoned; US only): outside as read
> Independent claim: 1. Requires a "redaction methodology selector" choosing from manual/search/image/pattern/document methods,
> a marker that marks information for redaction, an implementer, and a finalizer that saves a redacted version of a document.
> redactant has no selector, no marking step and saves no document.
> Watch: `Scrubber::clean` (caller supplies terms, all instances replaced by a placeholder) resembles the "search methodology" limb alone.
>
> ## GB2506489A (Vodafone; Google: Withdrawn): outside as read
> Independent method claim: 1. Requires "applying more than one transformation to a datafield according to a transformation
> configuration resource". redactant gives each field exactly one disposition, fixed in code; it reads no configuration resource.
>
> ## Same family, NOT on the list, Google: Active (anticipated expiry 2032-07-20): US9349026B2, EP2734953B1, AU2012288609B2: outside as read
> Independent method claim 1 of each (US claim 14-15 and the others' program claims depend on it): read parameters from a
> "configurable anonymisation procedure resource" that define a workflow and data source AND an allowable number of concurrent
> processing threads. redactant reads no such resource and has no thread setting (git grep at d550f7c for
> std::fs|File::|read_to_string|std::thread|spawn|rayon over src and redactant-derive/src: 0 hits; control `fn serialize` is found).
> Watch: a configuration-file-driven masking workflow with a thread limit.
> Not read: US20140351943A1 (Google: Abandoned), EP2734952A1 and GB2493610A/GB2493611A (Withdrawn), WO2013014430A1/31A1, ZA201401390B (status unknown).
>
> ## US8156159B2 = US20100205189A1 (Verizon; Google: Active, expiry 2030-10-07): outside as read
> Independent claims 1, 11, 19 (the A1 page shows the same claim text).
> - Claim 1: a separate dynamic table per sensitive type, loaded, masked simultaneously, output file or table.
> - **Claim 11 is broader than claim 1 and has no dynamic tables** (hit 27 read claim 1 only): servers receive an input file or table,
>   identify each type of sensitive element and the subset for each, "simultaneously perform" a separate masking operation on each
>   subset, and output the file or table with the elements replaced.
> - Claim 19: means-plus-function, staging table plus dynamic tables, masked in parallel.
> redactant takes an in-memory value or `&str`, not an input file or table, builds no per-type tables or subsets, and masks fields or
> matches one after another.
> Watch (applies to the detector design too): grouping findings by class and masking the classes of a file or table in parallel is claim 11.
> Family: US20100205475A1 (Google: Abandoned), claims not read.
>
> ## US20110239113A1 (descriptor labels; Google: Abandoned; EP withdrawn, AU and CA abandoned): outside as read
> Independent claims 1, 20, 21 (37 refers to claim 1). Claims 1 and 21 require a link between each sensitive entry and a descriptor
> label, "storing the link and the descriptor label in a repository", and replacement of the text by that label. Claim 20 requires
> export and replacement with "the associated descriptor label". redactant writes one constant PLACEHOLDER (or an fp: tag), and
> stores no link and no per-entry label.
> Watch: per-secret labels stored in `Scrubber` (e.g. replacing with "[db-password]") would approach claim 1.
>
> ## WO2013101723A1 (Wellpoint; Google: Ceased; US counterpart US20130167192A1 Abandoned, claims not read): outside as read
> Independent claims 1, 2, 3. Require an unstructured and a structured data repository, a request for information, analysis of its
> context, a policy enforcement action chosen from that context, and masking of the generated response. redactant has none of the
> repositories, request, context or policy steps.
>
> Limits: no continuation search beyond what each Google page lists; abandonment, withdrawal and expiry not verified at any office.
>
> — lane: unpopped-patents-1
