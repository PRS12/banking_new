import { useEffect, useState } from "react";
import { Escrow, listEscrows } from "../services/api";

export function useEscrows() {
  const [escrows, setEscrows] = useState<Escrow[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    listEscrows()
      .then(setEscrows)
      .finally(() => setLoading(false));
  }, []);

  return { escrows, loading };
}
