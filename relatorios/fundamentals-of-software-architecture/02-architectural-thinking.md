# Cap. 2 — Architectural Thinking

> 🔴 **Essencial** · páginas 17–36 (PDF 41–60) · leitura do original: ~45 min · relatório: ~10 min
>
> **Como usar:** leia este relatório primeiro e depois o capítulo no original. A seção "Roteiro de leitura" diz onde desacelerar.

---

## A ideia central

Pensar como arquiteto é uma **mudança de mentalidade**, não um acúmulo de conhecimento técnico. São quatro mudanças:

1. Saber separar **arquitetura de design**, que formam um espectro e não duas caixas.
2. Trocar parte da **profundidade** técnica por **amplitude**.
3. **Analisar trade-offs** em vez de procurar a resposta certa.
4. **Continuar programando** sem virar gargalo do time.

---

## Os argumentos principais

### 1. Arquitetura vs. design é um espectro (p. 17–20)

A analogia é a de uma casa. Número de andares e formato do telhado são **arquitetura** (estrutura). Cor da parede e tipo de piso são **design** (aparência).

Na prática quase toda decisão fica no meio do caminho. Para posicionar uma decisão, o livro usa três critérios:

| Critério | Mais arquitetura | Mais design |
|---|---|---|
| **Estratégico vs. tático** | Semanas de planejamento, muitos stakeholders, visão de longo prazo | Decidida em minutos, por 1–2 pessoas, pode mudar logo |
| **Esforço para mudar** | Difícil de desfazer ("the stuff that's hard to change", de Fowler) | Fácil de refazer |
| **Peso dos trade-offs** | Trade-offs grandes (ex.: microsserviços trazem escala, mas também custo e complexidade) | Trade-offs pequenos (ex.: quebrar uma classe em duas) |

**Por que importa:** o critério diz **quem é responsável** pela decisão. Decisões perto do lado da arquitetura são do arquiteto, e decisões perto do lado do design são do time.

### 2. Amplitude técnica > profundidade (p. 20–24)

O livro usa uma **pirâmide do conhecimento** com três camadas:

- **O que você sabe** (topo, pequeno): a sua expertise. Ela exige manutenção constante, ou se perde.
- **O que você sabe que não sabe** (meio): tecnologias que você conhece de nome e sabe para que servem.
- **O que você não sabe que não sabe** (base, enorme): soluções perfeitas que você nem sabe que existem.

Para um dev, a carreira é crescer o topo. Para um arquiteto, é **alargar o meio**, levando coisas da base para o meio. Isso significa **abrir mão de parte da expertise** para ganhar repertório. Vale mais saber que existem cinco soluções para um problema do que dominar uma só.

**Duas armadilhas da transição:**

- Tentar ser especialista em tudo e se esgotar.
- **Expertise vencida:** achar que um conhecimento antigo ainda está atualizado. Isso é comum em fundadores que viraram líderes.

**Antipadrão Frozen Caveman (p. 24):** o arquiteto que, depois de se queimar uma vez, transforma aquele risco em obsessão e o aplica em todo projeto. No exemplo do livro, os arquitetos de um cliente perguntavam sempre "e se perdermos a Itália?", por causa de uma única falha de comunicação anos antes. A lição: avaliar risco é importante, mas ele precisa ser **realista**.

### 3. Como ganhar amplitude (p. 24–29)

- **Regra dos 20 minutos:** pelo menos 20 minutos por dia aprendendo algo novo, **de manhã, antes de abrir o e-mail**. Almoço e noite quase nunca funcionam.
- **Radar pessoal**, inspirado no Thoughtworks Technology Radar. São quatro quadrantes (ferramentas, linguagens e frameworks, técnicas, plataformas) e quatro anéis, que no uso pessoal ganham este sentido:

| Anel | Significado pessoal |
|---|---|
| **Hold** | Evitar, inclusive *hábitos* de baixo valor (ex.: fofoca de fórum) |
| **Assess** | Ouvi falar bem, quero avaliar |
| **Trial** | Estou experimentando (spikes, POCs) para poder incluir em análises de trade-off |
| **Adopt** | O que já uso e recomendo |

A recomendação é tratar o seu portfólio técnico **como uma carteira de investimentos: diversificar**. Isso inclui tecnologias de alta demanda e algumas apostas. O livro também ressalta que o *exercício* de montar o radar vale mais que o resultado, porque obriga você a reservar tempo para pensar nisso.

### 4. Analisar trade-offs: o exemplo do leilão (p. 30–33)

**Este é o trecho mais importante do capítulo.** Um serviço `Bid Producer` envia lances para três consumidores (`Bid Capture`, `Bid Tracking` e `Bid Analytics`). A pergunta é: usar **um tópico** (pub/sub) ou **filas** (ponto a ponto)?

À primeira vista o tópico parece óbvio. Fazendo a análise completa:

| | Tópico (pub/sub) | Filas (ponto a ponto) |
|---|---|---|
| **Extensibilidade** | ✅ Novo consumidor só assina. Nada muda no produtor | ❌ Nova fila e mudança no produtor |
| **Desacoplamento** | ✅ O produtor não sabe quem consome | ❌ O produtor conhece cada consumidor |
| **Segurança dos dados** | ❌ Qualquer um pode "grampear" o tópico sem ser notado | ✅ Um consumidor intruso "rouba" mensagens, e a falta é detectada |
| **Contratos** | ❌ Contrato único para todos. Mudou, afeta todos | ✅ Contrato por consumidor |
| **Monitoramento e autoscaling** | ❌ Não dá para medir a fila de cada consumidor | ✅ Cada fila é medida e escalada à parte |

