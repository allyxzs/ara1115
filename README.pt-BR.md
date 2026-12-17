# ARA 1115 · Companheiro de Saúde Mental

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1115 Companheiro de Saúde Mental demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1115 logo" width="96" align="left">

**Um jardim calmo para rotinas, registros e respiração guiada — companhia, nunca terapia.**

O ARA 1115 acompanha rotinas e cuidados de saúde mental: registre check-ins diários (horas de sono, humor e energia de 1–5, pequenos hábitos de cuidado) e ele resume médias, sua sequência de dias e hábitos registrados, oferece observações gentis sobre os números que você digitou, sugere pequenas ideias de rotina (desacelerar, luz do dia, conexão, uma âncora minúscula) e escolhe um padrão de respiração guiada com contagem de ciclos para os minutos que você tem. A página é um jardim calmo verde-água/rosa suave com círculo de respiração animado. Tudo roda na sua máquina: sem conta, sem telemetria, sem rede externa, zero dependências (só biblioteca padrão do Rust).

<br clear="left">

![Página trilíngue](assets/print.png)

## O que faz

- **Resumos de registros** — médias de sono/humor/energia, sequência de dias consecutivos e hábitos de cuidado registrados, a partir dos seus números.
- **Observações gentis** — descrições simples dos padrões registrados (noites curtas, dias de humor baixo) com sugestões gentis e gerais — nunca um diagnóstico.
- **Respiração guiada** — padrão escolhido pelas suas médias (4-4-6 expiração mais longa, 4-2-4 pausa menor, 4-4-4 equilibrado) com círculo animado e contador de ciclos.
- **Indicação de apoio** — quando vários dias de humor baixo são registrados, sugere explicitamente apoio profissional; a orientação de crise está sempre visível.
- **Interface trilíngue** — UI completa em inglês (padrão), português e espanhol, com seletor EN/PT/ES visível e preferência salva.

![Gráfico gerado pelo agente](assets/grafico.svg)

## Exemplo real (demo determinística)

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

Analise sua própria entrada a partir de um arquivo JSON (veja `exemplo/checkins.json`):

```console
$ ./bin/ara1115 companion exemplo/checkins.json
```

## Como rodar

```console
$ ./bin/ara1115 serve
```

Depois abra http://127.0.0.1:11150 — interface completa em inglês (padrão), português e espanhol, com seletor EN/PT/ES visível e preferência salva em `localStorage`.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1115","porta":11150}`
- `GET /api/demo` → summary for the fictional demo week
- `POST /api/companion` → `{"checkins":[...],"breathingMinutes":5}` or a flat single-day check-in

## Testes

```console
$ cargo test
$ make check
```

## Privacidade

Tudo roda localmente em `127.0.0.1:11150`. Sem conta, sem telemetria, sem rede externa, sem CDN, zero dependências (só biblioteca padrão do Rust). Seus dados nunca saem da sua máquina.

## Limites honestos

**Este companheiro não é terapia, diagnóstico, tratamento nem cuidado de crise, e não avalia sua saúde mental.** Ele só resume números que você digita e sugere ideias gerais de rotina. Se algum dia você sentir que pode agir sobre pensamentos de se machucar, ou se sentir inseguro, procure ajuda agora: contate os serviços de emergência locais, vá ao pronto-socorro mais próximo ou fale com uma pessoa de confiança ou um profissional de saúde mental qualificado. Você merece apoio, e existe ajuda em todos os países — esta página não pode fornecê-la.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
