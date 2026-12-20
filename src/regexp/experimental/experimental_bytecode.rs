// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental-bytecode.cc, src/regexp/experimental/experimental-bytecode.h

use crate::lib::iomanip;
use crate::lib::ctype::isprint;
use crate::lib::iomanip::{print___iom_t6, setfill, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::ostream::{basic_ostream, print_i8, print_str};
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_2, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_2, BitFieldBool0U32, BitFieldLookaroundType, BitFieldU32_2_30,
};
use crate::src::base::logging::unreachable;
use crate::src::base::vector::ConstVector;
use crate::src::copies::lib::ostream::endl;
use crate::src::regexp::regexp_ast::{AssertionType, LookaroundType};

// ----------------------------------------------------------------------------
// Definition and semantics of the EXPERIMENTAL bytecode.
// Background:
// - Russ Cox's blog post series on regular expression matching, in particular
//   https://swtch.com/~rsc/regexp/regexp2.html
// - The re2 regular regexp library: https://github.com/google/re2
//
// This comment describes the bytecode used by the experimental regexp engine
// and its abstract semantics in terms of a VM.  An implementation of the
// semantics that avoids exponential runtime can be found in `NfaInterpreter`.
//
// The experimental bytecode describes a non-deterministic finite automaton. It
// runs on a multithreaded virtual machine (VM), i.e. in several threads
// concurrently.  (These "threads" don't need to be actual operating system
// threads.)  Apart from a list of threads, the VM maintains an immutable
// shared input string which threads can read from.  Each thread is given by a
// program counter (PC, index of the current instruction), a fixed number of
// registers of indices into the input string, and a monotonically increasing
// index which represents the current position within the input string.
//
// For the precise encoding of the instruction set, see the definition `struct
// Instruction` below.  Currently we support the following instructions:
// - CONSUME_RANGE: Check whether the codepoint of the current character is
//   contained in a non-empty closed interval [min, max] specified in the
//   instruction payload.  If false, advance to the next CONSUME_RANGE in the
//   current list, or abort this thread if this was the last range.  If true,
//   advance to the next instruction after the current list of ranges.
// - RANGE_COUNT: Check that the current character can be accepted by any of the
//   next n CONSUME_RANGE instructions, where n is specified in the instruction
//   payload.  Abort this thread if none of these ranges match.  Otherwise,
//   advance the input position by 1 and continue with the next instruction
//   after the n ranges.
// - ACCEPT: Stop this thread and signify the end of a match at the current
//   input position.
// - FORK: If executed by a thread t, spawn a new thread t0 whose register
//   values and input position agree with those of t, but whose PC value is set
//   to the value specified in the instruction payload.  The register values of
//   t and t0 agree directly after the FORK, but they can diverge.  Thread t
//   continues with the instruction directly after the current FORK
//   instruction.
// - JMP: Instead of incrementing the PC value after execution of this
//   instruction by 1, set PC of this thread to the value specified in the
//   instruction payload and continue there.
// - SET_REGISTER_TO_CP: Set a register specified in the payload to the current
//   position (CP) within the input, then continue with the next instruction.
// - CLEAR_REGISTER: Clear the register specified in the payload by resetting
//   it to the initial value -1.
//
// Special care must be exercised with respect to thread priority.  It is
// possible that more than one thread executes an ACCEPT statement.  The output
// of the program is given by the contents of the matching thread's registers,
// so this is ambiguous in case of multiple matches.  To resolve the ambiguity,
// every implementation of the VM  must output the match that a backtracking
// implementation would output (i.e. behave the same as Irregexp).
//
// A backtracking implementation of the VM maintains a stack of postponed
// threads.  Upon encountering a FORK statement, this VM will create a copy of
// the current thread, set the copy's PC value according to the instruction
// payload, and push it to the stack of postponed threads.  The VM will then
// continue execution of the current thread.
//
// If at some point a thread t executes a MATCH statement, the VM stops and
// outputs the registers of t.  Postponed threads are discarded.  On the other
// hand, if a thread t is aborted because some input character didn't pass a
// check, then the VM pops the topmost postponed thread and continues execution
// with this thread.  If there are no postponed threads, then the VM outputs
// failure, i.e. no matches.
//
// Equivalently, we can describe the behavior of the backtracking VM in terms
// of priority: Threads are linearly ordered by priority, and matches generated
// by threads with high priority must be preferred over matches generated by
// threads with low priority, regardless of the chronological order in which
// matches were found.  If a thread t executes a FORK statement and spawns a
// thread t0, then the priority of t0 is such that the following holds:
// * t0 < t, i.e. t0 has lower priority than t.
// * For all threads u such that u != t and u != t0, we have t0 < u iff t < u,
//   i.e. the t0 compares to other threads the same as t.
// For example, if there are currently 3 threads s, t, u such that s < t < u,
// then after t executes a fork, the thread priorities will be s < t0 < t < u.

