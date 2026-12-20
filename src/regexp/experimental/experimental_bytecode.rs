// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental-bytecode.cc, src/regexp/experimental/experimental-bytecode.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::ctype::isprint;
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setfill_i8, setw};
use crate::lib::ios::{dec, hex};
use crate::src::base::bit_field::{
    BitField_Type_1_1, BitField_bool_0_1, BitField_u32_2_30, base_kMask_faa4e, base_kShift_185f4, base_kShift_41d33,
    base_kShift_e82a8,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::regexp::regexp_ast::{Assertion_Type, Lookaround, Lookaround_Type, assertion_type};

pub unsafe fn PrintAsciiOrHex(os: *mut ostream, c: u16) -> *mut ostream {
    if c < 128 && isprint(c as i32) != 0 {
        op_shl_char_traits_i8(os, c as i8);
    } else {
        ostream::__Cr_op_shl_fn_912af(
            ostream::op_shl_i32(
                ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(os, c"0x".as_ptr()), Some(hex)),
                c as i32,
            ),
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

pub unsafe fn op_shl(os: *mut ostream, inst: *const Instruction) -> *mut ostream {
    match (*inst).opcode {
        Instruction::CONSUME_RANGE => {
            op_shl_char_traits_i8_i8_ptr(os, c"CONSUME_RANGE [".as_ptr());
            PrintAsciiOrHex(os, (*(*inst).payload.consume_range()).min);
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            PrintAsciiOrHex(os, (*(*inst).payload.consume_range()).max);
            op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
        }
        Instruction::RANGE_COUNT => {
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"RANGE_COUNT ".as_ptr()), (*inst).payload.num_ranges);
        }
        Instruction::ASSERTION => {
            op_shl_char_traits_i8_i8_ptr(os, c"ASSERTION ".as_ptr());
            match *(*inst).payload.assertion_type() {
                assertion_type::START_OF_INPUT => {
                    op_shl_char_traits_i8_i8_ptr(os, c"START_OF_INPUT".as_ptr());
                }
                assertion_type::END_OF_INPUT => {
                    op_shl_char_traits_i8_i8_ptr(os, c"END_OF_INPUT".as_ptr());
                }
                assertion_type::END_OF_BUFFER => {
                    // \Z requires /u, which the experimental engine doesn't accept,
                    // so this assertion type never reaches experimental bytecode.
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                assertion_type::START_OF_LINE => {
                    op_shl_char_traits_i8_i8_ptr(os, c"START_OF_LINE".as_ptr());
                }
                assertion_type::END_OF_LINE => {
                    op_shl_char_traits_i8_i8_ptr(os, c"END_OF_LINE".as_ptr());
                }
                assertion_type::BOUNDARY => {
                    op_shl_char_traits_i8_i8_ptr(os, c"BOUNDARY".as_ptr());
                }
                assertion_type::NON_BOUNDARY => {
                    op_shl_char_traits_i8_i8_ptr(os, c"NON_BOUNDARY".as_ptr());
                }
                _ => {}
            }
        }
        Instruction::FORK => {
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"FORK ".as_ptr()), *(*inst).payload.pc());
        }
        Instruction::JMP => {
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"JMP ".as_ptr()), *(*inst).payload.pc());
        }
        Instruction::ACCEPT => {
            op_shl_char_traits_i8_i8_ptr(os, c"ACCEPT".as_ptr());
        }
        Instruction::SET_REGISTER_TO_CP => {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"SET_REGISTER_TO_CP ".as_ptr()),
                *(*inst).payload.register_index(),
            );
        }
        Instruction::CLEAR_REGISTER => {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"CLEAR_REGISTER ".as_ptr()),
                *(*inst).payload.register_index(),
            );
        }
        Instruction::SET_QUANTIFIER_TO_CLOCK => {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"SET_QUANTIFIER_TO_CLOCK ".as_ptr()),
                *(*inst).payload.quantifier_id(),
            );
        }
        Instruction::FILTER_QUANTIFIER => {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"FILTER_QUANTIFIER ".as_ptr()),
                *(*inst).payload.quantifier_id(),
            );
        }
        Instruction::FILTER_GROUP => {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"FILTER_GROUP ".as_ptr()),
                *(*inst).payload.group_id(),
            );
        }
        Instruction::FILTER_LOOKAROUND => {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"FILTER_LOOKAROUND ".as_ptr()),
                *(*inst).payload.lookaround_id(),
            );
        }
        Instruction::FILTER_CHILD => {
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"FILTER_CHILD ".as_ptr()), *(*inst).payload.pc());
        }
        Instruction::BEGIN_LOOP => {
            op_shl_char_traits_i8_i8_ptr(os, c"BEGIN_LOOP".as_ptr());
        }
        Instruction::END_LOOP => {
            op_shl_char_traits_i8_i8_ptr(os, c"END_LOOP".as_ptr());
        }
        Instruction::START_LOOKAROUND => {
            op_shl_LookaroundPayload_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"START_LOOKAROUND ".as_ptr()),
                (*inst).payload.lookaround(),
            );
        }
        Instruction::END_LOOKAROUND => {
            op_shl_char_traits_i8_i8_ptr(os, c"END_LOOKAROUND".as_ptr());
        }
        Instruction::WRITE_LOOKAROUND_TABLE => {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"WRITE_LOOKAROUND_TABLE ".as_ptr()),
                *(*inst).payload.lookaround_id(),
            );
        }
        Instruction::READ_LOOKAROUND_TABLE => {
            op_shl_LookaroundPayload_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"READ_LOOKAROUND_TABLE ".as_ptr()),
                (*inst).payload.lookaround(),
            );
        }
        _ => {}
    }
    os
}

