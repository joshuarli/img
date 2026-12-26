# Verified output selection

`optimizer::process` buffers one verified output and performs no filesystem I/O.
Requests select optimization or conversion, score/direct-quality/exact fidelity,
metadata policy, effort, and optional aspect-preserving resize. Lossless resize
is refused. Optimize requires strictly fewer bytes; conversion permits growth.

Fast, balanced and best allow 10, 24 and 64 encodes in total. Search tries exact
PNG and WebP first where eligible, then a fixed round-robin grid of 95, 50, 0, 100, 75,
and 25 across compatible formats. Every eligible format receives an attempt.
After the complete grid, deterministic midpoint refinement prioritizes gaps
near each format's smallest qualifying evaluated result. It never infers
fidelity from quality or assumes monotonic scores. Failed attempts count.
Equal sizes prefer higher measured score, then JPEG, PNG, WebP and AVIF; exact
ties preserve evaluation order. Original-byte identity is a separate option.

Each attempt records settings, size, actual decoded score, encode wall time,
and failure. Diagnostic encode times are not benchmark evidence. Only one
candidate is encoded per image at a time. Reference metric pyramids are reused.
Direct quality also decodes and validates the bytes but adds no score minimum.
Lossless compares expanded samples, depth, hidden RGB, alpha, ICC, orientation and required PNG color facts.
Strict lossless JPEG output is available only as a same-format byte copy.
AVIF encoding has no strict lossless mode.

Keep mode verifies ICC, EXIF, XMP and orientation after encoding. A JPEG's
other information, such as comments, IPTC captions and extended XMP, is not
carried along, and each kind lost is a warning. Cross-format
PNG ancillary losses are listed individually. Required PNG color signaling
that cannot be represented by the destination prevents cross-format conversion, including CICP overriding an otherwise preservable ICC. Unknown
unsafe-to-copy and layout-sensitive PNG metadata require explicit strip before
re-encoding. Keep can still choose compliant original bytes. Strip fallback
is allowed only after checking the source container has no private chunks;
JPEG and AVIF identity under strip are ineligible. JPEG headers alone cannot establish absence of private data after scan start, so strip requires verified re-encoding.

Source fallback is reported unchanged, never as an encoded candidate or an
unmeasured successful search. A source representation that cannot satisfy a
requested transformation cannot be selected. If no qualifying output exists,
processing fails before publication. The caller uses the shared atomic publisher.
An image that already fits `--max-dimension` remains eligible for source fallback.