/// Bytecode format.
/// Currently very simple fixed-size: The opcode is encoded in the first 4
/// bytes, the payload takes another 4 bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction {
    pub opcode: InstructionOpcode,
    pub payload: InstructionUnion,
}
const _: () = assert!(size_of::<InstructionUnion>() == 4);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstructionOpcode {
    ACCEPT,
    ASSERTION,
    CLEAR_REGISTER,
    CONSUME_RANGE,
    RANGE_COUNT,
    FORK,
    JMP,
    SET_REGISTER_TO_CP,
    SET_QUANTIFIER_TO_CLOCK,
    FILTER_QUANTIFIER,
    FILTER_GROUP,
    FILTER_LOOKAROUND,
    FILTER_CHILD,
    BEGIN_LOOP,
    END_LOOP,
    START_LOOKAROUND,
    END_LOOKAROUND,
    WRITE_LOOKAROUND_TABLE,
    READ_LOOKAROUND_TABLE,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uc16Range {
    /// Inclusive.
    pub min: u16,
    /// Inclusive.
    pub max: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookaroundPayload {
    pub payload: u32,
}

impl LookaroundPayload {
    #[inline]
    pub unsafe fn new(lookaround_index: u32, is_positive: bool, type_: LookaroundType) -> Self {
        Self {
            payload: BitFieldLookaroundType::update_lookaround_type(
                BitFieldBool0U32::update::<{ BitFieldBool0U32::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0>(
                    BitFieldU32_2_30::encode_u32::<{ BitFieldU32_2_30::MAX }, { BIT_FIELD_SHIFT_2 }>(lookaround_index),
                    is_positive,
                ),
                type_,
            ),
        }
    }

    #[inline]
    pub unsafe fn index(self) -> u32 {
        BitFieldU32_2_30::decode_u32_3::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(self.payload)
    }

    #[inline]
    pub unsafe fn is_positive(self) -> bool {
        BitFieldBool0U32::decode::<{ BitFieldBool0U32::MASK_BOOL }>(self.payload)
    }

    #[inline]
    pub unsafe fn type_(self) -> LookaroundType { BitFieldLookaroundType::decode_lookaround_type(self.payload) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionUnion {
    /// Payload of RANGE_COUNT
    pub num_ranges: i32,
}

impl InstructionUnion {
    /// Payload of CONSUME_RANGE:
    #[inline(always)]
    pub unsafe fn consume_range(&self) -> *mut Uc16Range { &raw const self.num_ranges as *mut Uc16Range }

    /// Payload of FORK, JMP and FILTER_CHILD, the next/forked program counter
    /// (pc):
    #[inline(always)]
    pub unsafe fn pc(&self) -> *mut i32 { &raw const self.num_ranges as *mut i32 }

    /// Payload of SET_REGISTER_TO_CP and CLEAR_REGISTER:
    #[inline(always)]
    pub unsafe fn register_index(&self) -> *mut i32 { &raw const self.num_ranges as *mut i32 }

    /// Payload of ASSERTION:
    #[inline(always)]
    pub unsafe fn assertion_type(&self) -> *mut AssertionType { &raw const self.num_ranges as *mut AssertionType }

    /// Payload of SET_QUANTIFIER_TO_CLOCK and FILTER_QUANTIFIER:
    #[inline(always)]
    pub unsafe fn quantifier_id(&self) -> *mut i32 { &raw const self.num_ranges as *mut i32 }

    /// Payload of FILTER_GROUP:
    #[inline(always)]
    pub unsafe fn group_id(&self) -> *mut i32 { &raw const self.num_ranges as *mut i32 }

    /// Payload of WRITE_LOOKAROUND_TABLE and FILTER_LOOKAROUND:
    #[inline(always)]
    pub unsafe fn lookaround_id(&self) -> *mut i32 { &raw const self.num_ranges as *mut i32 }

    /// Payload of READ_LOOKAROUND_TABLE and START_LOOKAROUND:
    #[inline(always)]
    pub unsafe fn lookaround(&self) -> *mut LookaroundPayload { &raw const self.num_ranges as *mut LookaroundPayload }
}

impl Instruction {
    #[inline]
    pub unsafe fn consume_range(min: u16, max: u16) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::CONSUME_RANGE;
        *result.payload.consume_range() = Uc16Range { min, max };
        result
    }

    #[inline]
    pub unsafe fn consume_any_char() -> Self { Self::consume_range(0, 0xFFFF) }

    #[inline]
    pub unsafe fn fail() -> Self {
        // This is encoded as the empty CONSUME_RANGE of characters 0xFFFF <= c <=
        // 0x0000.
        Self::consume_range(0xFFFF, 0)
    }

    #[inline]
    pub unsafe fn range_count(num_ranges: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::RANGE_COUNT;
        result.payload.num_ranges = num_ranges;
        result
    }

    #[inline]
    pub unsafe fn accept() -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::ACCEPT;
        result
    }

    #[inline]
    pub unsafe fn set_register_to_cp(register_index: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::SET_REGISTER_TO_CP;
        *result.payload.register_index() = register_index;
        result
    }

    #[inline]
    pub unsafe fn assertion(t: AssertionType) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::ASSERTION;
        *result.payload.assertion_type() = t;
        result
    }

    #[inline]
    pub unsafe fn clear_register(register_index: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::CLEAR_REGISTER;
        *result.payload.register_index() = register_index;
        result
    }

    #[inline]
    pub unsafe fn set_quantifier_to_clock(quantifier_id: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::SET_QUANTIFIER_TO_CLOCK;
        *result.payload.quantifier_id() = quantifier_id;
        result
    }

    #[inline]
    pub unsafe fn filter_quantifier(quantifier_id: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::FILTER_QUANTIFIER;
        *result.payload.quantifier_id() = quantifier_id;
        result
    }

    #[inline]
    pub unsafe fn filter_group(group_id: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::FILTER_GROUP;
        *result.payload.group_id() = group_id;
        result
    }

    #[inline]
    pub unsafe fn filter_lookaround(lookaround_id: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::FILTER_LOOKAROUND;
        *result.payload.lookaround_id() = lookaround_id;
        result
    }

    #[inline]
    pub unsafe fn begin_loop() -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::BEGIN_LOOP;
        result
    }

    #[inline]
    pub unsafe fn end_loop() -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::END_LOOP;
        result
    }

    #[inline]
    pub unsafe fn start_lookaround(lookaround_index: i32, is_positive: bool, type_: LookaroundType) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::START_LOOKAROUND;
        *result.payload.lookaround() = LookaroundPayload::new(lookaround_index as u32, is_positive, type_);
        result
    }

    #[inline]
    pub unsafe fn end_lookaround() -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::END_LOOKAROUND;
        result
    }

    #[inline]
    pub unsafe fn write_look_table(index: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::WRITE_LOOKAROUND_TABLE;
        *result.payload.lookaround_id() = index;
        result
    }

    #[inline]
    pub unsafe fn read_look_table(index: i32, is_positive: bool, type_: LookaroundType) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = InstructionOpcode::READ_LOOKAROUND_TABLE;
        *result.payload.lookaround() = LookaroundPayload::new(index as u32, is_positive, type_);
        result
    }

    /// Returns whether an instruction is `FILTER_GROUP`, `FILTER_QUANTIFIER` or
    /// `FILTER_CHILD`.
    #[inline]
    pub unsafe fn is_filter(instruction: Self) -> bool {
        matches!(
            instruction.opcode,
            InstructionOpcode::FILTER_GROUP | InstructionOpcode::FILTER_QUANTIFIER | InstructionOpcode::FILTER_CHILD
        )
    }
}