/// The maximum number of digits required to display a non-negative number < n
/// in base 10.
pub unsafe fn DigitsRequiredBelow(n: i32) -> i32 {
    let mut result: i32 = 1;
    let mut i: i32 = 10;
    while i < n {
        result = result.wrapping_add(1);
        i = i.wrapping_mul(10);
    }
    result
}

pub unsafe fn op_shl_Vector_const_Instruction(os: *mut ostream, insts: base_Vector_d161b<Instruction>) -> *mut ostream {
    let inst_num = insts.length();
    let line_digit_num = DigitsRequiredBelow(inst_num);
    let mut i: i32 = 0;
    while i != inst_num {
        let inst = insts.op_index(i as usize);
        ostream::__Cr_op_shl_fn_54236(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_i8_char_traits_i8(
                            crate::lib::iomanip::op_shl_char_traits_i8(os, setfill_i8(b'0' as i8)),
                            setw(line_digit_num),
                        ),
                        i,
                    ),
                    c": ".as_ptr(),
                ),
                inst,
            ),
            Some(endl_i8_char_traits_i8),
        );
        i = i.wrapping_add(1);
    }
    os
}

pub unsafe fn op_shl_LookaroundPayload_ref(
    os: *mut ostream,
    payload: *const Instruction_LookaroundPayload,
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(ostream::op_shl_u32(os, (*payload).index()), c" (".as_ptr()),
                    if (*payload).type_() == Lookaround::LOOKAHEAD { c"ahead".as_ptr() } else { c"behind".as_ptr() },
                ),
                c", ".as_ptr(),
            ),
            if (*payload).is_positive() { rt::literal(b"positive\0") } else { rt::literal(b"negative\0") } as *const i8,
        ),
        c")".as_ptr(),
    )
}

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
    pub opcode: Instruction_Opcode,
    pub payload: Instruction_Union,
}
const _: () = assert!(size_of::<Instruction_Union>() == 4);

