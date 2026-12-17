# ARA 1115 · Compañero de Salud Mental

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1115 Compañero de Salud Mental demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1115 logo" width="96" align="left">

**Un jardín tranquilo para rutinas, registros y respiración guiada — compañía, nunca terapia.**

ARA 1115 acompaña rutinas y cuidados de salud mental: registra check-ins diarios (horas de sueño, ánimo y energía de 1–5, pequeños hábitos de cuidado) y resume promedios, tu racha de días y hábitos registrados, ofrece observaciones suaves sobre los números que escribiste, sugiere pequeñas ideas de rutina (desacelerar, luz del día, conexión, un ancla diminuta) y elige un patrón de respiración guiada con conteo de ciclos para los minutos que tienes. La página es un jardín tranquilo verde azulado/rosa suave con círculo de respiración animado. Todo se ejecuta en tu máquina: sin cuenta, sin telemetría, sin red externa, cero dependencias (solo biblioteca estándar de Rust).

<br clear="left">

![Página trilingüe](assets/print.png)

## Qué hace

- **Resúmenes de registros** — promedios de sueño/ánimo/energía, racha de días consecutivos y hábitos de cuidado registrados, desde tus números.
- **Observaciones suaves** — descripciones simples de los patrones registrados (noches cortas, días de ánimo bajo) con sugerencias amables y generales — nunca un diagnóstico.
- **Respiración guiada** — patrón elegido por tus promedios (4-4-6 exhalación más larga, 4-2-4 pausa menor, 4-4-4 equilibrado) con círculo animado y contador de ciclos.
- **Señalización de apoyo** — cuando se registran varios días de ánimo bajo, sugiere explícitamente apoyo profesional; la orientación de crisis siempre está visible.
- **Interfaz trilingüe** — UI completa en inglés (predeterminado), portugués y español, con selector EN/PT/ES visible y preferencia guardada.

![Gráfico generado por el agente](assets/grafico.svg)

## Ejemplo real (demo determinista)

```console
$ ./bin/ara1115 demo
ARA 1115 Mental Health Companion — demo (fictional week) (2026-12-17)
Check-ins: 7 · streak 7 day(s) · care habits logged: 17
Avg sleep 6.6h · avg mood 3.0/5 · avg energy 2.7/5
Breathing practice: 4-4-4 x25 cycles
  - obs_sleep 6.6h (sleep_ok)
  - obs_mood 3.0/5 (mood_steady)
  - obs_energy 2.7/5 (energy_ok)
  - sug_wind_down tonight (wind_down)
  - sug_daylight today (daylight)
  - sug_talk one person (talk)
  - sug_routine tomorrow (routine)
  - sug_breathing 4-4-4 x25 (breathing)
  [info] not_therapy
Not therapy, diagnosis or crisis care — companionship and routine support only.
If you ever feel you might act on thoughts of harming yourself, or you feel unsafe, please reach out right now: contact your local emergency services, go to the nearest emergency department, or talk to a trusted person or a qualified mental-health professional. You deserve support, and help exists in every country — this tool cannot provide it.
```

Analiza tu propia entrada desde un archivo JSON (ver `exemplo/checkins.json`):

```console
$ ./bin/ara1115 companion exemplo/checkins.json
```

## Cómo ejecutarlo

```console
$ ./bin/ara1115 serve
```

Luego abre http://127.0.0.1:11150 — interfaz completa en inglés (predeterminado), portugués y español, con selector EN/PT/ES visible y preferencia guardada en `localStorage`.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1115","porta":11150}`
- `GET /api/demo` → summary for the fictional demo week
- `POST /api/companion` → `{"checkins":[...],"breathingMinutes":5}` or a flat single-day check-in

## Pruebas

```console
$ cargo test
$ make check
```

## Privacidad

Todo se ejecuta localmente en `127.0.0.1:11150`. Sin cuenta, sin telemetría, sin red externa, sin CDN, cero dependencias (solo biblioteca estándar de Rust). Tus datos nunca salen de tu máquina.

## Límites honestos

**Este compañero no es terapia, diagnóstico, tratamiento ni atención de crisis, y no evalúa tu salud mental.** Solo resume números que escribes y sugiere ideas generales de rutina. Si alguna vez sientes que podrías actuar sobre pensamientos de hacerte daño, o te sientes inseguro, busca ayuda ahora: contacta a los servicios de emergencia locales, ve al servicio de urgencias más cercano o habla con una persona de confianza o un profesional de salud mental calificado. Mereces apoyo, y existe ayuda en todos los países — esta página no puede proporcionarla.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
