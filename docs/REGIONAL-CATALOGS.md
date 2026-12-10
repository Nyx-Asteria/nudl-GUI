# Regional catalogs — 1.1.0

The desktop selector exposes 62 options: 13 direct region selections, 36 European selections (including EU itself), and 13 Middle East/North Africa selections (including ME itself).

## Mapping

- EU: all 30 EU/EEA country codes already recognized by the NUDL engine, plus GB, CH, MK, BY and UA. Additional aliases are based on Kia's European update support coverage: https://update.kia.com/EU/EN/cs/qna
- ME: SA, AE, OM, QA, BH, KW, JO, LB, EG, MA, TN and DZ. These aliases follow documented regional service coverage; per-brand endpoint availability remains to be verified.
- Direct selections: AU, BR, CA, IN, ID, JP, MX, NZ, RU, SG, KR, TR, US. Australia and Mexico are new options; their actual NUDL API availability remains unverified. India remains independent of ME.

An alias selects a shared catalog, not a country-filtered result or a guarantee of firmware compatibility. Downloads use the resolved catalog region, not the display country. No speculative cross-region fallback is performed. Verify the vehicle's exact firmware/model identifier before preparing media.

## Deferred validation

During integrated testing, verify the live catalogs independently for Kia, Hyundai and Genesis, particularly AU and MX; verify shared aliases request the expected endpoint, queued packages retain the resolved region, and unavailable brands report their errors. Revisit aliases where evidence or live results contradict the intended mapping. No unsupported China mapping is provided. Other markets, including South Asian countries outside India, remain unassigned until reliable evidence is available.
