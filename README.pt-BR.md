# ARA 2083 — Laboratório de Alegações de Criônica e Extensão da Vida

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Um termômetro de evidências para alegações de criônica e extensão da vida — quão quente é a prova, de verdade?

## O que faz

Pontua alegações de criônica e extensão da vida pelo desenho do estudo (ECR, coorte, animal, in-vitro, anedota, nenhum), revisão por pares, replicação, dados humanos, tamanho da amostra e conflitos de interesse — com teto de 97, porque prova é sempre provisória. Promessas de reanimação criônica sem evidência humana têm teto de 15 e são sinalizadas: reanimação nunca foi demonstrada. Cada alegação ganha grau (forte / moderada / fraca / especulativa), sinais de alerta e próximos passos (peça um ensaio humano, confira o registro, consulte um profissional de saúde).

Dashboard escuro premium em torno de um termômetro de evidências gigante (neon fúcsia): o nível do mercúrio é a evidência média, e os cartões trazem barras de grau e chips de alerta.

## Demo (saída real, dados fictícios fixos, 2026-12-18)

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

![Print](assets/print.png)

## Gráfico (gerado pelo próprio código)

![grafico](assets/grafico.svg)

## Como rodar

Zero dependências, só biblioteca padrão. O servidor escuta **só em 127.0.0.1** — nada sai da sua máquina, sem CDN, sem telemetria. (Rust)

```sh
./bin/ara2083 demo
./bin/ara2083 check exemplo/claims.json
./bin/ara2083 grafico assets/grafico.svg
./bin/ara2083 serve        # http://127.0.0.1:20830
./bin/ara2083 --version
./bin/ara2083 demo --lang pt
make check
```

The web UI is fully trilingual (EN default, PT, ES) with a visible selector and the preference saved in `localStorage`.

## API (só local)

- `GET /api/health` → `{"ok":true,"agente":"ara2083","porta":20830}`
- `GET /api/demo` → demo summary JSON
- `POST /api/check` with `{"claims":[...]}` (see `exemplo/claims.json`) → summary JSON

## Testes

`make check` roda a suíte completa (incluindo checagens trilíngues de UI/READMEs), regenera o gráfico e confere o diff byte a byte, e roda a demo e o comando principal no exemplo.

## Privacidade

Local-first: suas entradas são processadas nesta máquina e nunca enviadas a lugar nenhum. Sem contas, sem rastreamento.

## Limites honestos

Limites honestos: organizador educacional de evidências a partir de fatos de desenho de estudo que você fornece. Não julga nenhuma empresa, não substitui orientação médica e nenhuma nota significa que um tratamento funciona para você. A reanimação criônica nunca foi demonstrada em humanos. Fale com um profissional de saúde qualificado antes de qualquer decisão de saúde.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
