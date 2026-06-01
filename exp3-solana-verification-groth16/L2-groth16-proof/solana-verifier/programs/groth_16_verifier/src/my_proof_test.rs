use super::*;
use anchor_lang::solana_program::hash::hashv;
use std::fs;

// EDIT: path to your three files
const DIR: &str = "/Users/bristinborah/tuniq-experiments/exp3-solana-verification=groth16";

const PREDICATE_IMG_ID: [u32; 8] = [
    3279451758, 1279677287, 3588221361, 1633443370, 2197413743, 4278501879, 3291965369, 2507154299,
];

#[test]
fn verify_my_confidential_predicate_proof() {
    let seal = fs::read(format!("{DIR}/proof_seal.bin")).expect("read proof_seal.bin");
    let journal = fs::read(format!("{DIR}/journal.bin")).expect("read journal.bin");
    assert_eq!(seal.len(), 256, "seal must be 256 bytes");

    let mut image_id = [0u8; 32];
    for (i, &val) in PREDICATE_IMG_ID.iter().enumerate() {
        image_id[i * 4..(i + 1) * 4].copy_from_slice(&val.to_le_bytes());
    }

    let journal_digest: [u8; 32] = hashv(&[journal.as_slice()]).to_bytes();
    let claim_digest = hash_claim(&image_id, &journal_digest);
    let public_inputs = public_inputs(claim_digest).expect("public inputs");

    let mut proof = Proof {
        pi_a: seal[0..64].try_into().unwrap(),
        pi_b: seal[64..192].try_into().unwrap(),
        pi_c: seal[192..256].try_into().unwrap(),
    };
    proof.pi_a = negate_g1(&proof.pi_a);

    let res = verify_groth16(&proof, &public_inputs);
    assert!(res.is_ok(), "MY proof failed to verify: {res:?}");

    println!("MY confidential predicate proof verified successfully.");
    println!("journal bytes: {journal:?}");
    let eligible = journal[0] != 0;
    let mut thr = [0u8; 8];
    thr.copy_from_slice(&journal[1..9]);
    println!(
        "decoded: eligible={eligible}, threshold={}",
        u64::from_le_bytes(thr)
    );
}
