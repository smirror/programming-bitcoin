//! Chapter 6's educational Script evaluator, not a consensus validator.
//! It deliberately supports the book's OP_MUL and accepts a precomputed signature hash.
use crate::ecc::{S256Point, Signature, verify};
use crate::helper::{hash160, hash256};
use bitcoin::consensus::encode;
use bitcoin::hashes::{Hash, ripemd160, sha1, sha256};
use bitcoin::opcodes::all::*;
use bitcoin::script::{Instruction, read_scriptbool, read_scriptint_non_minimal, write_scriptint};
use bitcoin::{Opcode, Sequence, absolute, relative};

pub use bitcoin::{Script, ScriptBuf};

/// Parse a CompactSize-prefixed script, rejecting truncated push instructions.
pub fn parse(bytes: &[u8]) -> Result<ScriptBuf, encode::Error> {
    let script: ScriptBuf = encode::deserialize(bytes)?;
    if script.instructions().any(|op| op.is_err()) {
        return Err(encode::Error::ParseFailed("invalid script instruction"));
    }
    Ok(script)
}

pub fn serialize(script: &Script) -> Vec<u8> {
    encode::serialize(script)
}

#[derive(Clone, Copy)]
pub struct LockContext {
    pub version: i32,
    pub lock_time: absolute::LockTime,
    pub sequence: Sequence,
}

impl LockContext {
    fn permits(self, op: Opcode, bytes: &[u8]) -> bool {
        // Timelocks allow a fifth byte for the sign of an unsigned 32-bit value.
        if bytes.len() > 5
            || bytes.last().is_some_and(|b| b & 0x80 != 0)
            || bytes.get(4).is_some_and(|b| *b != 0)
        {
            return false;
        }
        let mut value = [0; 4];
        let n = bytes.len().min(4);
        value[..n].copy_from_slice(&bytes[..n]);
        let value = u32::from_le_bytes(value);
        if op == OP_CLTV {
            self.sequence.enables_absolute_lock_time()
                && absolute::LockTime::from_consensus(value).is_implied_by(self.lock_time)
        } else {
            match relative::LockTime::from_consensus(value) {
                Ok(lock) => self.version >= 2 && lock.is_implied_by_sequence(self.sequence),
                Err(_) => true, // The disable flag makes OP_CSV a no-op.
            }
        }
    }
}

pub fn evaluate(script_sig: &Script, script_pubkey: &Script, digest: [u8; 32]) -> bool {
    evaluate_with_context(script_sig, script_pubkey, digest, None)
}

pub fn evaluate_with_context(
    script_sig: &Script,
    script_pubkey: &Script,
    digest: [u8; 32],
    locks: Option<LockContext>,
) -> bool {
    let mut stack = Stack::default();
    for script in [script_sig, script_pubkey] {
        if stack.run(script, digest, locks).is_none() {
            return false;
        }
    }
    stack.0.last().is_some_and(|item| read_scriptbool(item))
}

#[derive(Default)]
struct Stack(Vec<Vec<u8>>);

impl Stack {
    fn push_num(&mut self, num: i64) {
        let mut buf = [0; 8];
        let size = write_scriptint(&mut buf, num);
        self.0.push(buf[..size].to_vec());
    }

    fn pop_num(&mut self) -> Option<i64> {
        read_scriptint_non_minimal(&self.0.pop()?).ok()
    }

    fn pop_bool(&mut self) -> Option<bool> {
        Some(read_scriptbool(&self.0.pop()?))
    }

    fn run(&mut self, script: &Script, digest: [u8; 32], locks: Option<LockContext>) -> Option<()> {
        if script.len() > 10_000 {
            return None;
        }
        let mut alt = Vec::new();
        let mut branches = Vec::new();
        let mut active = true;
        for instruction in script.instructions() {
            let instruction = instruction.ok()?;
            match instruction {
                Instruction::Op(op @ (OP_IF | OP_NOTIF)) => {
                    branches.push(active);
                    active = active && (self.pop_bool()? != (op == OP_NOTIF));
                }
                Instruction::Op(OP_ELSE) => active = *branches.last()? && !active,
                Instruction::Op(OP_ENDIF) => active = branches.pop()?,
                _ if !active => continue,
                Instruction::PushBytes(bytes) => {
                    if bytes.len() > 520 {
                        return None;
                    }
                    self.0.push(bytes.as_bytes().to_vec());
                }
                Instruction::Op(op) => {
                    if let Some(n) = instruction.script_num() {
                        self.push_num(n);
                    } else {
                        self.execute(op, &mut alt, digest, locks)?;
                    }
                }
            }
            if self.0.len() + alt.len() > 1000 {
                return None;
            }
        }
        branches.is_empty().then_some(())
    }

