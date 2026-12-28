# Sistema de Leitura Just-in-Time — Brief do Projeto

> Documento de contexto para o Claude Code. Descreve a ideia, o fluxo planejado e o que ainda está em aberto.

---

## 1. Objetivo

Reduzir o tempo de leitura de livros técnicos usando **mapas e relatórios de leitura por seção**, gerados por IA. A ideia é entender o essencial agora e saber exatamente onde buscar o resto depois (**aprendizado sob demanda**).

- **Meta de redução de tempo:** até ~70%, variando por tipo de livro.
- **Prioridade:** otimizar o tempo por hora de estudo. Os trade-offs de compressão são conhecidos e aceitos.
- **Lacunas:** são preenchidas sob demanda, voltando ao livro pelo índice de conceitos.

### Tipos de livro
- Engenharia de software
- Arquitetura de software
- Produto

### Contexto do usuário
Engenheiro de software (.NET/C#, microsserviços, Kubernetes, AWS/Azure), em transição para sênior, com objetivo de longo prazo de se tornar arquiteto de software. Estuda Go no momento. O Notion é o repositório do roadmap de estudos.

---

## 2. Fluxo

### Etapa 1 — Mapa do livro (antes de ler)

**Entrada:** o livro (PDF ou EPUB, fornecido pelo usuário) e o objetivo de aprendizado dele.

**Saída:**
1. **Tese central e conceitos-chave** do livro inteiro.
2. **Classificação de cada capítulo:**
   - 🔴 **Essencial:** ler no original, com o relatório como guia.
   - 🟡 **Só relatório:** as ideias importam, mas os exemplos e as repetições não.
   - ⚪ **Referência:** pular agora e voltar quando precisar.
3. **Índice de conceitos:** cada conceito aponta para capítulo e páginas. É a peça que viabiliza o aprendizado sob demanda.

### Etapa 2 — Relatórios por seção (sob demanda)

O usuário pede um capítulo ou um tema (ex.: "capítulo 5", "consistência eventual"). Cada relatório contém:

- A ideia central em poucas linhas.
- Os argumentos e conceitos principais, explicados.
- Os trade-offs, além dos limites do autor ou dos pontos datados.
- Como isso aparece no mundo real (.NET, microsserviços, K8s, AWS).
- As páginas que valem leitura completa.
- 3 perguntas de fixação.

### Etapa 3 — Fixação leve

- O usuário responde às 3 perguntas.
- Se responder bem, segue em frente.
- Se travar, o sistema aprofunda só o ponto em que ele travou.

---

## 3. Formato por tipo de livro

| | Arquitetura / Engenharia | Produto |
|---|---|---|
| **Foco** | Conceitos, trade-offs, quando usar ou não usar | Frameworks, modelos mentais, aplicação prática |
| **Compressão alvo** | ~50–60% | ~75–85% (livros de produto repetem muito a mesma ideia) |
| **Extra** | Diagramas explicados e comparação com a stack do usuário | Template prático do framework, pronto para usar |
| **Leitura do original** | Só os trechos marcados como densos | Quase nunca |

---

## 4. Regras

- **Origem dos livros:** sempre fornecidos pelo usuário.
- **Direitos autorais:** os relatórios **parafraseiam e explicam**. Não reproduzem trechos longos do livro.
- **Idioma:** relatórios em português (pt-BR). Termos técnicos podem ficar em inglês.
- **Legibilidade:** usar espaço em branco para guiar a leitura, com seções curtas e hierarquia clara. Evitar conteúdo apertado.

---

## 5. Roadmap

### Fase 1 — Piloto manual
- Escolher um livro de engenharia ou arquitetura, de preferência do roadmap de estudos.
- Gerar o mapa e os relatórios de alguns capítulos.
- Avaliar a qualidade e ajustar o formato.

### Fase 2 — Skill
Transformar o fluxo numa skill reutilizável: o usuário envia o livro e o objetivo, e a skill gera o mapa e depois os relatórios sob demanda.

### Fase 3 — Ecossistema automatizado
O usuário quer montar um ecossistema em cima do sistema, automatizando o que for necessário. As peças abaixo são **ideias candidatas**, não decisões:

- Extração e divisão do livro por capítulo (PDF/EPUB → texto estruturado).
- Persistência no Notion: uma base com uma página por livro e subpáginas por capítulo.
- Índice de conceitos pesquisável entre livros. Pode se integrar ao projeto EIP (RAG sobre conhecimento de engenharia).
- Revisão espaçada dos conceitos.
- Integração com Obsidian, que já está no plano do setup pessoal de IA.

---

## 6. Decisões em aberto

- [x] **Primeiro livro** do piloto: Fundamentals of Software Architecture, 2ª ed.
- [ ] **Onde os relatórios moram:** Notion, documentos ou Markdown/Obsidian.
- [ ] **Stack da automação:** skill do Claude Code, scripts (Go/Python) ou pipeline integrado ao EIP.
- [ ] **Formato de saída:** Markdown, página no Notion ou PDF arejado.

---

## Como começar um livro novo

Cada livro tem a sua própria sessão do Claude Code.

1. Abra uma **sessão nova** com a pasta deste projeto (`leitura-just-in-time`).
2. Anexe o PDF ou EPUB (ou informe o caminho) e cole a mensagem abaixo, preenchendo o objetivo:

   ```
   Livro novo para o projeto: <caminho do PDF/EPUB>
   Objetivo: <o que você quer aprender com este livro e por quê>
   Siga o fluxo do CLAUDE.md: copie o livro, registre o objetivo e gere o mapa.
   ```

3. A sessão copia o livro, extrai o texto, registra o objetivo e gera o mapa, que passa pelo revisor e entra no leitor.
4. Depois, peça os relatórios na mesma sessão: "capítulo 1", "capítulo 2"… ou um tema ("sagas").
5. Para ler, abra o `leitor.html`. Ele mostra todos os livros juntos, cada um com seu progresso.

**Dicas**
- Para continuar um livro depois, volte à sessão dele. Se ela não existir mais, abra uma nova e diga "continuar o livro <título>": tudo que a sessão precisa está nos arquivos.
- Se for ler pelo celular, ligue o Remote Control na sessão do livro.

---

## Páginas reais do PDF

Para ver as páginas reais dos PDFs (layout e diagramas), baixe o PDFium uma vez por cópia do repositório:

```powershell
python scripts/baixar_pdfium.py
```

Sem essa biblioteca em `assets/pdfium/`, o app mostra só o texto. A pasta `assets/pdfium/` fica fora do git.

## Estrutura da pasta

- `livros/` — PDFs/EPUBs fornecidos pelo usuário (fora do git).
- `relatorios/` — mapas e relatórios gerados, um subdiretório por livro.
- `leitor.html` — leitor dos relatórios no navegador, gerado por `python scripts/gerar_leitor.py` (fora do git).
- `leitor/template.html` — o modelo do leitor.
- `scripts/` — gerador do leitor e verificador de cópia literal.
