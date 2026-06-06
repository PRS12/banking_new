import { useEscrows } from "../hooks/useEscrows";

export function EscrowList() {
  const { escrows, loading } = useEscrows();

  if (loading) {
    return <p>Loading escrows...</p>;
  }

  return (
    <section className="panel">
      <h2>Open Escrows</h2>
      {escrows.length === 0 ? (
        <p>No open escrows yet.</p>
      ) : (
        <ul>
          {escrows.map((escrow) => (
            <li key={escrow.escrow_id}>
              {escrow.mint} - {escrow.amount} - {escrow.status}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
