import csv
import matplotlib.pyplot as plt
import numpy as np

CAMINHO_DADOS = "tempo_salvo.txt"
SAIDA_IMAGEM = "grafico_geracao_chaves.png"

dados_por_tamanho = {}

with open(CAMINHO_DADOS, mode="r", encoding="utf-8") as arquivo:
    leitor = csv.DictReader(arquivo)
    for linha in leitor:
        tamanho = int(linha["tamanho"])
        tempo = float(linha["real_seconds"])
        dados_por_tamanho.setdefault(tamanho, []).append(tempo)

tamanhos = np.array(sorted(dados_por_tamanho.keys()), dtype=int)
medias = np.array([np.mean(dados_por_tamanho[t]) for t in tamanhos])
minimos = np.array([np.min(dados_por_tamanho[t]) for t in tamanhos])
maximos = np.array([np.max(dados_por_tamanho[t]) for t in tamanhos])

plt.figure(figsize=(11, 6))

# Linha vertical ligando o mínimo ao máximo de cada tamanho
plt.vlines(tamanhos, minimos, maximos, color="gray", linestyle="--", alpha=0.6)

# Curva da média e pontos de mínimo e máximo
plt.plot(tamanhos, medias, marker="o", linewidth=2, color="tab:blue", label="Média (10 execuções)")
plt.scatter(tamanhos, maximos, marker="d", s=70, color="tab:orange", zorder=5, label="Máximo")
plt.scatter(tamanhos, minimos, marker="+", s=70, color="tab:orange", zorder=5, label="Mínimo")

plt.xticks(tamanhos, [str(t) for t in tamanhos], rotation=45)

plt.title("Tempo de Execução — Geração de Chaves RSA por Tamanho (bits)")
plt.xlabel("Tamanho em bits")
plt.ylabel("Tempo real (segundos)")
plt.grid(True, linestyle="--", alpha=0.4)
plt.legend()

plt.tight_layout()
plt.savefig(SAIDA_IMAGEM, dpi=300)
plt.show()