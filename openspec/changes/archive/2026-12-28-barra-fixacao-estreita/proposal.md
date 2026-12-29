# barra-fixacao-estreita
Trilha: Curta (subiu de Direta pelo tamanho: mais de 250 linhas, a maioria em testes)
Orquestrador: claude (o Lucas pediu) · Revisor: codex
## Contrato
Problema: na Fixação, com a janela em 960x640, o painel do PDF tem cerca de 298 px e a barra pede cerca de 480. Os controles ficam uns sobre os outros.
Cenários:
1. WHEN a Fixação abre em qualquer janela a partir de 960x640 THEN os controles da barra do PDF ficam dentro dela, em ordem e sem sobreposição, também em livros com mais de mil páginas.
2. WHEN o usuário clica em cada controle em 960x640 THEN a ação daquele controle acontece.
3. WHEN o texto não cabe THEN "Modo foco PDF" vira só ícone e, no menor nível, a porcentagem do zoom some.
4. WHEN a janela é 1440x900 THEN a tela fica idêntica à aprovada.
Fora de escopo: a barra do Estúdio, a largura do painel, a nitidez no ajuste à largura.
Risco e como desfazer: `git revert` basta.
Dependências novas: nenhuma
Migração: nenhuma
Aprovação: pedido do Lucas ("Corrigir a barra") com autonomia ("seja autonomo") em 2026-12-28. A spec foi escrita depois do código, quando a trilha subiu.
## Notas técnicas
Três níveis com os mesmos tamanhos do Estúdio; vale o primeiro cuja largura, medida com os textos reais, cabe na barra.
Se nem o menor nível couber (interface ampliada com Ctrl+=), os botões encolhem até caber. Conferido em 800x533, que equivale a 960x640 em 120%.
Limite aceito pelo Lucas em 2026-12-28 (achado médio da R2): com 960x640 e a interface em 150%, as áreas de clique não se sobrepõem, mas os ícones sim, porque têm tamanho fixo. O Estúdio tem o mesmo problema; fica como pendência para tratar nas duas telas juntas.