    fn execute(
        &mut self,
        op: Opcode,
        alt: &mut Vec<Vec<u8>>,
        digest: [u8; 32],
        locks: Option<LockContext>,
    ) -> Option<()> {
        let len = self.0.len();
        match op {
            OP_NOP | OP_NOP1 | OP_NOP4 | OP_NOP5 | OP_NOP6 | OP_NOP7 | OP_NOP8 | OP_NOP9
            | OP_NOP10 => (),
            OP_VERIFY => self.pop_bool()?.then_some(())?,
            OP_TOALTSTACK => alt.push(self.0.pop()?),
            OP_FROMALTSTACK => self.0.push(alt.pop()?),
            OP_DROP | OP_2DROP => {
                self.0
                    .truncate(len.checked_sub(if op == OP_DROP { 1 } else { 2 })?)
            }
            OP_DUP | OP_2DUP | OP_3DUP | OP_OVER | OP_2OVER => {
                let (depth, count) = match op {
                    OP_DUP => (1, 1),
                    OP_2DUP => (2, 2),
                    OP_3DUP => (3, 3),
                    OP_OVER => (2, 1),
                    _ => (4, 2),
                };
                let start = len.checked_sub(depth)?;
                self.0.extend_from_within(start..start + count);
            }
            OP_ROT | OP_2ROT | OP_SWAP | OP_2SWAP => {
                let (depth, offset) = match op {
                    OP_ROT => (3, 1),
                    OP_2ROT => (6, 2),
                    OP_SWAP => (2, 1),
                    _ => (4, 2),
                };
                self.0[len.checked_sub(depth)?..].rotate_left(offset);
            }
            OP_IFDUP => {
                let top = self.0.last()?;
                if read_scriptbool(top) {
                    self.0.push(top.clone());
                }
            }
            OP_DEPTH => self.push_num(len as i64),
            OP_NIP => {
                self.0.remove(len.checked_sub(2)?);
            }
            OP_PICK | OP_ROLL => {
                let depth = usize::try_from(self.pop_num()?).ok()?;
                let index = len.checked_sub(2)?.checked_sub(depth)?;
                let item = if op == OP_PICK {
                    self.0[index].clone()
                } else {
                    self.0.remove(index)
                };
                self.0.push(item);
            }
            OP_TUCK => self.0.insert(len.checked_sub(2)?, self.0.last()?.clone()),
            OP_SIZE => self.push_num(self.0.last()?.len() as i64),
            OP_EQUAL | OP_EQUALVERIFY => {
                let equal = self.0.pop()? == self.0.pop()?;
                if op == OP_EQUALVERIFY {
                    equal.then_some(())?;
                } else {
                    self.push_num(equal as i64);
                }
            }
            OP_RIPEMD160 | OP_SHA1 | OP_SHA256 | OP_HASH160 | OP_HASH256 => {
                let item = self.0.pop()?;
                self.0.push(match op {
                    OP_RIPEMD160 => ripemd160::Hash::hash(&item).to_byte_array().to_vec(),
                    OP_SHA1 => sha1::Hash::hash(&item).to_byte_array().to_vec(),
                    OP_SHA256 => sha256::Hash::hash(&item).to_byte_array().to_vec(),
                    OP_HASH160 => hash160(&item).to_vec(),
                    _ => hash256(&item).to_vec(),
                });
            }
            OP_CHECKSIG | OP_CHECKSIGVERIFY => {
                let point = S256Point::from_slice(&self.0.pop()?).ok()?;
                let mut der = self.0.pop()?;
                der.pop()?; // sighash type; the caller provides the corresponding digest
                let valid = verify(&point, digest, Signature::from_der(&der).ok()?);
                if op == OP_CHECKSIGVERIFY {
                    valid.then_some(())?;
                } else {
                    self.push_num(valid as i64);
                }
            }
            OP_CLTV | OP_CSV => locks?.permits(op, self.0.last()?).then_some(())?,
            _ => self.arithmetic(op)?,
        }
        Some(())
    }

    fn arithmetic(&mut self, op: Opcode) -> Option<()> {
        let b = self.pop_num()?;
        let result = match op {
            OP_1ADD => b + 1,
            OP_1SUB => b - 1,
            OP_NEGATE => -b,
            OP_ABS => b.abs(),
            OP_NOT => (b == 0) as i64,
            OP_0NOTEQUAL => (b != 0) as i64,
            OP_WITHIN => {
                let min = self.pop_num()?;
                (min..b).contains(&self.pop_num()?) as i64
            }
            _ => {
                let a = self.pop_num()?;
                match op {
                    OP_ADD => a + b,
                    OP_SUB => a - b,
                    OP_MUL => a * b,
                    OP_BOOLAND => (a != 0 && b != 0) as i64,
                    OP_BOOLOR => (a != 0 || b != 0) as i64,
                    OP_NUMEQUAL => (a == b) as i64,
                    OP_NUMEQUALVERIFY => return (a == b).then_some(()),
                    OP_NUMNOTEQUAL => (a != b) as i64,
                    OP_LESSTHAN => (a < b) as i64,
                    OP_GREATERTHAN => (a > b) as i64,
                    OP_LESSTHANOREQUAL => (a <= b) as i64,
                    OP_GREATERTHANOREQUAL => (a >= b) as i64,
                    OP_MIN => a.min(b),
                    OP_MAX => a.max(b),
                    _ => return None,
                }
            }
        };
        self.push_num(result);
        Some(())
    }
}
