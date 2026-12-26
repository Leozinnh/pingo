// O servidor da visita na Cloudflare: um Worker na porta e um Durable Object para a caixa de cada pessoa.

import { DurableObject } from 'cloudflare:workers';
import { Caixa } from './caixa.ts';
import { type CaixaRemota, atender } from './rotas.ts';

interface Ambiente {
  CAIXAS: DurableObjectNamespace<CaixaDeUmaPessoa>;
  SENHA_DO_SERVIDOR?: string;
}

/** Repassa cada pedido para a `Caixa`. O erro viaja com o número dele. */
export class CaixaDeUmaPessoa extends DurableObject<Ambiente> {
  private readonly caixa = new Caixa(this.ctx.storage);

  async pedir(nome: keyof CaixaRemota, valores: unknown[]): Promise<{ certo?: unknown; numero?: number; erro?: string }> {
    try {
      const fazer = this.caixa[nome] as (...valores: unknown[]) => Promise<unknown>;
      return { certo: await fazer.apply(this.caixa, valores) };
    } catch (erro) {
      const { numero, message } = erro as { numero?: number; message: string };
      if (typeof numero !== 'number') throw erro;
      return { numero, erro: message };
    }
  }
}

function remota(ambiente: Ambiente, id: string): CaixaRemota {
  const outra = ambiente.CAIXAS.get(ambiente.CAIXAS.idFromName(id));
  return new Proxy({} as CaixaRemota, {
    get: (_, nome) => async (...valores: unknown[]) => {
      const resposta = await outra.pedir(nome as keyof CaixaRemota, valores);
      if (resposta.numero) throw Object.assign(new Error(resposta.erro), { numero: resposta.numero });
      return resposta.certo;
    },
  });
}

export default {
  fetch: (pedido: Request, ambiente: Ambiente) =>
    atender(pedido, { caixa: (id) => remota(ambiente, id), senha: ambiente.SENHA_DO_SERVIDOR }),
};
