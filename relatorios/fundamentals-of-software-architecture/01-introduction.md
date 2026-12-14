# Cap. 1 — Introduction

> 🟡 **Só relatório** · páginas 1–13 (PDF 25–37) · leitura do relatório: ~10 min

---

## A ideia central

Arquitetura de software tem **quatro dimensões**: características, componentes lógicos, estilo e decisões. Toda arquitetura só faz sentido **dentro do contexto** em que foi criada.

O arquiteto vive de **trade-offs**. Por isso o papel dele é menos "escolher tecnologia" e mais **guiar decisões, garantir que sejam seguidas e convencer pessoas**.

---

## Os argumentos principais

### 1. Arquitetura é produto do contexto

O livro abre com um exemplo histórico. Em 2002, microsserviços seriam inviáveis, porque cada serviço exigiria licenças pagas de sistema operacional, servidor de aplicação e banco. O que tornou o estilo possível foram o open source e a revolução DevOps, não uma ideia genial.

**Lição:** antes de julgar uma arquitetura, pergunte em que realidade ela nasceu. O que era sensato numa época (compartilhar ao máximo a infraestrutura cara) pode ser um erro em outra.

### 2. A definição em quatro dimensões

Os autores definem arquitetura como uma estrutura sustentada por quatro coisas, analisadas nesta ordem:

| Dimensão | Responde | Exemplo |
|---|---|---|
| **Características arquiteturais** ("-ilities") | As *capacidades* do sistema e os critérios de sucesso | Escalabilidade, disponibilidade, segurança |
| **Componentes lógicos** | O *comportamento* do sistema: domínios, entidades, fluxos | Pedidos, Pagamento, Estoque |
| **Estilo arquitetural** | Qual o ponto de partida estrutural mais fácil para os dois itens acima | Monolito modular, event-driven, microsserviços |
| **Decisões arquiteturais** | Quais regras restringem a construção | "A camada de apresentação não acessa o banco" |

O ponto mais importante é a **ordem**. O estilo vem *depois* da análise de características e componentes, nunca antes. Escolher microsserviços primeiro e justificar depois é o erro que o livro inteiro tenta evitar.

### 3. As três leis

| Lei | Em outras palavras |
|---|---|
| **1ª:** tudo é trade-off | Se você não achou o lado ruim de uma escolha, ainda não procurou o bastante (corolário 1). |
| **Corolário 2:** trade-off não se analisa uma vez só | Não existe "padrão da empresa" que dispense reanalisar. Os autores citam times que padronizaram coreografia em todos os fluxos: funcionou em alguns e foi desastrosa em outros (veja a p. 341). |
| **2ª:** o porquê importa mais que o como | Um arquiteto experiente entende *como* um sistema funciona só de olhar. O que se perde é *por que* ele foi feito assim. O livro remete ao cap. 21 (ADRs) para registrar esse porquê. |
| **3ª:** decisões ficam num espectro | Raramente a escolha é entre A e B. Ela é *quanto* de A e *quanto* de B. (Lei nova na 2ª edição.) |

### 4. As oito expectativas do arquiteto

O cargo varia muito de empresa para empresa, então os autores definem o que se *espera* de um arquiteto, independente do título:

1. **Tomar decisões arquiteturais, guiando em vez de especificar.** Exemplo do livro: "usem um framework reativo no front" é uma decisão arquitetural, enquanto "usem React" é uma decisão técnica. A exceção é quando a tecnologia específica é necessária para garantir uma característica, como performance ou escalabilidade.
2. **Analisar a arquitetura continuamente.** A *vitalidade* da arquitetura é o quanto um desenho de três anos atrás ainda serve hoje. Sem esse acompanhamento vem a *structural decay*, quando mudanças no código corroem as características.
   - Isso inclui os ambientes de teste e release: código que muda rápido mas leva meses para chegar em produção não é ágil.
3. **Acompanhar as tendências.** As decisões do arquiteto duram anos, então ele precisa enxergar para onde a indústria vai (hoje, nuvem e IA generativa). O cap. 2 traz técnicas para isso.
4. **Garantir que as decisões sejam seguidas.** Uma decisão que ninguém verifica vira sugestão. O cap. 6 mostra como automatizar essa verificação com fitness functions.
   - Exemplo do livro: o arquiteto proíbe a camada de apresentação de acessar o banco, mas um dev de UI faz o acesso direto "por performance". A decisão existia justamente para isolar a UI de mudanças no banco, e sem verificação ela se perde.
5. **Conhecer tecnologias diversas.** Vale mais **amplitude** que profundidade: conhecer prós e contras de 10 soluções de cache é mais útil que dominar uma só.
6. **Conhecer o domínio de negócio.** Sem falar a língua do negócio, o arquiteto perde credibilidade com os stakeholders.
7. **Ter habilidades interpessoais.** Os autores dizem que liderança é *pelo menos metade* do trabalho e citam Gerald Weinberg: no fim, é sempre um problema de pessoas. Muitos arquitetos tecnicamente excelentes falham por não saber liderar, orientar ou comunicar.
8. **Entender e navegar a política da empresa.** Um dev escolhe um design pattern sem pedir licença, mas quase toda decisão de um arquiteto vai ser contestada. O cap. 25 aprofunda a negociação.
   - Exemplo do livro: isolar o banco de um CRM que vários sistemas acessavam diretamente melhora segurança, controle e evolução do schema.
   - Mas os outros times passam a pedir os dados por chamada remota, o que aumenta custo e esforço deles. Product owners e gestores reclamam do custo, e devs acham que a própria abordagem é melhor.