const _: () = assert!(size_of::<Instruction>() == 8);

pub unsafe fn print_ascii_or_hex(os: *mut basic_ostream, c: u16) -> *mut basic_ostream {
    if c < 128 && isprint(c as i32) != 0 {
        print_i8(os, c as i8);
    } else {
        basic_ostream::shl_2(
            basic_ostream::shl_i32(basic_ostream::shl_2(print_str(os, c"0x".as_ptr()), Some(hex)), c as i32),
            Some(dec),
        );
    }
    os
}

// TODO(mbid,v8:10765): This is rather wasteful.  We can fit the opcode in 2-3
// bits, so the remaining 29/30 bits can be used as payload.  Problem: The
// payload of CONSUME_RANGE consists of two 16-bit values `min` and `max`, so
// this wouldn't fit.  We could encode the payload of a CONSUME_RANGE
// instruction by the start of the interval and its length instead, and then
// only allows lengths that fit into 14/13 bits.  A longer range can then be
// encoded as a disjunction of smaller ranges.
//
// Another thought: CONSUME_RANGEs are only valid if the payloads are such that
// min <= max. Thus there are
//
//     2^16 + 2^16 - 1 + ... + 1
//   = 2^16 * (2^16 + 1) / 2
//   = 2^31 + 2^15
//
// valid payloads for a CONSUME_RANGE instruction.  If we want to fit
// instructions into 4 bytes, we would still have almost 2^31 instructions left
// over if we encode everything as tight as possible.  For example, we could
// use another 2^29 values for JMP, another 2^29 for FORK, 1 value for ACCEPT,
// and then still have almost 2^30 instructions left over for something like
// zero-width assertions and captures.

