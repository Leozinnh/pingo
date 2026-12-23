# Pingo

Mascote e assistente pessoal de desktop para Windows.

- Arquitetura, decisões e fases: [docs/arquitetura.md](docs/arquitetura.md)
- Fase atual: **2, mascote na tela**

## Onde ficam os dados

**Tudo é salvo no armazenamento do próprio computador.** Agenda, tarefas, lista de compras, lista de desejos e
notas funcionam sem internet, sem conta e sem servidor.

| Dado | Onde fica | Situação |
|---|---|---|
| Ajustes (tamanho, onde ele fica) | `%APPDATA%\br.pingo.desktop\ajustes.json` | Pronto |
| Agenda, tarefas, compras, desejos e notas | `%APPDATA%\br.pingo.desktop\pingo.db` (banco SQLite) | Fase 3 |

Mais adiante, um **servidor próprio** vai compartilhar esses dados entre o PC pessoal e o da empresa (fase 6).
Mesmo com ele, cada computador guarda a sua cópia: sem internet o Pingo continua funcionando e, quando a conexão
volta, os dois se atualizam. Até lá, cada computador tem os seus próprios dados.

## Rodar o Pingo

Gerar o programa (a primeira vez leva alguns minutos):

```powershell
npm --prefix D:\pingo\apps\desktop run build
```

Abrir:

```powershell
D:\pingo\apps\desktop\src-tauri\target\release\pingo.exe
```

Clique no ícone dele ao lado do relógio (na setinha), ou com o botão direito no próprio Pingo, para:

- passear pela tela, ficar parado ou ficar no cantinho
- mudar o tamanho: pequeno, médio, grande ou muito grande
- esconder, mostrar ou fechar

| Para | Comando |
|---|---|
| Testar o comportamento | `npm --prefix D:\pingo\apps\desktop run test` |
| Medir CPU, memória e fluidez com o Pingo aberto (55 s) | `python D:\pingo\apps\desktop\scripts\medir.py` |

## Ver o personagem

```powershell
npm --prefix D:\pingo\tools\estudio run dev
```

Abra o endereço que aparecer (normalmente http://localhost:5180).

## Mudar o personagem

| Quero mudar | Arquivo em `tools/estudio/src` |
|---|---|
| Formas, cores, óculos, roupa | `modelo.ts` |
| Movimentos, duração, quadros por segundo | `animacoes.ts` |
| Luz, câmera, tamanho | `cena.ts` |

A parte 3D da página muda na hora. Para refazer os sprites (cerca de 10 s):

```powershell
npm --prefix D:\pingo\tools\estudio run sprites
```
