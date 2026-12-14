# Mapa do livro — Fundamentals of Software Architecture (2ª ed.)

> Mark Richards & Neal Ford · O'Reilly, 2025 · ~496 páginas
>
> **Seu objetivo:** entender de verdade os fundamentos da arquitetura de software, na transição para arquiteto.

**Como achar as páginas no PDF:** a página do PDF é a página impressa + 24. Por exemplo, a página impressa 87 fica na página 111 do PDF.

---

## 1. Tese central

Arquitetura de software **não é escolher um estilo da moda**. É um processo de análise que tem quatro dimensões:

1. **Características arquiteturais** (as "-ilities"): o que o sistema precisa *suportar*, como escalabilidade, disponibilidade e deployability.
2. **Componentes lógicos**: o que o sistema *faz*, ou seja, os blocos de comportamento organizados por domínio.
3. **Estilo arquitetural**: o ponto de partida estrutural, escolhido *depois* de analisar os dois itens acima.
4. **Decisões arquiteturais**: as regras que restringem como o sistema é construído, com o *porquê* registrado.

Por cima de tudo isso valem as **três leis** do livro:

- **1ª lei:** tudo em arquitetura é um trade-off. Se você acha que algo não tem trade-off, é porque ainda não o encontrou.
- **2ª lei:** o *porquê* importa mais que o *como*.
- **3ª lei:** quase nenhuma decisão é binária. As decisões ficam num espectro entre extremos.

A ideia que amarra o livro: o arquiteto busca a **"least worst architecture"** (a arquitetura menos ruim para aquele contexto), não a melhor em absoluto. Depois **governa** essa arquitetura de forma objetiva, com fitness functions, para que ela não se degrade.

---

## 2. Conceitos-chave

| Conceito | Em uma linha |
|---|---|
| **Características arquiteturais** | Requisitos que não são do domínio, mas decidem o sucesso do sistema. São operacionais, estruturais, de nuvem ou transversais. |
| **Least worst architecture** | Não dá para maximizar todas as características ao mesmo tempo. O objetivo é escolher as poucas que importam. |
| **Architecture quantum** | A menor parte do sistema que pode ser implantada de forma independente, com alta coesão funcional e as próprias características. Define o *escopo* das -ilities. |
| **Componentes lógicos** | A unidade em que o arquiteto "enxerga" o sistema, acima das classes e abaixo dos serviços. |
| **Particionamento técnico vs. por domínio** | Organizar o sistema por camadas técnicas ou por áreas de negócio. Essa escolha muda tudo que vem depois. |
| **Acoplamento e coesão; connascence** | O vocabulário para medir modularidade com precisão, além do "acoplado demais". |
| **Fitness functions** | Testes automatizados que verificam se uma característica arquitetural continua sendo atendida. É a governança como código. |
| **Monolito vs. distribuído** | As 8 falácias da computação distribuída são o custo de entrada de qualquer estilo distribuído. |
| **Estilo vs. padrão** | Estilo é a topologia nomeada (microsserviços, EDA...). Padrão é uma solução contextual (CQRS, saga, sidecar...). |
| **ADR** | Architecture Decision Record: o registro curto do *porquê* de uma decisão. |
| **Risk storming** | Uma técnica colaborativa para identificar riscos da arquitetura. |
| **Interseções** | A arquitetura só funciona se estiver alinhada com implementação, infra, dados, times, engenharia e negócio. |

---

## 3. Classificação dos capítulos

**Legenda**

- 🔴 **Essencial:** ler no original, com o relatório como guia.
- 🟡 **Só relatório:** as ideias importam, mas os exemplos e as repetições não.
- ⚪ **Referência:** pular agora e voltar quando precisar.

**Balanço:** 🔴 ~220 páginas · 🟡 ~195 páginas · ⚪ ~75 páginas.

Você leria no original cerca de **45% do livro**, uma redução de ~55%, dentro da meta para livros de arquitetura.

---

### Introdução

| Cap. | Título | Páginas | Classe | Por quê |
|---|---|---|---|---|
| 1 | Introduction | 1–13 | 🟡 | Define as 4 dimensões, as 3 leis e as 8 expectativas do arquiteto. É denso em ideias e curto, e o relatório cobre bem. |