pub unsafe fn print_instruction(os: *mut basic_ostream, inst: *const Instruction) -> *mut basic_ostream {
    match (*inst).opcode {
        InstructionOpcode::CONSUME_RANGE => {
            print_str(os, c"CONSUME_RANGE [".as_ptr());
            print_ascii_or_hex(os, (*(*inst).payload.consume_range()).min);
            print_str(os, c", ".as_ptr());
            print_ascii_or_hex(os, (*(*inst).payload.consume_range()).max);
            print_str(os, c"]".as_ptr());
        }
        InstructionOpcode::RANGE_COUNT => {
            basic_ostream::shl_i32(print_str(os, c"RANGE_COUNT ".as_ptr()), (*inst).payload.num_ranges);
        }
        InstructionOpcode::ASSERTION => {
            print_str(os, c"ASSERTION ".as_ptr());
            match *(*inst).payload.assertion_type() {
                AssertionType::START_OF_INPUT => {
                    print_str(os, c"START_OF_INPUT".as_ptr());
                }
                AssertionType::END_OF_INPUT => {
                    print_str(os, c"END_OF_INPUT".as_ptr());
                }
                AssertionType::END_OF_BUFFER => {
                    // \Z requires /u, which the experimental engine doesn't accept,
                    // so this assertion type never reaches experimental bytecode.
                    unreachable!();
                }
                AssertionType::START_OF_LINE => {
                    print_str(os, c"START_OF_LINE".as_ptr());
                }
                AssertionType::END_OF_LINE => {
                    print_str(os, c"END_OF_LINE".as_ptr());
                }
                AssertionType::BOUNDARY => {
                    print_str(os, c"BOUNDARY".as_ptr());
                }
                AssertionType::NON_BOUNDARY => {
                    print_str(os, c"NON_BOUNDARY".as_ptr());
                }
            }
        }
        InstructionOpcode::FORK => {
            basic_ostream::shl_i32(print_str(os, c"FORK ".as_ptr()), *(*inst).payload.pc());
        }
        InstructionOpcode::JMP => {
            basic_ostream::shl_i32(print_str(os, c"JMP ".as_ptr()), *(*inst).payload.pc());
        }
        InstructionOpcode::ACCEPT => {
            print_str(os, c"ACCEPT".as_ptr());
        }
        InstructionOpcode::SET_REGISTER_TO_CP => {
            basic_ostream::shl_i32(print_str(os, c"SET_REGISTER_TO_CP ".as_ptr()), *(*inst).payload.register_index());
        }
        InstructionOpcode::CLEAR_REGISTER => {
            basic_ostream::shl_i32(print_str(os, c"CLEAR_REGISTER ".as_ptr()), *(*inst).payload.register_index());
        }
        InstructionOpcode::SET_QUANTIFIER_TO_CLOCK => {
            basic_ostream::shl_i32(
                print_str(os, c"SET_QUANTIFIER_TO_CLOCK ".as_ptr()),
                *(*inst).payload.quantifier_id(),
            );
        }
        InstructionOpcode::FILTER_QUANTIFIER => {
            basic_ostream::shl_i32(print_str(os, c"FILTER_QUANTIFIER ".as_ptr()), *(*inst).payload.quantifier_id());
        }
        InstructionOpcode::FILTER_GROUP => {
            basic_ostream::shl_i32(print_str(os, c"FILTER_GROUP ".as_ptr()), *(*inst).payload.group_id());
        }
        InstructionOpcode::FILTER_LOOKAROUND => {
            basic_ostream::shl_i32(print_str(os, c"FILTER_LOOKAROUND ".as_ptr()), *(*inst).payload.lookaround_id());
        }
        InstructionOpcode::FILTER_CHILD => {
            basic_ostream::shl_i32(print_str(os, c"FILTER_CHILD ".as_ptr()), *(*inst).payload.pc());
        }
        InstructionOpcode::BEGIN_LOOP => {
            print_str(os, c"BEGIN_LOOP".as_ptr());
        }
        InstructionOpcode::END_LOOP => {
            print_str(os, c"END_LOOP".as_ptr());
        }
        InstructionOpcode::START_LOOKAROUND => {
            print_lookaround_payload(print_str(os, c"START_LOOKAROUND ".as_ptr()), (*inst).payload.lookaround());
        }
        InstructionOpcode::END_LOOKAROUND => {
            print_str(os, c"END_LOOKAROUND".as_ptr());
        }
        InstructionOpcode::WRITE_LOOKAROUND_TABLE => {
            basic_ostream::shl_i32(
                print_str(os, c"WRITE_LOOKAROUND_TABLE ".as_ptr()),
                *(*inst).payload.lookaround_id(),
            );
        }
        InstructionOpcode::READ_LOOKAROUND_TABLE => {
            print_lookaround_payload(print_str(os, c"READ_LOOKAROUND_TABLE ".as_ptr()), (*inst).payload.lookaround());
        }
    }
    os
}

