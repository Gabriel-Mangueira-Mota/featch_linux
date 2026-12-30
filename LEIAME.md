# Monitor de Desempenho e Uso do Linux (Rust)

> **Read in English:** [README.md](./README.md)

Um programa simples de terminal escrito em **Rust** para exibir em tempo real dados de desempenho e uso do Linux — parecido com um `fetch` padrão, porém mais limitado e com um código assumidamente tenebroso.

Ele roda em intervalos de **1 segundo (1 FPS)** e faz o cálculo de `CPU_usage` nesse período.

## Informações Exibidas

### Memória
- **Total**
- **Free**
- **Available**
- **Swap**
- **Swap free**

### CPU
- **Name**
- **Cores**
- **Threads**
- **GHz**
- **CPU_usage**

## Organização do Projeto

O código foi dividido por responsabilidades para facilitar a separação entre localização de arquivos, leitura, estruturas de dados, cálculos e fluxo principal:

- [`src/main.rs`](./src/main.rs) — Responsável pela lógica principal e loop de execução.
- [`src/content.rs`](./src/content.rs) — Responsável pela localização dos arquivos do Linux.
- [`src/read.rs`](./src/read.rs) — Responsável pela leitura e coleta das informações.
- [`src/memory.rs`](./src/memory.rs) — Responsável pela organização das estruturas e variáveis de memória.
- [`src/cpu.rs`](./src/cpu.rs) — Responsável pela organização das estruturas, variáveis e cálculos de `CPU_usage`.

## Como o Cálculo de `CPU_usage` Funciona (Intervalo de 1 Segundo)

No Linux, contadores acumulativos de tempo de CPU (em *jiffies* / ticks) ficam expostos em arquivos como `/proc/stat` (ex.: `user`, `nice`, `system`, `idle`, `iowait`, `irq`, `softirq`, `steal`). Como esses valores sobem continuamente desde o boot, o uso instantâneo no intervalo de 1 segundo vem da **diferença (delta) entre duas leituras**:

1. **Leitura A** (`t = 0s`): coleta o tempo ocioso (`idle + iowait`) e o tempo total (`user + nice + system + idle + iowait + irq + softirq + steal`).
2. **Aguarda 1 segundo** (ciclo de `1 FPS`).
3. **Leitura B** (`t = 1s`): coleta novamente os tempos ocioso e total.
4. **Calcula a variação** entre a Leitura B e a Leitura A:
   - $\Delta\text{total} = \text{total}_B - \text{total}_A$
   - $\Delta\text{idle} = \text{idle}_B - \text{idle}_A$
   - $\text{CPU\_usage (\%)} = \frac{\Delta\text{total} - \Delta\text{idle}}{\Delta\text{total}} \times 100$

**Exemplo prático:**
- Leitura A: `total = 100_000`, `idle = 80_000`
- *(passa 1 segundo)*
- Leitura B: `total = 101_000`, `idle = 80_250`
- $\Delta\text{total} = 101\_000 - 100\_000 = 1\_000$ unidades de tempo no intervalo
- $\Delta\text{idle} = 80\_250 - 80\_000 = 250$ unidades em idle
- $\text{Tempo ativo} = 1\_000 - 250 = 750$
- $\text{CPU\_usage} = \frac{750}{1\_000} \times 100 = 75,0\%$

## Objetivo e Uso de IA

O principal objetivo deste projeto é evoluir no **Rust** e atacar pontos em que ainda tenho dificuldade, usando o mínimo de IA possível.

Mesmo que pareça difícil para um iniciante na era atual, **100% do código foi digitado manualmente**. Uma IA simples foi usada pontualmente para traduzir, orientar ou poupar tempo consultando funcionalidades principais na documentação, e ferramentas como Gemini Search e Claude foram usadas em poucos momentos para conferir qualidade — o que ainda deixa trechos com qualidade duvidosa, e tudo bem fazer parte do aprendizado.

## Documentação Utilizada

- Documentação do sistema de arquivos `/proc` do Linux: https://docs.kernel.org/filesystems/proc.html
- Documentação oficial de Rust: https://doc.rust-lang.org/stable/

## Dificuldades

- **Organização de funções e construtores:** Estruturar cada função e construtor tomou bastante tempo, com tantos erros de compilação que quase surgiu um macro para rodar `cargo check`.
- **Integração com APIs e explicações de IA:** Integrar código com APIs costuma gerar dor de cabeça — tanto no código quanto nas tentativas de IA de explicar como montar isso.
- **Tratamento de erros, assinaturas e pesquisa:** Lidar e gerenciar erros (mesmo os esperados), escrever assinaturas de funções e pesquisar soluções para os problemas ainda são pontos difíceis.

## Próximos Passos / Futuras Implementações

Para a infelicidade de **0 pessoas** que acompanham o projeto, ainda quero:
- Melhorar a parte de **CLI**.
- Deixar o programa mais lógico, coerente e didático.
- Adicionar **tempo de uso** (*uptime*).
- Adicionar **GPU** (especificações e uso).
