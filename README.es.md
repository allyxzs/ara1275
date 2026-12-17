<p align="center"><img src="assets/demo.gif" alt="ARA 1275 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1275 logo" width="120"></p>

# ARA 1275 — Gestor de Capacitación Interna

**Rutas de capacitación por equipo, finalizaciones y plazos — organizados solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1275/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1275 organiza rutas de capacitación interna por equipo: inscritos vs. finalizados, tasa de finalización, horas planificadas, rutas en riesgo de perder el plazo y la próxima acción de cada ruta.

- Interfaz trilingüe EN (predeterminado) / PT / ES con selector visible y preferencia guardada (localStorage)
- Panel oscuro premium con paleta y diseño propios
- CLI + API JSON local, demo sin conexión determinista, gráfico SVG generado por el propio código
- Solo biblioteca estándar, cero dependencias, sin red externa, sin telemetría

## Interfaz

![ARA 1275](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo localmente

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

## Pruebas

```bash
make check   # tests + deterministic chart diff + demo + example
```

Tests cover the core logic, the three languages (same i18n key set in EN/PT/ES, selector, EN default, localStorage) and that the three READMEs exist and link to each other.

## Privacidad

Todo se ejecuta en tu máquina: el servidor escucha solo en `127.0.0.1:12750`, sin CDN, sin telemetría y ningún dato sale de la computadora. Los datos de personas/capacitación pegados quedan en el proceso local.

## Límites honestos

Es un organizador local basado solo en los datos que aportas. No sustituye tu LMS, registros de RR. HH., control de cumplimiento ni el juicio profesional. Verifica nombres, plazos y finalizaciones en los sistemas oficiales antes de emitir certificados o reportar cifras.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
