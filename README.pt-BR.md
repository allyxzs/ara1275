<p align="center"><img src="assets/demo.gif" alt="ARA 1275 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1275 logo" width="120"></p>

# ARA 1275 — Gestor de Treinamento Interno

**Trilhas de capacitação por equipe, conclusões e prazos — organizados só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1275/actions/workflows/ci.yml/badge.svg)

## O que faz

ARA 1275 organiza trilhas de treinamento interno por equipe: inscritos vs. concluintes, taxa de conclusão, horas planejadas, trilhas em risco de perder o prazo e a próxima ação de cada trilha.

- Interface trilíngue EN (padrão) / PT / ES com seletor visível e preferência salva (localStorage)
- Dashboard escuro premium com paleta e layout próprios
- CLI + API JSON local, demo offline determinística, gráfico SVG gerado pelo próprio código
- Só biblioteca padrão, zero dependências, sem rede externa, sem telemetria

## Interface

![ARA 1275](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar localmente

Rust, standard library only. No external dependencies.

```bash
./bin/ara1275 demo
./bin/ara1275 plan exemplo/treinamento.json
./bin/ara1275 grafico assets/grafico.svg
./bin/ara1275 serve   # http://127.0.0.1:12750
make check
```

Demo output (deterministic, fictional data, reference date 2026-12-17):

```text
ARA 1275 — Internal Training Manager (reference date 2026-12-17)
tracks=5 completion=76.8% planned_hours=596 at_risk=2
- [alert] Engineering — Secure Coding — 6/15 completed (40.0%), 10h per person; next: escalate: 9 people left, 3d to deadline (score 40.0)
- [alert] Sales — Product Playbook — 9/18 completed (50.0%), 8h per person; next: escalate: 9 people left, 4d to deadline (score 50.0)
- [ok] Support — Customer Care Basics — 21/24 completed (87.5%), 6h per person; next: remind 3 people, 12d to deadline (score 87.5)
- [ok] Operations — Workplace Safety — 30/32 completed (93.8%), 4h per person; next: remind 2 people, 20d to deadline (score 93.8)
- [ok] People — Inclusive Hiring — 10/10 completed (100.0%), 3h per person; next: issue certificates (score 100.0)
```

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1275","porta":12750}`
- `GET /api/demo` → demo result as JSON (`summary` + `items`)
- `POST /api/plan` with JSON like `exemplo/treinamento.json` → same result shape
- `GET /` → trilingual page (EN default, PT, ES; preference saved in localStorage)

## Testes

```bash
make check   # tests + deterministic chart diff + demo + example
```

Tests cover the core logic, the three languages (same i18n key set in EN/PT/ES, selector, EN default, localStorage) and that the three READMEs exist and link to each other.

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1:12750`, sem CDN, sem telemetria e nenhum dado sai do computador. Dados de pessoas/treinamento colados ficam no processo local.

## Limites honestos

É um organizador local baseado apenas nos dados que você fornece. Não substitui seu LMS, registros de RH, controle de conformidade ou julgamento profissional. Confira nomes, prazos e conclusões nos sistemas oficiais antes de emitir certificados ou reportar números.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
