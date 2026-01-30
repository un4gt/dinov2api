from base64 import b64encode

from openai import Client, OpenAI

client = OpenAI(base_url="<your_base_url>", api_key="<you_api_key>")

print(client.models.list())

with open(r"examples\example.jpeg", "rb") as f:
    image_base64 = b64encode(f.read()).decode()

res = client.embeddings.create(
    model="nv-dinov2",
    input=f"data:image/jpeg;base64,{image_base64}",
)

print(res.data[0].embedding[:30])


client.completions
