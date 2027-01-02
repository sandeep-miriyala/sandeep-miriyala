<div align="center">

<a href="https://sandeep-miriyala.github.io/sandeep-miriyala/"><img src="assets/banner.svg" alt="Sandeep Miriyala (సందీప్ మిరియాల · सन्दीप मिरियाल): Technical Lead, .NET and agentic AI, accessibility and Indian languages" width="100%"></a>

**Technical Lead building .NET platforms and agentic AI that everyone can use, in every Indian language.**<br>
13+ years in enterprise software · Technical Lead since 2021 · Generative AI certified, IIT Patna (2026)

[![Portfolio](https://img.shields.io/badge/Portfolio-000633?style=for-the-badge)](https://sandeep-miriyala.github.io/sandeep-miriyala/)
[![LinkedIn](https://img.shields.io/badge/LinkedIn-Connect-0A66C2?style=for-the-badge&logo=linkedin&logoColor=white)](https://www.linkedin.com/in/sandeepmiriyala)
[![YuktAI](https://img.shields.io/badge/YuktAI-Docs_%26_demos-0053ED?style=for-the-badge)](https://sandeep-miriyala.github.io/yuktai/)
[![AksharaTantra](https://img.shields.io/badge/AksharaTantra-Visit-8A5300?style=for-the-badge)](https://aksharatantra.miriyala.in/)

🟢 **Open to .NET architecture and AI engineering roles**

</div>

---

## About me

- **Enterprise engineering (13+ years):** distributed systems, APIs and business-critical software across **banking, healthcare, telecom, insurance and shipping**.
- **Technical leadership:** leading engineering teams since 2021 across **.NET**, **React/Next.js**, **TypeScript**, **Python**, **Rust (WASM)** and **PostgreSQL**.
- **Agentic and local-first AI:** **RAG, LangChain, LangGraph, MCP and WebMCP**, plus privacy-first on-device browser AI. Certified in **Generative AI, IIT Patna (2026)**.
- **Inclusive technology:** **WCAG 2.2** accessibility and **Telugu and Indian-language** computing.

---

## Featured work

<table>
<tr>
<td width="64" valign="top"><img src="assets/icons/yuktai.svg" width="56" height="56" alt="YuktAI logo"></td>
<td>

### [YuktAI](https://github.com/sandeep-miriyala/yuktai): accessible, local-first web and AI toolkit
Web apps everyone can use, in **22 Indian languages**, running entirely in the browser. Works with Next.js, React, plain HTML and jQuery: `npm create yuktai@latest`

- ⚡ **Rust/WebAssembly data grid** that sorts **10 lakh (1M) rows in under a second**
- ♿ Built-in **WCAG 2.2** accessibility controls and audit
- 🔤 **Telugu and Indic** voice, search and collation
- 🤖 **80+ UI components**, **163 icons** and **WebMCP** for browser AI agents

**Stack:** `Rust` `WebAssembly` `Next.js` `React` `TypeScript` `WebMCP` `Python`

[![Source](https://img.shields.io/badge/Source_code-181717?style=flat-square&logo=github&logoColor=white)](https://github.com/sandeep-miriyala/yuktai)
[![Docs](https://img.shields.io/badge/Docs_%26_demos-0053ED?style=flat-square)](https://sandeep-miriyala.github.io/yuktai/)
[![npm](https://img.shields.io/npm/v/@yuktishaalaa/yuktai?style=flat-square&label=npm)](https://www.npmjs.com/package/@yuktishaalaa/yuktai)
[![Stars](https://img.shields.io/github/stars/sandeep-miriyala/yuktai?style=flat-square&label=stars)](https://github.com/sandeep-miriyala/yuktai/stargazers)

</td>
</tr>
</table>

<details>
<summary><b>📦 The 9 YuktAI packages (npm, PyPI and crates.io)</b></summary>
<br>

| Package | Registry | Install | What it does |
| :--- | :--- | :--- | :--- |
| **`@yuktishaalaa/yuktai`** | npm | `npm i @yuktishaalaa/yuktai` | Core toolkit: Rust/WASM data grid, WCAG copilot, 163 icons and 80+ UI components |
| **`@yuktishaalaa/assistant`** | npm | `npm i @yuktishaalaa/assistant` | Drop-in accessibility widget and "Ask this page" AI assistant for any site |
| **`@yuktishaalaa/a11y`** | npm | `npm i @yuktishaalaa/a11y` | Standalone WCAG 2.2 engine: contrast, dyslexia font, colour-blind filters, audit |
| **`@yuktishaalaa/ask-page`** | npm | `npm i @yuktishaalaa/ask-page` | Local-first "Ask this page" side panel powered by on-device browser AI |
| **`create-yuktai`** | npm | `npm create yuktai@latest` | Creates a Next.js + Rust + Python app in one command |
| **`yuktai`** | npm | `npx yuktai init` | Developer CLI for dev servers, testing agents and scaffolding pages and APIs |
| **`@yuktishaalaa/shubhalekha`** | npm | `npm i @yuktishaalaa/shubhalekha` | Digital invitations for 15 Indian celebrations in 22 languages |
| **`yuktai[setu]`** | PyPI | `pip install "yuktai[setu]"` | Offline, zero-server Setu bridge for Django, Flask, FastAPI and Streamlit |
| **`yuktai`** | crates.io | `cargo add yuktai` | Core Rust engines for Telugu-aware search and collation, and the 1M-row grid |

</details>

<table>
<tr>
<td colspan="2">

### [telugu-akshara](https://github.com/sandeep-miriyala/telugu-akshara): Telugu-aware text segmentation, published as a Rust crate

Segments Telugu text into orthographic **akshara** units, the way a Telugu reader actually perceives "one letter" — not raw Unicode characters, and not generic UAX #29 grapheme clusters. Telugu is a Brahmic script: a visible letter is often a base consonant plus a dependent vowel sign, and conjuncts ("vattulu") join two or more consonants with a virama. This crate implements those joining rules directly.

- 🧪 **29 unit tests + 2 doc-tests**, verified against real classical poetry — two Potana *Bhagavatam* verses, plus lines from Vemana Satakam, Sumati Satakam and a Bhadrachala Ramadasu kirtana
- 🔗 Correctly keeps virama-joined conjuncts (including triple- and four-element clusters), vowel signs, anusvara/visarga, and ZWJ-forced joins attached to their base consonant
- 📦 **Zero dependencies**, published on crates.io, MIT/Apache-2.0
- 🕸️ Compiles to **WebAssembly** for client-side Telugu text processing in the browser, no server round-trip

**Stack:** `Rust` `WebAssembly`

[![Source](https://img.shields.io/badge/Source_code-181717?style=flat-square&logo=github&logoColor=white)](https://github.com/sandeep-miriyala/telugu-akshara)
[![crates.io](https://img.shields.io/crates/v/telugu-akshara.svg?style=flat-square)](https://crates.io/crates/telugu-akshara)
[![docs.rs](https://docs.rs/telugu-akshara/badge.svg)](https://docs.rs/telugu-akshara)

</td>
</tr>
</table>

<table>
<tr>
<td width="50%" valign="top">

### 🔎 [AI Job Finder](https://github.com/sandeep-miriyala/job-finder)
An agent that searches job sites and recruiters' hiring posts **4 times a day**, scores each role against my skills with Groq, shows skill gaps, drafts cover letters and tracks applications in an installable PWA dashboard.

`Rust` `Groq` `GitHub Actions` `PWA`

[Live dashboard](https://sandeep-miriyala.github.io/job-finder/) · [Source](https://github.com/sandeep-miriyala/job-finder)

</td>
<td width="50%" valign="top">

### 🔤 [AksharaTantra](https://aksharatantra.miriyala.in/)
A platform for Indian-language computing: script utilities, orthography tools and accessible digital tools that make Indic scripts work properly on the web.

`Indic scripts` `Orthography` `Accessibility`

[Visit AksharaTantra](https://aksharatantra.miriyala.in/)

</td>
</tr>
</table>

### More projects and contributions

| Project | What it is |
| :--- | :--- |
| [**AksharaChitra**](https://github.com/sandeep-miriyala/AksharaChitra) | Offline poster maker for 8 Indian languages, with on-device OCR |
| [**AIHACK**](https://github.com/sandeep-miriyala/AIHACK) | Free in-browser AI tools for Indian languages: OCR, speech and document analysis |
| [**పద్యాలవాల (Padyalavala)**](https://github.com/sandeep-miriyala/padyalavala) | Telugu poetry app with Rust-powered search, an AI assistant and audio playback |
| [**XERJ Corpus Hub**](https://hub.xerj.org/contributors/sandeepmiriyala03) | Open dataset contributions for Telugu and Indian-language NLP |

---

## What I work with

| Area | Technologies |
| :--- | :--- |
| **Back end and systems** | `C#` `.NET` `ASP.NET Web API` `Python` (FastAPI, Django, Flask) `Rust` |
| **Front end and web** | `React` `Next.js` `TypeScript` `JavaScript` `WebAssembly` `PWA` `WCAG 2.2` |
| **AI and agents** | `RAG` `LangChain` `LangGraph` `MCP` `WebMCP` `Chrome built-in AI` `Groq` |
| **Data and delivery** | `PostgreSQL` `pgvector` `SQL Server` `Redis` `Azure DevOps` `GitHub Actions` `xUnit` `Playwright` |

---

## GitHub activity

<!--STATS:START-->
<img src="dashboard.svg" alt="Commits per year" width="100%">

**2,542** commits · **2,619** total contributions across active years · [View Live Portfolio](https://sites.google.com/view/sandeepmiriyala)

<details>
<summary><b>📅 View year-by-year breakdown</b></summary>
<br>

| Year | Commits | Pull requests | Issues | All contributions |
| :--- | ---: | ---: | ---: | ---: |
| **2027** | 19 | 0 | 0 | 19 |
| **2026** | 1,459 | 7 | 0 | 1,526 |
| **2025** | 1,062 | 0 | 0 | 1,069 |
| **2017** | 0 | 0 | 0 | 1 |
| **2014** | 2 | 0 | 0 | 3 |
| **2013** | 0 | 0 | 0 | 1 |

</details>
<!--STATS:END-->

---

## Let's connect

I'm looking for leadership and architecture roles in **.NET, full-stack engineering and agentic AI systems**. The quickest way to reach me is [LinkedIn](https://www.linkedin.com/in/sandeepmiriyala), or see everything on my [portfolio](https://sandeep-miriyala.github.io/sandeep-miriyala/).

<div align="center">

*Build something useful. Share what you learn. Keep improving.*

<sub>All projects here are personal projects, built only in my own free time on my own devices and accounts. They are not related to, created for, or endorsed by my employer or its clients.</sub>

</div>
