<p align="center"><img src="assets/demo.gif" alt="ARA 1899 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1899 logo" width="120"></p>

# ARA 1899 — Central de Transporte

**La estación de transbordo de la familia 18xx — 99 agentes de transporte y viajes, un buscador.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1899/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1899 cataloga los 99 agentes de la familia 18xx (ara1800–ara1898) con nombre, función y lenguaje del plan de la familia. Busca por texto, filtra por lenguaje (Go 25 · TypeScript 25 · Python 25 · Rust 24), mira contadores por lenguaje y salta a cada repositorio en GitHub.

- Héroe anillos de transbordo
- Búsqueda en vivo + píldoras de filtro por lenguaje, contadores por lenguaje
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI catalog/demo/grafico/serve + API JSON local

## Interfaz

![ARA 1899](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1899 demo
./bin/ara1899 catalog exemplo/catalog.json
./bin/ara1899 grafico assets/grafico.svg
./bin/ara1899 serve   # http://127.0.0.1:18990
make check
```

## Demo determinista

```text
ARA 1899 — Central Transport Hub (demo, 2026-12-18)
- ara1800 Roteirista de Rotas · Ônibus Urbano    Go          planeja rotas e alternativas de ônibus na cidade
- ara1801 Bus Stop Departure Board               TypeScript  departure board planner with headways and first/last bus notes
- ara1802 Metro Line Planner                     Python      metro lines, transfers and travel-time planner
- ara1803 Train Journey Planner                  Rust        intercity train journey planner with connections and buffers
- ara1804 Commute Cost Calculator                Go          compare commute modes by cost, time and comfort
- ara1805 Bike Commute Planner                   TypeScript  bike commute route, gear and arrival planner
- ara1806 Walking Route Planner                  Python      walking routes with shade, safety and rest stops
- ara1807 Car Trip Fuel Calculator               Rust        fuel, tolls and total cost calculator for car trips
- ara1808 EV Charging Trip Planner               Go          electric vehicle charging stops and range planner
- ara1809 Road Trip Itinerary Builder            TypeScript  road trip day-by-day itinerary with stops and driving limits
- ara1810 Flight Layover Planner                 Python      layover time, terminal changes and risk planner
- ara1811 Airport Transfer Planner               Rust        airport transfer options by time, cost and luggage
- ... and 87 more
99 agents shown · catalog 99 (1800-1898) · Go 25 · TypeScript 25 · Python 25 · Rust 24
```

## Entrada de ejemplo

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | verificación de salud |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/search` | buscar en el catálogo |

## Pruebas

```bash
make check
```

Las pruebas de integración Rust confirman exactamente 99 entradas en el catálogo (1800–1898), contadores por lenguaje, búsqueda por texto/lenguaje, la página trilingüe y los tres README.

## Privacidad

Funciona solo en `127.0.0.1:18990`. Sin red externa, sin CDN, sin telemetría, sin cuentas. Tus datos nunca salen de tu máquina.

## Límites honestos

La central cataloga nombres, funciones y lenguajes del plan de la familia y enlaza hacia fuera; no ejecuta, actualiza ni garantiza los 99 agentes. Cada agente es local-first y documenta sus propios límites.

## Licencia

MIT — mira [LICENSE](LICENSE).