### 5. Por que virar arquiteto agora

Os autores argumentam que a arquitetura é um dos papéis mais difíceis de substituir por IA generativa, porque consiste em pesar trade-offs em contextos complexos e mutáveis.

### 6. O roteiro do livro (p. 13)

- **Parte I, Fundamentos:** características arquiteturais e componentes lógicos, as duas análises que vêm antes da escolha do estilo.
- **Parte II, Estilos:** o catálogo de estilos, comparados pelos mesmos critérios.
- **Parte III, Técnicas e soft skills:** os autores consideram essa a parte mais difícil para quem está chegando, porque o caminho até o cargo costuma premiar o brilho técnico, não o interpessoal.

---

## Trade-offs, limites e pontos datados

- **"Guiar, não especificar" tem um custo real.** Deixar cada time escolher a ferramenta gera heterogeneidade: mais coisas para operar, observar e manter. Empresas com engenharia de plataforma ("golden paths") costumam especificar mais. O próprio livro admite exceções, mas não discute esse custo operacional aqui.
- **A definição deixa dados e times em segundo plano.** As quatro dimensões não citam topologia de dados nem estrutura de times, que o próprio livro trata como decisivas nos capítulos de estilos (seções *Data Topologies* e *Team Topology Considerations*) e no cap. 26. Tenha isso em mente: na prática, dados e Lei de Conway pesam tanto quanto o estilo.
- **O argumento da IA é uma aposta.** "Arquitetos são difíceis de substituir" é uma opinião razoável, mas especulativa. A força do argumento está no tipo de trabalho (julgamento sob contexto), não em uma garantia.
- **As oito expectativas são amplas demais para um primeiro passo.** Ninguém cumpre todas no início. A ordem em que o livro desenvolve isso (Partes I a III) é um bom roteiro de qual habilidade construir primeiro.

---

## No mundo real (sua stack)

- **Contexto histórico:** um sistema .NET Framework de 2012, com banco SQL Server compartilhado por vários serviços, não é "arquitetura ruim". Ele refletia o custo de licença da época. O erro é *mantê-lo assim* quando o contexto mudou (2ª expectativa: vitalidade).
- **Decisão arquitetural vs. técnica:** "a comunicação entre serviços de domínios diferentes é assíncrona, via broker com entrega at-least-once" é arquitetural. "Usem Azure Service Bus" ou "usem SQS" é técnica, salvo quando um requisito (custo, compliance, nuvem já contratada) força a escolha.
- **Garantir as decisões em .NET:** bibliotecas como **NetArchTest** ou **ArchUnitNET** transformam "a camada Web não referencia a Infra" num teste que quebra o build. É exatamente a ideia de compliance que o cap. 6 aprofunda.
- **Kubernetes:** "todo serviço declara liveness/readiness probes e não monta volume persistente" é uma decisão arquitetural que você pode verificar automaticamente com políticas (OPA/Gatekeeper, Kyverno) em vez de revisão manual. "Ser stateless" de verdade, porém, depende do código, e a política só consegue barrar os sinais mais óbvios (PVC, StatefulSet).
- **O exemplo do CRM é o *database-per-service* dos microsserviços.** Isolar o banco é a decisão certa estruturalmente, mas politicamente cara: os outros times passam a depender de API ou eventos. Essa negociação é trabalho de arquiteto, não um detalhe.

---

## Páginas que valem leitura completa

Este capítulo é 🟡, então nenhuma leitura é obrigatória. Se tiver 10 minutos:

- **p. 6–7** (PDF 30–31): as três leis e o raciocínio por trás delas. São a base de tudo que vem depois e voltam no cap. 27.
- **p. 12** (PDF 36): o exemplo do CRM sobre política. É curto e mostra bem a diferença entre decisão de dev e decisão de arquiteto.

---

## Perguntas de fixação

1. Pense num sistema em que você trabalha hoje. Descreva-o nas **quatro dimensões** do livro. Qual delas você não consegue responder com clareza?
2. Seu time decide "vamos usar MediatR em todos os serviços". Isso é uma **decisão arquitetural ou técnica**? Em que situação ela passaria a ser arquitetural? Dica: o MediatR passou a ter licença comercial a partir da v13 (2025). Isso muda a sua resposta?
3. Aplicando a **2ª lei**: escolha uma decisão do sistema em que você trabalha que hoje ninguém sabe justificar. Escreva em 3 linhas o *porquê* mais provável dela e o trade-off que ela aceitou.

---

> **Próximo:** cap. 2 — *Architectural Thinking* (🔴). Leia no original as p. 17–36, com o relatório como guia.
