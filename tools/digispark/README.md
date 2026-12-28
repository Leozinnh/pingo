# Instalar o Pingo com um Digispark

Um [Digispark](https://github.com/digistump/DigistumpArduino) (a plaquinha USB com ATtiny85) se passa por teclado. Ao ser
conectado, ele abre o Executar do Windows e digita um comando que baixa e instala a **última versão** do Pingo publicada
no GitHub. A placa guarda só o comando, então não precisa ser gravada de novo a cada versão.

O PowerShell abre **oculto** (`powershell -w hidden`), então **nenhuma janela preta aparece**. Plugar a placa já é a
confirmação, então pelo Digispark a instalação é **silenciosa e sem perguntas**: ele instala sozinho e o próprio Pingo
abrindo na tela é o aviso de que terminou. Se der errado (sem internet, por exemplo), o script grava um registro em
`%TEMP%\pingo-instalar.log` e mostra uma caixinha do Windows dizendo onde baixar à mão — nunca uma janela preta. O Pingo
começa assim:

| Ajuste | Como fica |
|---|---|
| Tamanho | mini |
| "Ei Pingo" (microfone) | ligado; ele baixa sozinho os 190 MB do reconhecedor de fala |
| Brincadeiras | ligadas |
| Bagunça quando você sai | ligada |
| Avisar que o build ou o teste terminou | ligado |
| Lembrar do commit e do push | ligado |
| Alerta de senha ou chave em um commit | ligado |
| Pânico com deploy na sexta-feira | ligado, claro |
| Surtos em tela cheia (force push, conflito, erro repetido…) | ligados |

Três novidades dependem de algo seu e não fazem nada até lá. Ponha no painel do Pingo (Ctrl+Alt+P):

| Função | O que ela pede |
|---|---|
| Vigia do GitHub | um token só de leitura, na aba **Dev** |
| Visita do Pingo de um amigo | um convite, na aba **Dev** |
| Explicar o erro que você copiou | uma chave da DeepSeek, em **Conversar com a IA…**, nos ajustes do menu |

A placa nunca leva senhas, tokens nem chaves: cada pessoa põe os seus depois. Veja
[tudo o que ele faz para quem programa](../../README.md#para-quem-programa).

O resto fica no padrão, e quem já tem o Pingo mantém as listas e os outros ajustes. Quem instala pelo site continua
começando com o microfone desligado.

## Gravar a placa

Só na primeira vez:

1. No [Arduino IDE](https://www.arduino.cc/en/software), abra **Arquivo > Preferências** e cole em **URLs adicionais para
   gerenciadores de placas**:

   ```text
   https://raw.githubusercontent.com/digistump/arduino-boards-index/master/package_digistump_index.json
   ```

2. Em **Ferramentas > Placa > Gerenciador de placas**, procure **Digistump AVR Boards** e instale.
3. Baixe os [drivers](https://github.com/digistump/DigistumpArduino/releases/download/1.6.7/Digistump.Drivers.zip), extraia
   e abra o instalador que vem dentro (`Install Drivers`).

Depois:

1. Abra o [`instalar-pingo.ino`](instalar-pingo/instalar-pingo.ino) e escolha a placa **Digispark (Default - 16.5mhz)**.
2. Com o Digispark **fora** do computador, clique em **Enviar**. Conecte só quando aparecer `Plug in device now`.
3. Quando terminar, tire a placa: em alguns segundos ela começa a digitar neste computador também.

O programa vem pronto para o teclado brasileiro (ABNT2). Para o americano, tire as barras da linha
`// #define TECLADO_AMERICANO`.

## Usar

1. Deixe o Caps Lock desligado, conecte a placa e não mexa no teclado por uns 10 segundos. Enquanto a
   **luz fica acesa e fixa**, ela está digitando: é só esperar, não tire a placa.
2. Quando a **luz começar a piscar**, a placa já terminou e **pode ser tirada** — mesmo que o Pingo
   ainda esteja baixando. Conectada de novo, ela digita tudo outra vez.
3. A instalação segue sozinha, sem janela nenhuma. Quando o Pingo aparecer na tela, acabou de vez.

Use só em computadores seus ou com a permissão do dono, principalmente os da empresa.

### Na mão, sem a placa

O mesmo script funciona colado num PowerShell. Como aí a janela está visível, ele mostra tudo o que vai fazer e
espera um **Enter** antes de instalar:

```powershell
iex (irm https://raw.githubusercontent.com/Leozinnh/pingo/main/tools/digispark/instalar.ps1)
```

## Se não funcionar

| O que aparece | O que fazer |
|---|---|
| O comando sai com letras trocadas | Confira o Caps Lock e o tipo de teclado |
| Nada é digitado na primeira vez | O Windows ainda estava reconhecendo a placa; tire e conecte de novo |
| "404" ou "Não Localizado" | Ainda não há versão publicada em [Releases](https://github.com/Leozinnh/pingo/releases) |
| O antivírus ou a empresa bloqueia | Instale pelo [caminho normal](../../README.md#instalar) |
