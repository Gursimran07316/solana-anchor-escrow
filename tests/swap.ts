import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Swap } from "../target/types/swap";
import { LAMPORTS_PER_SOL } from "@solana/web3.js";
import {
  TOKEN_2022_PROGRAM_ID,
  type TOKEN_PROGRAM_ID,
  getAssociatedTokenAddressSync,
} from "@solana/spl-token";
import { createAccountsMintsAndTokenAccounts } from "@solana-developers/helpers";
// Work on both Token Program and new Token Extensions Program
const TOKEN_PROGRAM: typeof TOKEN_2022_PROGRAM_ID | typeof TOKEN_PROGRAM_ID =
  TOKEN_2022_PROGRAM_ID;


describe("swap", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());
  const provider = anchor.getProvider();
  const connection = provider.connection;

  it("offer made", async () => {
    const maker = anchor.web3.Keypair.generate();
    const si = await connection.requestAirdrop(maker.publicKey, 5 * anchor.web3.LAMPORTS_PER_SOL);
await connection.confirmTransaction(si);
      const program = anchor.workspace.swap as Program<Swap>;
  const usersMintsAndTokenAccounts = await createAccountsMintsAndTokenAccounts(
  [
    [1_000_000_000, 0], // User 0 has 1_000_000_000 of token A and 0 of token B
    [0, 1_000_000_000], // User 1 has 0 of token A and 1_000_000_000 of token B
  ],
  1 * LAMPORTS_PER_SOL,
  connection,
  maker,
);
const user0 = usersMintsAndTokenAccounts.users[0];
const user1 = usersMintsAndTokenAccounts.users[1];
const minta = usersMintsAndTokenAccounts.mints[0];
const mintb = usersMintsAndTokenAccounts.mints[1];
const user0TokenAAccount = usersMintsAndTokenAccounts.tokenAccounts[0][0];
const user0TokenBAccount = usersMintsAndTokenAccounts.tokenAccounts[0][1];
const user1TokenAAccount = usersMintsAndTokenAccounts.tokenAccounts[1][0];
const user1TokenBAccount = usersMintsAndTokenAccounts.tokenAccounts[1][1];

const sig = await connection.requestAirdrop(user0.publicKey, 5 * anchor.web3.LAMPORTS_PER_SOL);
await connection.confirmTransaction(sig);
const id = new anchor.BN(1);
const idBuffer = id.toArrayLike(Buffer, "le", 8);

const [offerPda] = anchor.web3.PublicKey.findProgramAddressSync(
  [
    Buffer.from("offer"),
    user0.publicKey.toBuffer(),
    idBuffer,
  ],
  program.programId
);

const vault = getAssociatedTokenAddressSync(
       minta.publicKey,
      offerPda,
      true,
      TOKEN_PROGRAM
    );


  
   
    // Add your test here.
    const tx = await program.methods.makeOffer(new anchor.BN(1),new anchor.BN(10),new anchor.BN(20)).accounts({
      vault: vault,
      mintOffered: minta.publicKey,
      mintDesired: mintb.publicKey,
      offerer: user0.publicKey,
      offererTokenAccount: user0TokenAAccount,
      offer: offerPda[0],
      systemProgram: anchor.web3.SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM,
      associatedTokenProgram: anchor.utils.token.ASSOCIATED_PROGRAM_ID,
    }).signers([user0]).rpc();

    const offerAccount = await connection.getTokenAccountBalance(user0TokenAAccount);
    console.log("Offer account", offerAccount);
// const tx2 = await program.methods.takeOffer(new anchor.BN(1),new anchor.BN(20)).accounts({
//       vault: vault,
//       offeredMint: minta.publicKey,
//       desiredMint: mintb.publicKey,
//       maker: user0.publicKey,
//       taker: user1.publicKey,
//       takerTokenAccountOffered: user1TokenAAccount,
//       takerTokenAccountDesired: user1TokenBAccount,
//       makerTokenAccountDesired: user0TokenBAccount,
//       offer: offerPda[0],
//       systemProgram: anchor.web3.SystemProgram.programId,
//       tokenProgram: TOKEN_PROGRAM,
//       associatedTokenProgram: anchor.utils.token.ASSOCIATED_PROGRAM_ID,
//     }).signers([user1]).rpc();
//     const offerAccountd = await connection.getTokenAccountBalance(user0TokenBAccount);
//     console.log("Offer account", offerAccountd);
    const tx2 = await program.methods.refundToken(new anchor.BN(1),).accounts({
      vault: vault,
      mintOffered: minta.publicKey,
      offerer: user0.publicKey,
      offererTokenAccount: user0TokenAAccount,
      offer: offerPda[0],
      systemProgram: anchor.web3.SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM,
      associatedTokenProgram: anchor.utils.token.ASSOCIATED_PROGRAM_ID,
    }).signers([user0]).rpc();
      const offerAccountC = await connection.getTokenAccountBalance(user0TokenAAccount);
    console.log("Offer account", offerAccountC);
    console.log("Your transaction signature", tx);
  });
});
