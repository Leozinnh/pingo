// Que tecla apertar para cada letra. A biblioteca do Digispark só conhece o teclado americano,
// e no brasileiro o ":" fica em outro lugar.
#pragma once

#include <stdint.h>

#define COM_SHIFT 0x80

// Número da tecla na tabela do USB, somado a COM_SHIFT se precisar. 0 se não souber digitar.
static uint8_t tecla(char letra) {
  if (letra >= 'a' && letra <= 'z') return 4 + (letra - 'a');
  if (letra >= 'A' && letra <= 'Z') return (4 + (letra - 'A')) | COM_SHIFT;
  if (letra >= '1' && letra <= '9') return 30 + (letra - '1');
  switch (letra) {
    case '0': return 39;
    case ' ': return 44;
    case '-': return 45;
    case '.': return 55;
    case '(': return 38 | COM_SHIFT;
    case ')': return 39 | COM_SHIFT;
    // A do teclado numérico, que é igual em todos os países.
    case '/': return 84;
#ifdef TECLADO_AMERICANO
    case ':': return 51 | COM_SHIFT;
#else
    case ':': return 56 | COM_SHIFT;
#endif
  }
  return 0;
}