### Parte I — Fundamentos (o coração do livro)

| Cap. | Título | Páginas | Classe | Por quê |
|---|---|---|---|---|
| 2 | Architectural Thinking | 17–36 | 🔴 | Arquitetura vs. design, amplitude técnica e análise de trade-offs. É a mudança de mentalidade de dev para arquiteto. |
| 3 | Modularity | 37–54 | 🟡 | Coesão, acoplamento e métricas. Vale ler no original só a parte de **connascence (49–53)**. |
| 4 | Architectural Characteristics Defined | 55–66 | 🔴 | A base de tudo: o que são as -ilities e a ideia de *least worst architecture*. |
| 5 | Identifying Architectural Characteristics | 67–80 | 🔴 | Como extrair as características do negócio, com uma kata prática. É uma habilidade central do arquiteto. |
| 6 | Measuring and Governing Architecture Characteristics | 81–94 | 🔴 | Medições e **fitness functions**. Transforma arquitetura em engenharia. |
| 7 | The Scope of Architectural Characteristics | 95–106 | 🔴 | **Architecture quantum.** Explica por que microsserviços têm -ilities por serviço, o que é diretamente aplicável ao seu dia a dia. |
| 8 | Component-Based Thinking | 107–128 | 🔴 | Como descobrir componentes lógicos e granularidade, e a diferença entre arquitetura lógica e física. |

### Parte II — Estilos arquiteturais

| Cap. | Título | Páginas | Classe | Por quê |
|---|---|---|---|---|
| 9 | Foundations | 131–152 | 🟡 | Estilo vs. padrão e as falácias da rede (você já as vive na prática). Ler no original só o **particionamento (137–143)**. |
| 10 | Layered | 153–164 | 🟡 | Você conhece bem. O relatório foca nos riscos, como o *sinkhole*, e em quando *não* usar. |
| 11 | Modular Monolith | 165–180 | 🟡 | Muito relevante para .NET hoje. As ideias importam mais que os exemplos. |
| 12 | Pipeline | 181–192 | ⚪ | Nicho: ETL e processamento em etapas. |
| 13 | Microkernel | 193–208 | ⚪ | Plug-ins e produtos customizáveis. Volte quando surgir o caso. |
| 14 | Service-Based | 209–226 | 🟡 | O meio-termo pragmático entre monolito e microsserviços. Ótimo para comparar. |
| 15 | Event-Driven | 227–282 | 🔴 | O maior capítulo e um dos mais aplicáveis (SNS/SQS, Service Bus, Kafka): erros, perda de dados, mediador vs. broker. |
| 16 | Space-Based | 283–314 | ⚪ | Escala extrema com data grids. Caso raro. |
| 17 | Orchestration-Driven SOA | 315–328 | ⚪ | Histórico. A lição principal (reuso gera acoplamento) entra no relatório do cap. 18. |
| 18 | Microservices | 329–358 | 🔴 | Bounded context, granularidade, coreografia vs. orquestração e **sagas**. Revisa e dá profundidade ao que você já usa. |
| 19 | Choosing the Appropriate Architecture Style | 359–370 | 🔴 | Junta tudo: os critérios para escolher um estilo, com dois estudos de caso. |
| 20 | Architectural Patterns | 371–385 | 🟡 | Hexagonal, service mesh, orquestração vs. coreografia, CQRS e broker-domain. Catálogo de padrões. |

### Parte III — Técnicas e soft skills

| Cap. | Título | Páginas | Classe | Por quê |
|---|---|---|---|---|
| 21 | Architectural Decisions | 387–404 | 🔴 | Antipadrões de decisão e **ADRs**. É o seu principal entregável como arquiteto. |
| 22 | Analyzing Architecture Risk | 405–422 | 🟡 | Matriz de risco e risk storming. A técnica é simples, e o relatório traz o passo a passo. |
| 23 | Diagramming Architecture | 423–432 | 🟡 | C4, UML e diretrizes de diagramação. Curto e prático. |
| 24 | Making Teams Effective | 433–452 | 🟡 | Perfis de arquiteto (control-freak, armchair, effective) e checklists. |
| 25 | Negotiation and Leadership Skills | 453–468 | 🟡 | Negociação com negócio, outros arquitetos e devs, e os 4 Cs. Importante para a transição, mas as ideias cabem no relatório. |
| 26 | Architectural Intersections | 469–486 | 🟡 | Como a arquitetura se alinha a infra, dados, times e IA generativa. |
| 27 | The Laws of Software Architecture, Revisited | 487–496 | 🔴 | Curto e fecha o livro. Traz trade-offs concretos (lib compartilhada vs. serviço compartilhado, síncrono vs. assíncrono). |

