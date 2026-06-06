import { EscrowList } from "../components/EscrowList";

export default function Home() {
  return (
    <main className="shell">
      <section className="toolbar">
        <h1>Escrow App</h1>
        <button type="button">Connect Wallet</button>
      </section>
      <EscrowList />
    </main>
  );
}
