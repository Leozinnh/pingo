// Digispark (ATtiny85) que instala a última versão do Pingo.
//
// Ao ser conectado, ele abre o "Executar" do Windows e digita um comando que baixa e roda o
// `instalar.ps1` desta pasta. O PowerShell abre OCULTO (powershell -w hidden), então nenhuma
// janela preta aparece. Como plugar a placa já é a confirmação, o script instala sozinho e
// calado: o próprio Pingo abrindo é o aviso de "pronto", e um erro vira só uma caixinha do
// Windows. Como gravar: veja o README desta pasta.

// Computador com teclado americano? Tire as barras da linha abaixo.
// #define TECLADO_AMERICANO

#include "DigiKeyboard.h"
#include "teclas.h"

// O LED fica no pino 1 na maioria das placas, e no 0 nas mais antigas.
#define LED 1

// O -w hidden abre o PowerShell sem janela; o script percebe que a janela está oculta e instala
// em silêncio. Só usa letras, dígitos e os sinais que o teclas.h sabe digitar (sem $ ; =).
const char COMANDO[] PROGMEM =
  "powershell -w hidden -nop iex(irm https://raw.githubusercontent.com/Leozinnh/pingo/main/tools/digispark/instalar.ps1)";

void digitar(const char *texto) {
  for (char letra; (letra = pgm_read_byte(texto)); texto++) {
    uint8_t qual = tecla(letra);
    DigiKeyboard.sendKeyStroke(qual & ~COM_SHIFT, qual & COM_SHIFT ? MOD_SHIFT_LEFT : 0);
    DigiKeyboard.delay(8);
  }
}

void setup() {
  pinMode(LED, OUTPUT);
  // Luz acesa e FIXA enquanto trabalha: "espere, ainda estou digitando. Não tire a placa".
  digitalWrite(LED, HIGH);
  // Na primeira vez o Windows demora um pouco para reconhecer o teclado novo.
  DigiKeyboard.delay(3000);
  DigiKeyboard.sendKeyStroke(0);
  DigiKeyboard.sendKeyStroke(KEY_R, MOD_GUI_LEFT);
  DigiKeyboard.delay(1200);
  digitar(COMANDO);
  DigiKeyboard.delay(300);
  DigiKeyboard.sendKeyStroke(KEY_ENTER);
}

// Já digitou e apertou Enter. A partir daqui a luz PISCA sem parar: "pronto, pode tirar a placa".
// A instalação segue sozinha no computador; o Pingo abrindo na tela é o aviso de que terminou.
void loop() {
  digitalWrite(LED, HIGH);
  DigiKeyboard.delay(300);
  digitalWrite(LED, LOW);
  DigiKeyboard.delay(300);
}