pub type Instruction_Opcode = i32;
impl Instruction {
    pub const ACCEPT: Instruction_Opcode = 0;
    pub const ASSERTION: Instruction_Opcode = 1;
    pub const CLEAR_REGISTER: Instruction_Opcode = 2;
    pub const CONSUME_RANGE: Instruction_Opcode = 3;
    pub const RANGE_COUNT: Instruction_Opcode = 4;
    pub const FORK: Instruction_Opcode = 5;
    pub const JMP: Instruction_Opcode = 6;
    pub const SET_REGISTER_TO_CP: Instruction_Opcode = 7;
    pub const SET_QUANTIFIER_TO_CLOCK: Instruction_Opcode = 8;
    pub const FILTER_QUANTIFIER: Instruction_Opcode = 9;
    pub const FILTER_GROUP: Instruction_Opcode = 10;
    pub const FILTER_LOOKAROUND: Instruction_Opcode = 11;
    pub const FILTER_CHILD: Instruction_Opcode = 12;
    pub const BEGIN_LOOP: Instruction_Opcode = 13;
    pub const END_LOOP: Instruction_Opcode = 14;
    pub const START_LOOKAROUND: Instruction_Opcode = 15;
    pub const END_LOOKAROUND: Instruction_Opcode = 16;
    pub const WRITE_LOOKAROUND_TABLE: Instruction_Opcode = 17;
    pub const READ_LOOKAROUND_TABLE: Instruction_Opcode = 18;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction_Uc16Range {
    /// Inclusive.
    pub min: u16,
    /// Inclusive.
    pub max: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction_LookaroundPayload {
    pub payload_: u32,
}

impl Instruction_LookaroundPayload {
    #[inline]
    pub unsafe fn new(lookaround_index: u32, is_positive: bool, type_: Lookaround_Type) -> Self {
        Self {
            payload_: BitField_Type_1_1::base_update_u32_T_9f03b::<
                { BitField_Type_1_1::base_kMask_c8a5a },
                { base_kShift_41d33 },
            >(
                BitField_bool_0_1::update_u32_bool::<{ BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                    BitField_u32_2_30::base_encode_u32_83011::<
                        { BitField_u32_2_30::base_kMax_dfe65 },
                        { base_kShift_e82a8 },
                    >(lookaround_index),
                    is_positive,
                ),
                type_,
            ),
        }
    }

    #[inline]
    pub unsafe fn index(self) -> u32 {
        BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(self.payload_)
    }

    #[inline]
    pub unsafe fn is_positive(self) -> bool {
        BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>(self.payload_)
    }

    #[inline]
    pub unsafe fn type_(self) -> Lookaround_Type {
        BitField_Type_1_1::base_decode_u32_f0a0f::<{ BitField_Type_1_1::base_kMask_c8a5a }, { base_kShift_41d33 }>(
            self.payload_,
        )
    }
}

impl Instruction {
    #[inline]
    pub unsafe fn ConsumeRange(min: u16, max: u16) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::CONSUME_RANGE;
        *result.payload.consume_range() = Instruction_Uc16Range { min, max };
        result
    }

    #[inline]
    pub unsafe fn ConsumeAnyChar() -> Self { Self::ConsumeRange(0, 0xFFFF) }

    #[inline]
    pub unsafe fn Fail() -> Self {
        // This is encoded as the empty CONSUME_RANGE of characters 0xFFFF <= c <=
        // 0x0000.
        Self::ConsumeRange(0xFFFF, 0)
    }

    #[inline]
    pub unsafe fn RangeCount(num_ranges: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::RANGE_COUNT;
        result.payload.num_ranges = num_ranges;
        result
    }

    #[inline]
    pub unsafe fn Accept() -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::ACCEPT;
        result
    }

    #[inline]
    pub unsafe fn SetRegisterToCp(register_index: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::SET_REGISTER_TO_CP;
        *result.payload.register_index() = register_index;
        result
    }