/// The maximum number of digits required to display a non-negative number < n
/// in base 10.
pub unsafe fn digits_required_below(n: i32) -> i32 {
    let mut result: i32 = 1;
    let mut i: i32 = 10;
    while i < n {
        result = result.wrapping_add(1);
        i = i.wrapping_mul(10);
    }
    result
}

pub unsafe fn print_instruction_vector(os: *mut basic_ostream, insts: ConstVector<Instruction>) -> *mut basic_ostream {
    let inst_num = insts.length();
    let line_digit_num = digits_required_below(inst_num);
    let mut i: i32 = 0;
    while i != inst_num {
        let inst = insts.index(i as usize);
        basic_ostream::shl(
            print_instruction(
                print_str(
                    basic_ostream::shl_i32(
                        print___iom_t6(iomanip::print_i8(os, setfill(b'0' as i8)), setw(line_digit_num)),
                        i,
                    ),
                    c": ".as_ptr(),
                ),
                inst,
            ),
            Some(endl),
        );
        i = i.wrapping_add(1);
    }
    os
}

pub unsafe fn print_lookaround_payload(
    os: *mut basic_ostream,
    payload: *const LookaroundPayload,
) -> *mut basic_ostream {
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(basic_ostream::shl_u32(os, (*payload).index()), c" (".as_ptr()),
                    if matches!((*payload).type_(), LookaroundType::LOOKAHEAD) {
                        c"ahead".as_ptr()
                    } else {
                        c"behind".as_ptr()
                    },
                ),
                c", ".as_ptr(),
            ),
            if (*payload).is_positive() { rt::literal(b"positive\0") } else { rt::literal(b"negative\0") } as *const i8,
        ),
        c")".as_ptr(),
    )
}
