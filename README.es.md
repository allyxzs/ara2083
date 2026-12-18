# ARA 2083 — Laboratorio de Afirmaciones de Criónica y Extensión de la Vida

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Un termómetro de evidencias para afirmaciones de criónica y extensión de la vida: ¿qué tan caliente es la prueba, en realidad?

## Qué hace

Puntúa afirmaciones de criónica y extensión de la vida por diseño del estudio (ECA, cohorte, animal, in-vitro, anécdota, ninguno), revisión por pares, replicación, datos humanos, tamaño de muestra y conflictos de interés, con tope de 97, porque la prueba siempre es provisional. Las promesas de reanimación criónica sin evidencia humana tienen tope de 15 y se señalan: la reanimación nunca se ha demostrado. Cada afirmación recibe grado (fuerte / moderada / débil / especulativa), señales de alerta y próximos pasos (pide un ensayo humano, revisa el registro, consulta a un profesional de salud).

Panel oscuro premium en torno a un termómetro de evidencias gigante (neón fucsia): el nivel del mercurio es la evidencia media, y las tarjetas llevan barras de grado y chips de alerta.

## Demo (salida real, datos ficticios fijos, 2026-12-18)

```text
ARA 2083 — Cryonics and Life Extension Claims Lab (demo, 2026-12-18)
- Metformin-like longevity cohort       90.0 strong       therapy · design cohort · sample 4200 · claimed effect 12% -> check_registry, consult_clinician
- Exercise-mimetic pill RCT             87.0 strong       therapy · design rct · sample 640 · claimed effect 18% -> not_replicated, wait_replication, check_registry, consult_clinician
- Senolytic X mouse lifespan            41.0 weak         therapy · design animal · sample 120 · claimed effect 25% -> no_human_data, animal_only, not_replicated, ask_for_rct, wait_replication, check_registry, consult_clinician
- Partial reprogramming in cells        27.0 speculative  therapy · design in_vitro · sample 0 · claimed effect 60% -> no_human_data, not_replicated, small_sample, huge_claim_weak_proof, ask_for_rct, wait_replication, check_registry, consult_clinician
- NAD booster supplement                 5.0 speculative  supplement · design anecdote · sample 30 · claimed effect 40% -> not_peer_reviewed, not_replicated, small_sample, conflict_of_interest, wait_replication, check_registry, consult_clinician
- CryoPreserve Plus revival promise      0.0 speculative  cryonics · design none · sample 0 · claimed effect 100% -> no_human_data, not_peer_reviewed, not_replicated, small_sample, conflict_of_interest, huge_claim_weak_proof, revival_unproven, ask_for_rct, wait_replication, check_registry, consult_clinician
6 claims · mean evidence 41.7 · 3 speculative · strongest Metformin-like longevity cohort
```

![Captura](assets/print.png)

## Gráfico (generado por el propio código)

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

Cero dependencias, solo biblioteca estándar. El servidor escucha **solo en 127.0.0.1**: nada sale de tu máquina, sin CDN, sin telemetría. (Rust)

```sh
./bin/ara2083 demo
./bin/ara2083 check exemplo/claims.json
./bin/ara2083 grafico assets/grafico.svg
./bin/ara2083 serve        # http://127.0.0.1:20830
./bin/ara2083 --version
./bin/ara2083 demo --lang es
make check
```

The web UI is fully trilingual (EN default, PT, ES) with a visible selector and the preference saved in `localStorage`.

## API (solo local)

- `GET /api/health` → `{"ok":true,"agente":"ara2083","porta":20830}`
- `GET /api/demo` → demo summary JSON
- `POST /api/check` with `{"claims":[...]}` (see `exemplo/claims.json`) → summary JSON

## Pruebas

`make check` ejecuta la suite completa (incluidas comprobaciones trilingües de UI/READMEs), regenera el gráfico y verifica el diff byte a byte, y ejecuta la demo y el comando principal en el ejemplo.

## Privacidad

Local-first: tus entradas se procesan en esta máquina y nunca se envían a ninguna parte. Sin cuentas, sin rastreo.

## Límites honestos

Límites honestos: organizador educativo de evidencias a partir de datos de diseño de estudio que aportas. No juzga a ninguna empresa, no sustituye el consejo médico y ninguna nota significa que un tratamiento funcione para ti. La reanimación criónica nunca se ha demostrado en humanos. Habla con un profesional de salud cualificado antes de cualquier decisión de salud.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