    #[inline]
    pub unsafe fn Assertion(t: Assertion_Type) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::ASSERTION;
        *result.payload.assertion_type() = t;
        result
    }

    #[inline]
    pub unsafe fn ClearRegister(register_index: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::CLEAR_REGISTER;
        *result.payload.register_index() = register_index;
        result
    }

    #[inline]
    pub unsafe fn SetQuantifierToClock(quantifier_id: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::SET_QUANTIFIER_TO_CLOCK;
        *result.payload.quantifier_id() = quantifier_id;
        result
    }

    #[inline]
    pub unsafe fn FilterQuantifier(quantifier_id: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::FILTER_QUANTIFIER;
        *result.payload.quantifier_id() = quantifier_id;
        result
    }

    #[inline]
    pub unsafe fn FilterGroup(group_id: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::FILTER_GROUP;
        *result.payload.group_id() = group_id;
        result
    }

    #[inline]
    pub unsafe fn FilterLookaround(lookaround_id: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::FILTER_LOOKAROUND;
        *result.payload.lookaround_id() = lookaround_id;
        result
    }

    #[inline]
    pub unsafe fn BeginLoop() -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::BEGIN_LOOP;
        result
    }

    #[inline]
    pub unsafe fn EndLoop() -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::END_LOOP;
        result
    }

    #[inline]
    pub unsafe fn StartLookaround(lookaround_index: i32, is_positive: bool, type_: Lookaround_Type) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::START_LOOKAROUND;
        *result.payload.lookaround() = Instruction_LookaroundPayload::new(lookaround_index as u32, is_positive, type_);
        result
    }

    #[inline]
    pub unsafe fn EndLookaround() -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::END_LOOKAROUND;
        result
    }

    #[inline]
    pub unsafe fn WriteLookTable(index: i32) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::WRITE_LOOKAROUND_TABLE;
        *result.payload.lookaround_id() = index;
        result
    }

    #[inline]
    pub unsafe fn ReadLookTable(index: i32, is_positive: bool, type_: Lookaround_Type) -> Self {
        let mut result = rt::room!(Self);
        result.opcode = Self::READ_LOOKAROUND_TABLE;
        *result.payload.lookaround() = Instruction_LookaroundPayload::new(index as u32, is_positive, type_);
        result
    }

    /// Returns whether an instruction is `FILTER_GROUP`, `FILTER_QUANTIFIER` or
    /// `FILTER_CHILD`.
    #[inline]
    pub unsafe fn IsFilter(instruction: Self) -> bool {
        instruction.opcode == Self::FILTER_GROUP
            || instruction.opcode == Self::FILTER_QUANTIFIER
            || instruction.opcode == Self::FILTER_CHILD
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction_Union {
    /// Payload of RANGE_COUNT
    pub num_ranges: i32,
}

impl Instruction_Union {
    /// Payload of CONSUME_RANGE:
    #[inline(always)]
    pub unsafe fn consume_range(&self) -> *mut Instruction_Uc16Range {
        &raw const self.num_ranges as *mut Instruction_Uc16Range
    }

    /// Payload of FORK, JMP and FILTER_CHILD, the next/forked program counter
    /// (pc):
    #[inline(always)]
    pub unsafe fn pc(&self) -> *mut i32 { &raw const self.num_ranges as *mut i32 }

    /// Payload of SET_REGISTER_TO_CP and CLEAR_REGISTER:
    #[inline(always)]
    pub unsafe fn register_index(&self) -> *mut i32 { &raw const self.num_ranges as *mut i32 }

    /// Payload of ASSERTION:
    #[inline(always)]
    pub unsafe fn assertion_type(&self) -> *mut Assertion_Type { &raw const self.num_ranges as *mut Assertion_Type }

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
    pub unsafe fn lookaround(&self) -> *mut Instruction_LookaroundPayload {
        &raw const self.num_ranges as *mut Instruction_LookaroundPayload
    }
}

const _: () = assert!(size_of::<Instruction>() == 8);