---

## 4. Ordem de leitura sugerida

1. **Base mental:** cap. 1 (relatório) → 2 → 4 → 5
2. **Medir e escopar:** 6 → 7 → 3 (relatório + connascence)
3. **Estrutura:** 8 → 9 (relatório + particionamento)
4. **Estilos:** relatórios de 10, 11 e 14 → **15** → **18** → **19**
5. **Padrões e decisões:** 20 (relatório) → **21**
6. **Soft skills e contexto:** relatórios de 22 a 26
7. **Fechamento:** **27**

---

## 5. Índice de conceitos

Use esta lista para voltar ao livro sob demanda. As páginas são as impressas; some 24 para achar a página no PDF.

### Fundamentos e mentalidade

| Conceito | Cap. | Páginas |
|---|---|---|
| Definição de arquitetura (4 dimensões) | 1 | 2–6 |
| Leis da arquitetura | 1, 27 | 6–8, 487–496 |
| Expectativas do arquiteto | 1 | 8–12 |
| Arquitetura vs. design | 2 | 17–18 |
| Decisões estratégicas vs. táticas | 2 | 18–19 |
| Amplitude técnica (technical breadth) | 2 | 20–24 |
| Regra dos 20 minutos | 2 | 24 |
| Radar pessoal de tecnologia | 2 | 25–30 |
| Análise de trade-offs | 2 | 30–33 |
| Business drivers | 2 | 33 |
| Equilibrar arquitetura e código | 2 | 33–36 |

### Modularidade e acoplamento

| Conceito | Cap. | Páginas |
|---|---|---|
| Modularidade vs. granularidade | 3 | 38 |
| Coesão | 3 | 41–44 |
| Acoplamento aferente/eferente, abstração, instabilidade | 3 | 44–46 |
| Distância da main sequence | 3 | 46–49 |
| Connascence (estática e dinâmica) | 3 | 49–53 |
| Acoplamento estático vs. temporal | 8 | 121–123 |
| Law of Demeter | 8 | 123–125 |
| Domain coupling vs. operational coupling (hexagonal, service mesh) | 20 | 372–375 |

### Características arquiteturais

| Conceito | Cap. | Páginas |
|---|---|---|
| Características operacionais / estruturais / de nuvem / transversais | 4 | 59–64 |
| Least worst architecture | 4 | 64–66 |
| Características compostas (ex.: agilidade) | 5 | 68–69 |
| Extrair características do domínio | 5 | 67–70 |
| Características explícitas vs. implícitas | 5 | 72–77 |
| Limitar e priorizar (top 3) | 5 | 77–80 |
| Medidas operacionais, estruturais e de processo | 6 | 81–86 |
| Complexidade ciclomática | 6 | 83–85 |
| Fitness functions | 6 | 86–94 |
| Architecture quantum | 7 | 96–99 |
| Escopo e comunicação síncrona | 7 | 99–102 |
| Escopo e nuvem | 7 | 105–106 |

### Componentes e estrutura

| Conceito | Cap. | Páginas |
|---|---|---|
| Componentes lógicos | 8 | 107–110 |
| Arquitetura lógica vs. física | 8 | 110–112 |
| Identificar componentes centrais | 8 | 113–117 |
| Atribuir user stories a componentes | 8 | 117–118 |
| Reestruturar componentes | 8 | 120 |
| Estilo vs. padrão | 9 | 131–133 |
| Big ball of mud | 9 | 133 |
| Particionamento técnico vs. por domínio | 9 | 137–143 |
| Lei de Conway / Inverse Conway Maneuver | 9 | 139 |
| Falácias da computação distribuída | 9 | 143–151 |
| Team Topologies e arquitetura | 9 | 151–152 |