**Conclusão do livro:** *depende*. Depende de qual característica pesa mais naquele contexto, por exemplo extensibilidade ou segurança. Este é o método que o livro inteiro usa: **listar os benefícios e também os custos**, e só então decidir pelo contexto de negócio.

### 5. Business drivers (p. 33)

Pensar como arquiteto também é **traduzir objetivos de negócio em características arquiteturais**. A seção é só uma ponte para os caps. 4 a 7, que tratam disso em detalhe.

### 6. Continuar programando sem virar gargalo (p. 33–35)

O livro defende que todo arquiteto **deve programar**. O risco é a **Bottleneck Trap**: o arquiteto assume código do caminho crítico (o framework, as partes difíceis), não tem tempo de entregar, e o time fica travado esperando.

**Como evitar:** delegar o caminho crítico ao time e pegar uma funcionalidade de negócio pequena, uma a três iterações à frente.

**Formas de manter a profundidade técnica:**

- **POCs frequentes**, com qualidade de produção, porque o "código descartável" costuma virar referência para o time.
- **Atacar dívida técnica**, que é baixa prioridade e não trava a iteração se atrasar.
- **Corrigir bugs**, o que também revela fraquezas da arquitetura.
- **Automatizar** tarefas repetitivas do time, como validadores e **fitness functions** (cap. 6).
- **Fazer code review**, que garante conformidade e abre oportunidades de mentoria.

---

## Trade-offs, limites e pontos datados

- **A tabela do leilão envelheceu em parte.** O livro trata "tópico vs. fila" como binário e diz que tópicos não permitem monitorar nem escalar por consumidor. Hoje os brokers mais usados resolvem isso com um **meio-termo**: **SNS → SQS** (fan-out) na AWS e **topic + subscriptions** no Azure Service Bus. Nos dois, cada assinatura se comporta como uma fila própria, que pode ser monitorada e escalada à parte, com filtro e permissão por assinatura. No Kafka, o *consumer lag* por grupo cumpre o papel de "tamanho da fila". O próprio livro admite que o trade-off "é específico da tecnologia", ao citar AMQP. **A lição continua valendo, mas os detalhes da tabela dependem do broker.** É um ótimo exemplo da 3ª lei: a resposta fica no espectro, não em A ou B.
- **"Não dá para perguntar a um LLM" é meia verdade.** Um LLM não sabe o *seu* contexto (orçamento, time, cultura), mas é útil para **levantar trade-offs que você não considerou**. O próprio livro discute isso no cap. 21. O julgamento final continua sendo seu.
- **Amplitude sem profundidade nenhuma vira superficialidade.** O livro pede para manter *alguma* expertise, mas não diz quanto. Um modelo prático é o profissional em "T" ou em "π": uma ou duas áreas fundas (no seu caso, .NET e sistemas distribuídos) e muita largura em volta.
- **Os critérios de arquitetura vs. design são subjetivos**, como o próprio livro admite. Eles servem para a conversa, não como regra.

---

## No mundo real (sua stack)

- **Leilão em AWS:** um tópico SNS com uma fila SQS por consumidor dá a extensibilidade do tópico com o isolamento das filas. Com **KEDA** no Kubernetes você escala cada consumidor pelo tamanho da *sua* fila, que é justamente o ponto fraco do tópico puro na tabela do livro.
- **Em .NET com MassTransit (ou NServiceBus):** a diferença aparece na API. `Publish` é evento para quem quiser ouvir (tópico), e `Send` é comando para um destinatário (fila). Escolher entre os dois é fazer a análise do leilão em miniatura.
- **Arquitetura vs. design no seu dia a dia:** "cada microsserviço tem o próprio banco" fica perto do lado da arquitetura (estratégico, caro de mudar, trade-offs grandes). "Usar Dapper ou EF Core neste serviço" fica perto do design, *salvo* se houver um requisito de performance que force a escolha para o sistema todo.
- **Seu radar pessoal agora:** Go provavelmente está em *Trial*. Assuntos como modular monolith, EDA, KEDA ou OpenTelemetry podem entrar em *Assess* ou *Trial* conforme você avança no livro. Se quiser, dá para montar o radar no Notion, junto do seu roadmap de estudos.
- **Bottleneck Trap em times .NET:** é o arquiteto que escreve sozinho o "Core/Shared" (base repositories, pipeline do MediatR, wrappers de mensageria) e vira dono exclusivo dele. É melhor delegar e revisar.

---

## Roteiro de leitura do original

| Páginas | O que ler com atenção | Ritmo |
|---|---|---|
| **17–20** | Os três critérios de arquitetura vs. design | Normal |
| **20–24** | A pirâmide do conhecimento e o Frozen Caveman | Normal, as figuras ajudam |
| **24–29** | Regra dos 20 minutos e radar | **Rápido.** O relatório cobre bem |
| **30–33** | O exemplo do leilão (tópico vs. filas) | **Devagar.** É o modelo de análise de trade-off do livro inteiro |
| **33–35** | Bottleneck Trap e formas de manter a profundidade técnica | Normal |

---

## Perguntas de fixação

1. Classifique no espectro arquitetura ↔ design, usando os **três critérios** do livro: **(a)** migrar o banco de SQL Server para PostgreSQL; **(b)** adotar o padrão Result em vez de exceções num serviço; **(c)** definir que todos os serviços se comunicam por eventos.
2. No exemplo do leilão, que **característica de negócio** faria você escolher **filas** mesmo perdendo extensibilidade? E como o **SNS → SQS** muda essa análise?
3. Qual é a diferença entre **amplitude** e **expertise vencida**? Dê um exemplo de algo da sua carreira que poderia virar um Frozen Caveman.

---

> **Próximo na ordem sugerida:** cap. 4 — *Architectural Characteristics Defined* (🔴). O cap. 3 (Modularity) fica para depois do cap. 7, como relatório.
