// Um servidor inteiro na memória, para os testes.

import { type Armario, Caixa } from '../src/caixa.ts';
import type { Servidor } from '../src/rotas.ts';

class Gaveta implements Armario {
  private readonly dentro = new Map<string, string>();
  async get<T>(nome: string): Promise<T | undefined> {
    const texto = this.dentro.get(nome);
    return texto === undefined ? undefined : (JSON.parse(texto) as T);
  }
  async put(nome: string, valor: unknown): Promise<void> {
    this.dentro.set(nome, JSON.stringify(valor));
  }
  async deleteAll(): Promise<void> {
    this.dentro.clear();
  }
}

export function naMemoria(senha: string | undefined, agora: () => number = Date.now): Servidor & { gavetas: Map<string, Gaveta> } {
  const gavetas = new Map<string, Gaveta>();
  const caixa = (id: string) => {
    let gaveta = gavetas.get(id);
    if (!gaveta) gavetas.set(id, (gaveta = new Gaveta()));
    return new Caixa(gaveta, agora);
  };
  return { caixa, senha, gavetas };
}