### Estilos (entrada principal)

| Conceito | Cap. | Páginas |
|---|---|---|
| Camadas (layers of isolation, sinkhole) | 10 | 153–163 |
| Monolito modular (comunicação entre módulos) | 11 | 165–177 |
| Pipes and filters | 12 | 181–191 |
| Microkernel (core + plug-ins, registry, contracts) | 13 | 193–207 |
| Service-based (granularidade, API gateway, dados) | 14 | 209–224 |
| Escolher entre request-based e event-based | 15 | 280 |
| Space-based (data grid, processing unit) | 16 | 283–313 |
| SOA orquestrada (reuso e acoplamento) | 17 | 315–327 |
| Microsserviços | 18 | 329–356 |
| Critérios para escolher estilo | 19 | 361–364 |

### Eventos, comunicação e dados

| Conceito | Cap. | Páginas |
|---|---|---|
| Eventos vs. mensagens | 15 | 232–233 |
| Derived events / extensible events | 15 | 233–235 |
| Payload de eventos (dados vs. chave) | 15 | 240–246 |
| Antipadrão Swarm of Gnats | 15 | 246–249 |
| Tratamento de erros em EDA | 15 | 249–253 |
| Prevenção de perda de dados | 15 | 253–256 |
| Request-reply assíncrono (correlation ID) | 15 | 256–258 |
| EDA com mediador | 15 | 258–268 |
| Topologias de dados em EDA | 15 | 268–275 |
| Bounded context | 18 | 331–332 |
| Granularidade de serviços | 14, 18 | 213, 332–333 |
| Isolamento de dados | 18 | 333 |
| Reuso operacional (sidecar, service mesh) | 18 | 334–338 |
| Coreografia vs. orquestração | 18, 20 | 341–345, 375–378 |
| Transações e sagas | 18 | 345–348 |
| CQRS | 20 | 378 |
| Broker-domain pattern | 20 | 380 |
| Topologia de banco e arquitetura | 26 | 477–480 |
| Lib compartilhada vs. serviço compartilhado | 27 | 488–490 |
| Mensageria síncrona vs. assíncrona | 27 | 490–492 |

### Decisões, risco e comunicação

| Conceito | Cap. | Páginas |
|---|---|---|
| Antipadrões de decisão (Covering Your Assets, Groundhog Day, Email-Driven) | 21 | 387–390 |
| Significância arquitetural | 21 | 390–391 |
| ADRs (estrutura, armazenamento, padrões) | 21 | 391–402 |
| IA generativa nas decisões | 21, 26 | 402–403, 484–485 |
| Matriz de risco | 22 | 405–406 |
| Risk storming | 22 | 410–416 |
| Diagramação: C4, UML, ArchiMate | 23 | 426–428 |
| Diretrizes de diagrama | 23 | 428–431 |

### Pessoas e liderança

| Conceito | Cap. | Páginas |
|---|---|---|
| Perfis de arquiteto (control-freak, armchair, effective) | 24 | 436–443 |
| Process loss / pluralistic ignorance | 24 | 443–445 |
| Checklists para times | 24 | 445–450 |
| Negociação com negócio, arquitetos e devs | 25 | 453–459 |
| Os 4 Cs da arquitetura | 25 | 459–461 |
| Pragmático, mas visionário | 25 | 461–462 |
| Integração com o time de desenvolvimento | 25 | 465–468 |
| Interseções (implementação, infra, engenharia, negócio) | 26 | 469–484 |

### Material de apoio

| Conceito | Onde | Páginas |
|---|---|---|
| Perguntas de discussão por capítulo | Apêndice | 497–506 |
| Índice remissivo do livro | Índice | 507+ |

---

## Próximo passo

Peça um relatório por capítulo ou por tema. Por exemplo: "capítulo 2", "architecture quantum" ou "sagas".

Pela ordem sugerida, o primeiro relatório seria o do **capítulo 1** (relatório só), seguido do **capítulo 2** (🔴, ler com o relatório como guia).
