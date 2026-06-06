import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";

describe("escrow", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  it("creates the test harness", async () => {
    const provider = anchor.getProvider();
    if (!provider.publicKey) {
      throw new Error("missing provider public key");
    }
  });
});
