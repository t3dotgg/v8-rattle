// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental-interpreter.cc, src/regexp/experimental/experimental-interpreter.h

use crate::include::v8_internal::MB;
use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_8e2cf;
use crate::lib::__algorithm::fill::__Cr_fill_T_T_T_57_ecb6f;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_48189, __Cr___optional_storage_base_InterpreterThread_c42cc,
    __Cr___optional_storage_base_InterpreterThread_cefc9, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_move_base_ZoneList_bool_0, __optional_storage_base, __optional_storage_base_Vector_usize,
    __optional_storage_base_ZoneList_bool, optional_ZoneVector_ZoneVector_bool,
};
use crate::lib::stack::{stack_i32_ZoneDeque_i32, stack_usize_ZoneDeque_usize};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLTImpl_i32_usize, CmpLTImpl_u32_u32, CmpLTImpl_u32_usize};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::objects::oddball_predicates::IsExceptionHole;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::regexp::{RegExp, RegExp_CallOrigin};
use crate::src::regexp::regexp_ast::{Assertion_Type, Lookaround, Lookaround_Type, assertion_type};
use crate::src::strings::char_predicates::IsRegExpWord;
use crate::src::strings::unicode::IsLineTerminator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use crate::src::zone::zone_containers::{ZoneStack, ZoneVector};
use crate::src::zone::zone_list::ZoneList;

pub const kUndefinedRegisterValue: i32 = -1;

pub const kUndefinedMatchIndexValue: i32 = -1;

pub const kUndefinedClockValue: usize = usize::MAX;

pub unsafe fn SatisfiesAssertion_u8(type_: Assertion_Type, context: base_Vector_d161b<u8>, position: i32) -> bool {
    match type_ {
        assertion_type::START_OF_INPUT => return position == 0,
        assertion_type::END_OF_INPUT => return position == context.length(),
        assertion_type::END_OF_BUFFER => {
            // \Z requires /u, which the experimental engine doesn't accept,
            // so this assertion type never reaches the interpreter.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        assertion_type::START_OF_LINE => {
            if position == 0 {
                return true;
            }
            return IsLineTerminator(*context.op_index(position.wrapping_sub(1) as usize) as u32);
        }
        assertion_type::END_OF_LINE => {
            if position == context.length() {
                return true;
            }
            return IsLineTerminator(*context.op_index(position as usize) as u32);
        }
        assertion_type::BOUNDARY => {
            if context.length() == 0 {
                return false;
            } else if position == 0 {
                return IsRegExpWord(*context.op_index(position as usize) as u32);
            } else if position == context.length() {
                return IsRegExpWord(*context.op_index(position.wrapping_sub(1) as usize) as u32);
            } else {
                return IsRegExpWord(*context.op_index(position.wrapping_sub(1) as usize) as u32)
                    != IsRegExpWord(*context.op_index(position as usize) as u32);
            }
        }
        assertion_type::NON_BOUNDARY => return !SatisfiesAssertion_u8(assertion_type::BOUNDARY, context, position),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn SatisfiesAssertion_u16(type_: Assertion_Type, context: base_Vector_d161b<u16>, position: i32) -> bool {
    match type_ {
        assertion_type::START_OF_INPUT => return position == 0,
        assertion_type::END_OF_INPUT => return position == context.length(),
        assertion_type::END_OF_BUFFER => {
            // \Z requires /u, which the experimental engine doesn't accept,
            // so this assertion type never reaches the interpreter.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        assertion_type::START_OF_LINE => {
            if position == 0 {
                return true;
            }
            return IsLineTerminator(*context.op_index(position.wrapping_sub(1) as usize) as u32);
        }
        assertion_type::END_OF_LINE => {
            if position == context.length() {
                return true;
            }
            return IsLineTerminator(*context.op_index(position as usize) as u32);
        }
        assertion_type::BOUNDARY => {
            if context.length() == 0 {
                return false;
            } else if position == 0 {
                return IsRegExpWord(*context.op_index(position as usize) as u32);
            } else if position == context.length() {
                return IsRegExpWord(*context.op_index(position.wrapping_sub(1) as usize) as u32);
            } else {
                return IsRegExpWord(*context.op_index(position.wrapping_sub(1) as usize) as u32)
                    != IsRegExpWord(*context.op_index(position as usize) as u32);
            }
        }
        assertion_type::NON_BOUNDARY => return !SatisfiesAssertion_u16(assertion_type::BOUNDARY, context, position),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ToInstructionVector(
    raw_bytes: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> base_Vector_02473<Instruction> {
    let inst_begin = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
        raw_bytes.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
    ) as *mut Instruction;
    let raw_bytes_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
        raw_bytes.op_arrow() as *const TrustedFixedArrayBase,
    ));
    let inst_num = (raw_bytes_len as usize / size_of::<Instruction>()) as u32;
    base_Vector_02473::<Instruction>::new_T_usize(inst_begin, inst_num as usize)
}

pub unsafe fn ToCharacterVector_u8(
    str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> base_Vector_d161b<u8> {
    let mut content = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut content, str_.op_arrow(), no_gc);
    String__FlatContent::ToOneByteVector(&raw const content)
}

pub unsafe fn ToCharacterVector_u16(
    str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> base_Vector_d161b<u16> {
    let mut content = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut content, str_.op_arrow(), no_gc);
    String__FlatContent::ToUC16Vector(&raw const content)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterGroups {
    pub pc_: i32,
    /// The last clock encountered (either from a quantifier or a capture group).
    /// Any groups whose clock is less then max_clock_ needs to be discarded.
    pub max_clock_: usize,
    /// Stores pc_ and max_clock_ when the interpreter enters a node.
    pub pc_stack_: ZoneStack<i32>,
    pub max_clock_stack_: ZoneStack<usize>,
    pub bytecode_: base_Vector_d161b<Instruction>,
}

impl rt::Destroy for FilterGroups {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterGroups) { FilterGroups::dtor(this) }
}

impl FilterGroups {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneStack::<usize>::dtor::<64, 64>(&raw mut (*this).max_clock_stack_);
        ZoneStack::<i32>::dtor::<128, 128>(&raw mut (*this).pc_stack_);
    }

    #[inline]
    pub unsafe fn Filter(
        pc: i32,
        registers: base_Vector_02473<i32>,
        quantifiers_clocks: base_Vector_02473<usize>,
        capture_clocks: base_Vector_02473<usize>,
        lookaround_clocks: __Cr_optional_15d95<base_Vector_02473<usize>>,
        filtered_registers: base_Vector_02473<i32>,
        bytecode: base_Vector_d161b<Instruction>,
        zone: *mut Zone,
    ) -> base_Vector_02473<i32> {
        // Capture groups that were not traversed in the last iteration of a
        // quantifier need to be discarded. In order to determine which groups need
        // to be discarded, the interpreter maintains a clock, an internal count of
        // bytecode instructions executed. Whenever it reaches a quantifier or
        // a capture group, it records the current clock. After a match is found,
        // the interpreter filters out capture groups that were defined in any other
        // iteration than the last. To do so, it compares the last clock value of
        // the group with the last clock value of its parent quantifier/group,
        // keeping only groups that were defined after the parent quantifier/group
        // last iteration. The structure of the bytecode used is explained in
        // `FilterGroupsCompileVisitor` (experimental-compiler.cc).

        rt::temp!(t_1, Self);
        Self::ctor(t_1.p(), pc, bytecode, zone);
        Self::Run(t_1.live(), registers, quantifiers_clocks, capture_clocks, lookaround_clocks, filtered_registers)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, pc: i32, bytecode: base_Vector_d161b<Instruction>, zone: *mut Zone) {
        (*this).pc_ = pc;
        (*this).max_clock_ = 0;
        (*this).pc_stack_ = ZoneStack::<i32>::new(zone);
        (*this).max_clock_stack_ = ZoneStack::<usize>::new(zone);
        (*this).bytecode_ = bytecode;
    }

    /// Goes back to the parent node, restoring pc_ and max_clock_. If already at
    /// the root of the tree, completes the filtering process.
    #[inline]
    pub unsafe fn Up(this: *mut Self) {
        if stack_i32_ZoneDeque_i32::__Cr_size_const_0de81(&raw const (*this).pc_stack_.base) > 0 {
            (*this).pc_ = *stack_i32_ZoneDeque_i32::__Cr_top_ce181::<128>(&raw mut (*this).pc_stack_.base);
            (*this).max_clock_ =
                *stack_usize_ZoneDeque_usize::__Cr_top_ce181::<64>(&raw mut (*this).max_clock_stack_.base);
            stack_i32_ZoneDeque_i32::__Cr_pop_ab3a7::<128>(&raw mut (*this).pc_stack_.base);
            stack_usize_ZoneDeque_usize::__Cr_pop_ab3a7::<64>(&raw mut (*this).max_clock_stack_.base);
        }
    }

    /// Increments pc_. When at the end of a node, goes back to the parent node.
    #[inline]
    pub unsafe fn IncrementPC(this: *mut Self) {
        if Self::IsAtNodeEnd(this) {
            Self::Up(this);
        } else {
            (*this).pc_ = (*this).pc_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn IsAtNodeEnd(this: *mut Self) -> bool {
        (*this).pc_.wrapping_add(1) == (*this).bytecode_.length()
            || (*(*this).bytecode_.op_index((*this).pc_.wrapping_add(1) as usize)).opcode != Instruction::FILTER_CHILD
    }

    #[inline]
    pub unsafe fn Run(
        this: *mut Self,
        registers_: base_Vector_02473<i32>,
        quantifiers_clocks_: base_Vector_02473<usize>,
        capture_clocks_: base_Vector_02473<usize>,
        mut lookaround_clocks: __Cr_optional_15d95<base_Vector_02473<usize>>,
        filtered_registers_: base_Vector_02473<i32>,
    ) -> base_Vector_02473<i32> {
        stack_i32_ZoneDeque_i32::__Cr_push_T_a5aa7::<128>(&raw mut (*this).pc_stack_.base, &raw const (*this).pc_);
        stack_usize_ZoneDeque_usize::__Cr_push_T_a5aa7::<64>(
            &raw mut (*this).max_clock_stack_.base,
            &raw const (*this).max_clock_,
        );
        while !stack_i32_ZoneDeque_i32::__Cr_empty_const_c3bf3(&raw const (*this).pc_stack_.base) {
            let mut instr = *(*this).bytecode_.op_index((*this).pc_ as usize);
            match instr.opcode {
                Instruction::FILTER_CHILD => {
                    // We only need to come back for the next instructions if we are at
                    // the end of the node.
                    if !Self::IsAtNodeEnd(this) {
                        stack_i32_ZoneDeque_i32::__Cr_push_T_fe67f::<128>(
                            &raw mut (*this).pc_stack_.base,
                            &mut (*this).pc_.wrapping_add(1),
                        );
                        stack_usize_ZoneDeque_usize::__Cr_push_T_a5aa7::<64>(
                            &raw mut (*this).max_clock_stack_.base,
                            &raw const (*this).max_clock_,
                        );
                    }
                    // Enter the child's node.
                    (*this).pc_ = *instr.payload.pc();
                }
                Instruction::FILTER_GROUP => {
                    let group_id = *instr.payload.group_id();
                    // Checks whether the captured group should be saved or discarded.
                    let register_id: i32 = 2i32.wrapping_mul(group_id);
                    if *capture_clocks_.op_index(register_id as usize) >= (*this).max_clock_
                        && *capture_clocks_.op_index(register_id as usize) != kUndefinedClockValue
                    {
                        *filtered_registers_.op_index(register_id as usize) =
                            *registers_.op_index(register_id as usize);
                        *filtered_registers_.op_index(register_id.wrapping_add(1) as usize) =
                            *registers_.op_index(register_id.wrapping_add(1) as usize);
                        Self::IncrementPC(this);
                    } else {
                        // If the node should be discarded, all its children should be too.
                        // By going back to the parent, we don't visit the children, and
                        // therefore don't copy their registers.
                        Self::Up(this);
                    }
                }
                Instruction::FILTER_QUANTIFIER => {
                    let quantifier_id = *instr.payload.quantifier_id();
                    // Checks whether the quantifier should be saved or discarded.
                    if *quantifiers_clocks_.op_index(quantifier_id as usize) >= (*this).max_clock_ {
                        (*this).max_clock_ = *quantifiers_clocks_.op_index(quantifier_id as usize);
                        Self::IncrementPC(this);
                    } else {
                        // If the node should be discarded, all its children should be too.
                        // By going back to the parent, we don't visit the children, and
                        // therefore don't copy their registers.
                        Self::Up(this);
                    }
                }
                Instruction::FILTER_LOOKAROUND => {
                    // Checks whether the lookaround should be saved or discarded.
                    if !__optional_storage_base_Vector_usize::__Cr_has_value_const_8f61d(
                        &raw const lookaround_clocks.base.base.base.base.base,
                    ) || *(*__Cr_optional_15d95::<base_Vector_02473<usize>>::__Cr_op_arrow_35013(
                        &raw mut lookaround_clocks,
                    ))
                    .at(*instr.payload.lookaround_id() as usize)
                        >= (*this).max_clock_
                    {
                        // lookaround_clocks->at(instr.payload.lookaround_id);
                        Self::IncrementPC(this);
                    } else {
                        // If the node should be discarded, all its children should be
                        // too. By going back to the parent, we don't visit the
                        // children, and therefore don't copy their registers.
                        Self::Up(this);
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        filtered_registers_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter<Character> {
    pub isolate_: *mut Isolate,
    pub call_origin_: RegExp_CallOrigin,
    pub no_gc_: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub bytecode_object_: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    pub bytecode_: base_Vector_d161b<Instruction>,
    /// Number of registers used per thread.
    pub register_count_per_match_: i32,
    /// Number of quantifiers in the regexp.
    pub quantifier_count_: i32,
    pub input_object_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub input_: base_Vector_d161b<Character>,
    pub input_index_: i32,
    /// Global clock counting the total of executed instructions.
    pub clock: usize,
    /// pc_last_input_index_[k] records the values of input_index_ the last
    /// time a thread t such that t.pc == k was activated for both values of
    /// consumed_since_last_quantifier. Thus pc_last_input_index.size() ==
    /// bytecode.size(). See also `RunActiveThread`.
    pub pc_last_input_index_: base_Vector_02473<NfaInterpreter_LastInputIndex<Character>>,
    /// Active threads can potentially (but not necessarily) continue without
    /// input.  Sorted from low to high priority.
    pub active_threads_: ZoneList<NfaInterpreter_InterpreterThread<Character>>,
    /// The pc of a blocked thread points to an instruction that consumes a
    /// character. Sorted from high to low priority (so the opposite of
    /// `active_threads_`).
    pub blocked_threads_: ZoneList<NfaInterpreter_InterpreterThread<Character>>,
    /// RecyclingZoneAllocator maintains a linked list through freed allocations
    /// for reuse if possible.
    pub register_array_allocator_: RecyclingZoneAllocator<i32>,
    pub lookaround_match_index_array_allocator_: __Cr_optional_15d95<RecyclingZoneAllocator<i32>>,
    pub lookaround_clock_array_allocator_: __Cr_optional_15d95<RecyclingZoneAllocator<usize>>,
    pub quantifier_array_allocator_: __Cr_optional_15d95<RecyclingZoneAllocator<usize>>,
    pub capture_clock_array_allocator_: __Cr_optional_15d95<RecyclingZoneAllocator<usize>>,
    pub best_match_thread_: __Cr_optional_15d95<NfaInterpreter_InterpreterThread<Character>>,
    /// Stores the match pc, capture pc and direction of each lookaround,
    /// mapped by lookaround id. Computed during the NFA instantiation (see the
    /// constructor). It also serves as a priority list: the compilation ensures
    /// that a lookaround's bytecode appears before the bytecode of all the
    /// lookarounds it contains. Thus lookarounds must be run from the last to the
    /// first (regarding their appearance order) to never execute a lookaround
    /// before one of its child.
    pub lookarounds_: ZoneList<NfaInterpreter_LookaroundInfo<Character>>,
    /// Truth table for the lookarounds. lookaround_table_[l][r] indicates
    /// whether the lookaround of index l did complete a match on the position
    /// r.
    /// Only used when `only_captureless_lookbehinds_` is false.
    pub lookaround_table_: optional_ZoneVector_ZoneVector_bool,
    /// Truth table for the lookbehinds. lookbehind_table_[k] indicates whether
    /// the lookbehind of index k did complete a match on the current position.
    /// Only used when `only_captureless_lookbehinds_` is true.
    pub lookbehind_table_: __Cr_optional_695cf<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>,
    /// This indicates whether the regexp only contains captureless lookbehinds. In
    /// that case, it can benefit from a huge optimization, and is available
    /// without the `--experimental_regexp_engine_capture_group_opt` flag.
    pub only_captureless_lookbehinds_: bool,
    /// Whether we are traversing the input from end to start.
    pub reverse_: bool,
    /// When computing the `lookaround_table_`, the id of the lookaround
    /// currently being ran.
    pub current_lookaround_: i32,
    /// PC of the first FILTER_* instruction. Computed during the NFA
    /// instantiation (see the constructor). May be empty if their are no such
    /// instructions (in the case where there are no capture groups or
    /// quantifiers).
    pub filter_groups_pc_: __Cr_optional_15d95<i32>,
    pub memory_consumption_per_thread_: usize,
    pub zone_: *mut Zone,
}

impl<Character: Copy> rt::Destroy for NfaInterpreter<Character> {
    #[inline(always)]
    unsafe fn destroy(this: *mut NfaInterpreter<Character>) { NfaInterpreter::<Character>::dtor(this) }
}

impl<Character: Copy> NfaInterpreter<Character> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_ZoneVector_ZoneVector_bool::__Cr_dtor_c5995(&raw mut (*this).lookaround_table_);
    }

    /// Change the current input index for future calls to `FindNextMatch`.
    #[inline]
    pub unsafe fn SetInputIndex(this: *mut Self, new_input_index: i32) { (*this).input_index_ = new_input_index; }

    /// Unblock all blocked_threads_ by feeding them an `input_char`.  Should only
    /// be called with `input_index_` pointing to the character *after*
    /// `input_char` so that `pc_last_input_index_` is updated correctly.
    #[inline]
    pub unsafe fn FlushBlockedThreads(this: *mut Self, input_char: u16) {
        // The threads in blocked_threads_ are sorted from high to low priority,
        // but active_threads_ needs to be sorted from low to high priority, so we
        // need to activate blocked threads in reverse order.
        let mut i =
            ZoneList::<NfaInterpreter_InterpreterThread<Character>>::length(&raw const (*this).blocked_threads_)
                .wrapping_sub(1);
        while i >= 0 {
            let mut t = *ZoneList::<NfaInterpreter_InterpreterThread<Character>>::op_index(
                &raw const (*this).blocked_threads_,
                i,
            );
            // Number of ranges to check.
            let mut ranges: i32 = 1;
            // Consume success.
            let mut has_matched = false;
            if (*(*this).bytecode_.op_index(t.pc as usize)).opcode == Instruction::RANGE_COUNT {
                ranges = (*(*this).bytecode_.op_index(t.pc as usize)).payload.num_ranges;
                t.pc = t.pc.wrapping_add(1);
            }
            // pc of the instruction after all ranges.
            let next_pc = t.pc.wrapping_add(ranges);
            // Checking all ranges.
            for pc in t.pc..next_pc {
                let mut inst = *(*this).bytecode_.op_index(pc as usize);
                let range = *inst.payload.consume_range();
                if input_char >= range.min && input_char <= range.max {
                    // The current char matches the current range.
                    t.pc = next_pc;
                    t.consumed_since_last_quantifier =
                        nfa_interpreter_interpreter_thread_consumed_character::DidConsume;
                    has_matched = true;
                    break;
                }
            }
            if has_matched {
                ZoneList::<NfaInterpreter_InterpreterThread<Character>>::Add_InterpreterThread_ref(
                    &raw mut (*this).active_threads_,
                    &raw const t,
                    (*this).zone_,
                );
            } else {
                Self::DestroyThread(this, t);
            }
            i = i.wrapping_sub(1);
        }
        ZoneList::<NfaInterpreter_InterpreterThread<Character>>::Rewind(&raw mut (*this).blocked_threads_, 0);
    }

    #[inline]
    pub unsafe fn FoundMatch(this: *const Self) -> bool {
        __optional_storage_base::<
            NfaInterpreter_InterpreterThread<Character>,
            __Cr___optional_destruct_base_48189<NfaInterpreter_InterpreterThread<Character>>,
        >::__Cr_has_value_const_8f61d(&raw const (*this).best_match_thread_.base.base.base.base.base)
    }

    /// Checks that the approximative memory usage does not go past a fixed
    /// threshold. Returns the appropriate error code.
    #[inline]
    pub unsafe fn CheckMemoryConsumption(this: *mut Self) -> i32 {
        // Computes an approximation of the total current memory usage of the
        // interpreter. It is based only on the threads' consumption, since the rest
        // is negligible in comparison.
        let approx =
            (ZoneList::<NfaInterpreter_InterpreterThread<Character>>::length(&raw const (*this).blocked_threads_)
                .wrapping_add(ZoneList::<NfaInterpreter_InterpreterThread<Character>>::length(
                    &raw const (*this).active_threads_,
                )) as usize)
                .wrapping_mul((*this).memory_consumption_per_thread_);
        let enough_memory = approx
            < (*v8_flags.p())
                .experimental_regexp_engine_capture_group_opt_max_memory_usage
                .to_usize()
                .wrapping_mul(MB as usize);
        if enough_memory {
            return RegExp::kInternalRegExpSuccess;
        }
        // For Call From JS the exception is thrown in the Builtin
        // (RegExpExecInternal)
        if (*this).call_origin_ == RegExp::kFromRuntime {
            // Allow allocation for exception.
            Isolate::StackOverflow((*this).isolate_);
        }
        RegExp::kInternalRegExpException
    }

    #[inline]
    pub unsafe fn GetRegisterArray(
        this: *mut Self,
        t: NfaInterpreter_InterpreterThread<Character>,
    ) -> base_Vector_02473<i32> {
        base_Vector_02473::<i32>::new_T_usize(t.register_array_begin, (*this).register_count_per_match_ as usize)
    }

    #[inline]
    pub unsafe fn GetLookaroundMatchIndexArray(
        this: *mut Self,
        t: NfaInterpreter_InterpreterThread<Character>,
    ) -> base_Vector_02473<i32> {
        base_Vector_02473::<i32>::new_T_usize(
            t.lookaround_match_index_array_begin,
            ZoneVector::<ZoneVector<bool>>::size(optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }

    #[inline]
    pub unsafe fn GetQuantifierClockArray(
        this: *mut Self,
        t: NfaInterpreter_InterpreterThread<Character>,
    ) -> base_Vector_02473<usize> {
        base_Vector_02473::<usize>::new_T_usize(t.quantifier_clock_array_begin, (*this).quantifier_count_ as usize)
    }

    #[inline]
    pub unsafe fn GetCaptureClockArray(
        this: *mut Self,
        t: NfaInterpreter_InterpreterThread<Character>,
    ) -> base_Vector_02473<usize> {
        base_Vector_02473::<usize>::new_T_usize(
            t.captures_clock_array_begin,
            (*this).register_count_per_match_ as usize,
        )
    }

    #[inline]
    pub unsafe fn GetLookaroundClockArray(
        this: *mut Self,
        t: NfaInterpreter_InterpreterThread<Character>,
    ) -> base_Vector_02473<usize> {
        base_Vector_02473::<usize>::new_T_usize(
            t.lookaround_clock_array_begin,
            ZoneVector::<ZoneVector<bool>>::size(optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }

    #[inline]
    pub unsafe fn NewRegisterArrayUninitialized(this: *mut Self) -> *mut i32 {
        RecyclingZoneAllocator::<i32>::allocate(
            &raw mut (*this).register_array_allocator_,
            (*this).register_count_per_match_ as usize,
        )
    }

    #[inline]
    pub unsafe fn NewRegisterArray(this: *mut Self, fill_value: i32) -> *mut i32 {
        let array_begin = Self::NewRegisterArrayUninitialized(this);
        let array_end = array_begin.offset((*this).register_count_per_match_ as isize);
        __Cr_fill_T_T_T_57_ecb6f::<i32>(array_begin, array_end, &raw const fill_value);
        array_begin
    }

    #[inline]
    pub unsafe fn FreeRegisterArray(this: *mut Self, register_array_begin: *mut i32) {
        RecyclingZoneAllocator::<i32>::deallocate(
            &raw mut (*this).register_array_allocator_,
            register_array_begin,
            (*this).register_count_per_match_ as usize,
        );
    }

    #[inline]
    pub unsafe fn NewLookaroundMatchIndexArrayUninitialized(this: *mut Self) -> *mut i32 {
        RecyclingZoneAllocator::<i32>::allocate(
            __Cr_optional_15d95::<RecyclingZoneAllocator<i32>>::__Cr_op_arrow_35013(
                &raw mut (*this).lookaround_match_index_array_allocator_,
            ),
            ZoneVector::<ZoneVector<bool>>::size(optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }

    #[inline]
    pub unsafe fn NewLookaroundMatchIndexArray(this: *mut Self, fill_value: i32) -> *mut i32 {
        let array_begin = Self::NewLookaroundMatchIndexArrayUninitialized(this);
        let array_end = array_begin.add(ZoneVector::<ZoneVector<bool>>::size(
            optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(&raw mut (*this).lookaround_table_),
        ));
        __Cr_fill_T_T_T_57_ecb6f::<i32>(array_begin, array_end, &raw const fill_value);
        array_begin
    }

    #[inline]
    pub unsafe fn FreeLookaroundMatchIndexArray(this: *mut Self, lookaround_match_index_array_begin: *mut i32) {
        RecyclingZoneAllocator::<i32>::deallocate(
            __Cr_optional_15d95::<RecyclingZoneAllocator<i32>>::__Cr_op_arrow_35013(
                &raw mut (*this).lookaround_match_index_array_allocator_,
            ),
            lookaround_match_index_array_begin,
            ZoneVector::<ZoneVector<bool>>::size(optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(
                &raw mut (*this).lookaround_table_,
            )),
        );
    }

    #[inline]
    pub unsafe fn NewQuantifierClockArrayUninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator::<usize>::allocate(
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_op_arrow_35013(
                &raw mut (*this).quantifier_array_allocator_,
            ),
            (*this).quantifier_count_ as usize,
        )
    }

    #[inline]
    pub unsafe fn NewQuantifierClockArray(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::NewQuantifierClockArrayUninitialized(this);
        let array_end = array_begin.offset((*this).quantifier_count_ as isize);
        __Cr_fill_T_T_T_57_ecb6f::<usize>(array_begin, array_end, &raw const fill_value);
        array_begin
    }

    #[inline]
    pub unsafe fn FreeQuantifierClockArray(this: *mut Self, quantifier_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator::<usize>::deallocate(
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_op_arrow_35013(
                &raw mut (*this).quantifier_array_allocator_,
            ),
            quantifier_clock_array_begin,
            (*this).quantifier_count_ as usize,
        );
    }

    #[inline]
    pub unsafe fn NewCaptureClockArrayUninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator::<usize>::allocate(
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_op_arrow_35013(
                &raw mut (*this).capture_clock_array_allocator_,
            ),
            (*this).register_count_per_match_ as usize,
        )
    }

    #[inline]
    pub unsafe fn NewCaptureClockArray(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::NewCaptureClockArrayUninitialized(this);
        let array_end = array_begin.offset((*this).register_count_per_match_ as isize);
        __Cr_fill_T_T_T_57_ecb6f::<usize>(array_begin, array_end, &raw const fill_value);
        array_begin
    }

    #[inline]
    pub unsafe fn FreeCaptureClockArray(this: *mut Self, capture_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator::<usize>::deallocate(
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_op_arrow_35013(
                &raw mut (*this).capture_clock_array_allocator_,
            ),
            capture_clock_array_begin,
            (*this).register_count_per_match_ as usize,
        );
    }

    #[inline]
    pub unsafe fn NewLookaroundClockArrayUninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator::<usize>::allocate(
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_op_arrow_35013(
                &raw mut (*this).lookaround_clock_array_allocator_,
            ),
            ZoneVector::<ZoneVector<bool>>::size(optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(
                &raw mut (*this).lookaround_table_,
            )),
        )
    }

    #[inline]
    pub unsafe fn NewLookaroundClockArray(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::NewLookaroundClockArrayUninitialized(this);
        let array_end = array_begin.add(ZoneVector::<ZoneVector<bool>>::size(
            optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(&raw mut (*this).lookaround_table_),
        ));
        __Cr_fill_T_T_T_57_ecb6f::<usize>(array_begin, array_end, &raw const fill_value);
        array_begin
    }

    #[inline]
    pub unsafe fn FreeLookaroundClockArray(this: *mut Self, lookaround_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator::<usize>::deallocate(
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_op_arrow_35013(
                &raw mut (*this).lookaround_clock_array_allocator_,
            ),
            lookaround_clock_array_begin,
            ZoneVector::<ZoneVector<bool>>::size(optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(
                &raw mut (*this).lookaround_table_,
            )),
        );
    }

    /// Creates an `InterpreterThread` at the given pc and allocates its arrays.
    /// The register array is initialized to `kUndefinedRegisterValue`. The clocks'
    /// arrays are set to `nullptr` if irrelevant, or initialized to 0.
    #[inline]
    pub unsafe fn NewEmptyThread(this: *mut Self, pc: i32) -> NfaInterpreter_InterpreterThread<Character> {
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            NfaInterpreter_InterpreterThread::<Character>::new(
                pc,
                Self::NewRegisterArray(this, kUndefinedRegisterValue),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<i32>()
                } else {
                    Self::NewLookaroundMatchIndexArray(this, kUndefinedMatchIndexValue)
                },
                Self::NewQuantifierClockArray(this, 0),
                Self::NewCaptureClockArray(this, 0),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<usize>()
                } else {
                    Self::NewLookaroundClockArray(this, 0)
                },
                nfa_interpreter_interpreter_thread_consumed_character::DidConsume,
            )
        } else {
            NfaInterpreter_InterpreterThread::<Character>::new(
                pc,
                Self::NewRegisterArray(this, kUndefinedRegisterValue),
                std::ptr::null_mut::<i32>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                nfa_interpreter_interpreter_thread_consumed_character::DidConsume,
            )
        }
    }

    /// Creates an `InterpreterThread` at the given pc and allocates its arrays.
    /// The clocks' arrays are set to `nullptr` if irrelevant. All arrays are left
    /// uninitialized.
    #[inline]
    pub unsafe fn NewUninitializedThread(this: *mut Self, pc: i32) -> NfaInterpreter_InterpreterThread<Character> {
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            NfaInterpreter_InterpreterThread::<Character>::new(
                pc,
                Self::NewRegisterArrayUninitialized(this),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<i32>()
                } else {
                    Self::NewLookaroundMatchIndexArrayUninitialized(this)
                },
                Self::NewQuantifierClockArrayUninitialized(this),
                Self::NewCaptureClockArrayUninitialized(this),
                if (*this).only_captureless_lookbehinds_ {
                    std::ptr::null_mut::<usize>()
                } else {
                    Self::NewLookaroundClockArrayUninitialized(this)
                },
                nfa_interpreter_interpreter_thread_consumed_character::DidConsume,
            )
        } else {
            NfaInterpreter_InterpreterThread::<Character>::new(
                pc,
                Self::NewRegisterArrayUninitialized(this),
                std::ptr::null_mut::<i32>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                nfa_interpreter_interpreter_thread_consumed_character::DidConsume,
            )
        }
    }

    #[inline]
    pub unsafe fn DestroyThread(this: *mut Self, t: NfaInterpreter_InterpreterThread<Character>) {
        Self::FreeRegisterArray(this, t.register_array_begin);
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            Self::FreeQuantifierClockArray(this, t.quantifier_clock_array_begin);
            Self::FreeCaptureClockArray(this, t.captures_clock_array_begin);
            if !(*this).only_captureless_lookbehinds_ {
                Self::FreeLookaroundClockArray(this, t.lookaround_clock_array_begin);
                Self::FreeLookaroundMatchIndexArray(this, t.lookaround_match_index_array_begin);
            }
        }
    }

    /// It is redundant to have two threads t, t0 execute at the same PC and
    /// consumed_since_last_quantifier values, because one of t, t0 matches iff the
    /// other does.  We can thus discard the one with lower priority.  We check
    /// whether a thread executed at some PC value by recording for every possible
    /// value of PC what the value of input_index_ was the last time a thread
    /// executed at PC. If a thread tries to continue execution at a PC value that
    /// we have seen before at the current input index, we abort it. (We execute
    /// threads with higher priority first, so the second thread is guaranteed to
    /// have lower priority.)
    ///
    /// Check whether we've seen an active thread with a given pc and
    /// consumed_since_last_quantifier value since the last increment of
    /// `input_index_`.
    #[inline]
    pub unsafe fn IsPcProcessed(
        this: *mut Self,
        pc: i32,
        consumed_since_last_quantifier: NfaInterpreter_InterpreterThread_ConsumedCharacter,
    ) -> bool {
        match consumed_since_last_quantifier {
            nfa_interpreter_interpreter_thread_consumed_character::DidConsume => {
                return (*(*this).pc_last_input_index_.op_index(pc as usize)).having_consumed_character
                    == (*this).input_index_;
            }
            nfa_interpreter_interpreter_thread_consumed_character::DidNotConsume => {
                return (*(*this).pc_last_input_index_.op_index(pc as usize)).not_having_consumed_character
                    == (*this).input_index_;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Mark a pc as having been processed since the last increment of
    /// `input_index_`.
    #[inline]
    pub unsafe fn MarkPcProcessed(
        this: *mut Self,
        pc: i32,
        consumed_since_last_quantifier: NfaInterpreter_InterpreterThread_ConsumedCharacter,
    ) {
        match consumed_since_last_quantifier {
            nfa_interpreter_interpreter_thread_consumed_character::DidConsume => {
                (*(*this).pc_last_input_index_.op_index(pc as usize)).having_consumed_character = (*this).input_index_;
            }
            nfa_interpreter_interpreter_thread_consumed_character::DidNotConsume => {
                (*(*this).pc_last_input_index_.op_index(pc as usize)).not_having_consumed_character =
                    (*this).input_index_;
            }
            _ => {}
        }
    }
}

impl NfaInterpreter<u8> {
    // Executes a bytecode program in breadth-first mode, without backtracking.
    // `Character` can be instantiated with `uint8_t` or `base::uc16` for one byte
    // or two byte input strings.
    //
    // In contrast to the backtracking implementation, this has linear time
    // complexity in the length of the input string. Breadth-first mode means
    // that threads are executed in lockstep with respect to their input
    // position, i.e. the threads share a common input index.  This is similar
    // to breadth-first simulation of a non-deterministic finite automaton (nfa),
    // hence the name of the class.
    //
    // To follow the semantics of a backtracking VM implementation, we have to be
    // careful about whether we stop execution when a thread executes ACCEPT.
    // For example, consider execution of the bytecode generated by the regexp
    //
    //   r = /abc|..|[a-c]{10,}/
    //
    // on input "abcccccccccccccc".  Clearly the three alternatives
    // - /abc/
    // - /../
    // - /[a-c]{10,}/
    // all match this input.  A backtracking implementation will report "abc" as
    // match, because it explores the first alternative before the others.
    //
    // However, if we execute breadth first, then we execute the 3 threads
    // - t1, which tries to match /abc/
    // - t2, which tries to match /../
    // - t3, which tries to match /[a-c]{10,}/
    // in lockstep i.e. by iterating over the input and feeding all threads one
    // character at a time.  t2 will execute an ACCEPT after two characters,
    // while t1 will only execute ACCEPT after three characters. Thus we find a
    // match for the second alternative before a match of the first alternative.
    //
    // This shows that we cannot always stop searching as soon as some thread t
    // executes ACCEPT:  If there is a thread u with higher priority than t, then
    // it must be finished first.  If u produces a match, then we can discard the
    // match of t because matches produced by threads with higher priority are
    // preferred over matches of threads with lower priority.  On the other hand,
    // we are allowed to abort all threads with lower priority than t if t
    // produces a match: Such threads can only produce worse matches.  In the
    // example above, we can abort t3 after two characters because of t2's match.
    //
    // Thus the interpreter keeps track of a priority-ordered list of threads.
    // If a thread ACCEPTs, all threads with lower priority are discarded, and
    // the search continues with the threads with higher priority.  If no threads
    // with high priority are left, we return the match that was produced by the
    // ACCEPTing thread with highest priority.
    //
    // The handling of lookarounds is split into two cases: either there are only
    // captureless lookbehinds, or other lookarounds are present (capturing and/or
    // lookaheads). The latter case require the
    // `experimental_regexp_engine_capture_group_opt` flag to be set. The bytecode
    // for both cases is similar, and the interpreter will choose which algorithm
    // to use when iterating over the bytecode in the constructor.
    //
    // In the first case (caputreless lookbehinds), the interpreter will run each
    // lookbehinds in a thread, in parrallel to the main expression, and those
    // threads will write into the `lookbehind_table_` when they find a match.
    //
    // In the second case, before running the main expression, the interpreter
    // builds a table indicating at each index of the input which lookaround does
    // match, therefore having a size of input_size x lookaround_count. It is
    // constructed before starting the search, by running each lookaround's
    // automaton independently on the whole input. Since a lookaround may depend
    // on others, it is imperative to run them in a correct order, starting from
    // those not containing any other. This order is inferred from the order in
    // which the lookarounds' automata appear in the bytecode. Once the table is
    // completed, the interpreter runs the main expression's bytecode to find a
    // match.
    //
    // The lookaround's automaton ends with the `WRITE_LOOKAROUND_TABLE`
    // instruction, setting the corresponding boolean of the lookaround table to
    // true. Since the compiler appends a /.*/ at the beginning of the
    // lookaround's automaton, the search starts with exactly one thread, and
    // destroys those after reaching the write instruction. To work on lookaheads,
    // they need to be ran in reverse, such that they end their match on the input
    // where they are required, and the compiler produces their automata reversed.
    //
    // Once the interpreter has found a match, it still needs to compute the
    // captures from groups within lookarounds. To achieve this, it runs each
    // lookaround's automaton on the index where it was matched, and recovers the
    // resulting capture groups. Once again, the lookarounds need to be run in a
    // particular order, from parents to children, such that the lookarounds
    // requiring other ones can add those to the list of lookarounds to capture.
    // Since the threads only retains the index where the lookaround matched,
    // lookbehinds need to be reversed. Again the compiler produces their automata
    // reversed.
    //
    // As the lookaround table construction and the capture require automata in
    // different directions, the compiler produces two automata per lookaround,
    // delimited by the `START_LOOKAROUND` and `END_LOOKAROUND` instructions, and
    // with the separation occurring right after the `WRITE_LOOKAROUND_TABLE`
    // instruction.

    #[inline]
    pub unsafe fn local_ctor_Isolate_ptr_CallOrigin_Tagged_TrustedByteArray__18e16(
        this: *mut Self,
        isolate: *mut Isolate,
        call_origin: RegExp_CallOrigin,
        bytecode: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
        register_count_per_match: i32,
        input: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        input_index: i32,
        zone: *mut Zone,
    ) {
        (*this).isolate_ = isolate;
        (*this).call_origin_ = call_origin;
        _ = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        (*this).bytecode_object_ = bytecode;
        (*this).bytecode_ = ToInstructionVector(bytecode, (*this).no_gc_).to_Vector_const_Instruction_Instruction();
        (*this).register_count_per_match_ = register_count_per_match;
        (*this).quantifier_count_ = 0;
        (*this).input_object_ = input;
        (*this).input_ = ToCharacterVector_u8(input, &raw const (*this).no_gc_);
        (*this).input_index_ = input_index;
        (*this).clock = 0;
        (*this).pc_last_input_index_ = base_Vector_02473::<NfaInterpreter_LastInputIndex<u8>>::new_T_usize(
            Zone::AllocateArray::<NfaInterpreter_LastInputIndex<u8>>(
                zone,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                    bytecode.op_arrow() as *const TrustedFixedArrayBase,
                )) as usize,
            ),
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                bytecode.op_arrow() as *const TrustedFixedArrayBase,
            )) as usize,
        );
        (*this).active_threads_ = ZoneList::<NfaInterpreter_InterpreterThread<u8>>::new_i32(0, zone);
        (*this).blocked_threads_ = ZoneList::<NfaInterpreter_InterpreterThread<u8>>::new_i32(0, zone);
        (*this).register_array_allocator_ = RecyclingZoneAllocator::<i32>::new(zone);
        (*this).lookaround_match_index_array_allocator_ =
            __Cr_optional_15d95::<RecyclingZoneAllocator<i32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        (*this).lookaround_clock_array_allocator_ =
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        (*this).quantifier_array_allocator_ =
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        (*this).capture_clock_array_allocator_ =
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        (*this).best_match_thread_ =
            __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u8>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        (*this).lookarounds_ = ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::new_i32(0, zone);
        (*this).lookaround_table_ = optional_ZoneVector_ZoneVector_bool::__Cr_new_nullopt_t_77985(nullopt);
        (*this).lookbehind_table_ =
            __Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_new_nullopt_t_9c70a(
                nullopt,
            );
        (*this).only_captureless_lookbehinds_ = true;
        (*this).reverse_ = false;
        (*this).current_lookaround_ = -1;
        (*this).filter_groups_pc_ = __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        (*this).zone_ = zone;
        // Iterate over the bytecode to find the PC of the filtering
        // instructions and lookarounds, and the number of quantifiers.
        let mut lookaround = __Cr_optional_15d95::<NfaInterpreter_LookaroundInfo<u8>>::__Cr_new_0c043();
        let mut in_lookaround = false;
        let mut lookaround_index: i32 = 0;
        let mut i: i32 = 0;
        while i < (*this).bytecode_.length().wrapping_sub(1) {
            let inst = (*this).bytecode_.op_index(i as usize);
            if (*inst).opcode == Instruction::START_LOOKAROUND {
                in_lookaround = true;
                // Stores the partial information for a lookaround. The rest will be
                // determined upon reaching a `WRITE_LOOKAROUND_TABLE` instruction.
                lookaround_index = (*(*inst).payload.lookaround()).index() as i32;
                __Cr_optional_15d95::<NfaInterpreter_LookaroundInfo<u8>>::__Cr_op_assign_T_444_1bbeb(
                    &raw mut lookaround,
                    NfaInterpreter_LookaroundInfo::<u8> {
                        match_pc: i,
                        capture_pc: -1,
                        type_: (*(*inst).payload.lookaround()).type_(),
                        _of: std::marker::PhantomData,
                    },
                );
                if (*(*inst).payload.lookaround()).type_() == Lookaround::LOOKAHEAD {
                    (*this).only_captureless_lookbehinds_ = false;
                }
            }
            if (*inst).opcode == Instruction::SET_REGISTER_TO_CP && in_lookaround {
                (*this).only_captureless_lookbehinds_ = false;
            }
            if (*inst).opcode == Instruction::WRITE_LOOKAROUND_TABLE {
                // Fills the current lookaround data.
                (*__Cr_optional_15d95::<NfaInterpreter_LookaroundInfo<u8>>::__Cr_op_arrow_020a9(&raw mut lookaround))
                    .capture_pc = i.wrapping_add(1);
                // Since the lookarounds are not in order in the `lookarounds_` array,
                // we first fill it until it has the correct size.
                while ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::length(&raw const (*this).lookarounds_)
                    <= lookaround_index
                {
                    ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::internal_Add_T_Zone_ptr_a1ac3(
                        &raw mut (*this).lookarounds_,
                        &NfaInterpreter_LookaroundInfo::<u8> {
                            match_pc: -1,
                            capture_pc: -1,
                            type_: Lookaround::LOOKBEHIND,
                            _of: std::marker::PhantomData,
                        },
                        (*this).zone_,
                    );
                }
                ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::Set(
                    &raw mut (*this).lookarounds_,
                    lookaround_index,
                    *__Cr_optional_15d95::<NfaInterpreter_LookaroundInfo<u8>>::__Cr_op_deref_67575(&raw mut lookaround),
                );
                lookaround = __Cr_optional_15d95::<NfaInterpreter_LookaroundInfo<u8>>::__Cr_new_0c043();
            }
            if (*inst).opcode == Instruction::END_LOOKAROUND {
                in_lookaround = false;
            }
            // The first `FILTER_*` instruction encountered is the start of the
            // `FILTER_*` section.
            if !(*this).filter_groups_pc_.base.base.base.base.base.__Cr_has_value_const_bef97()
                && Instruction::IsFilter(*inst)
            {
                (*this).filter_groups_pc_ = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(i);
            }
            if (*inst).opcode == Instruction::SET_QUANTIFIER_TO_CLOCK {
                (*this).quantifier_count_ =
                    (*this).quantifier_count_.max((*(*inst).payload.quantifier_id()).wrapping_add(1));
            }
            i = i.wrapping_add(1);
        }
        // Iniitializes the lookaround truth table and required allocators.
        if (*this).only_captureless_lookbehinds_ {
            __Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::emplace_i32_ref(
                &raw mut (*this).lookbehind_table_,
                &mut ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::length(&raw const (*this).lookarounds_),
                &raw mut (*this).zone_,
            );
            ZoneList::<bool>::AddBlock(
                __Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_op_arrow_92809(
                    &raw mut (*this).lookbehind_table_,
                ),
                false,
                ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::length(&raw const (*this).lookarounds_),
                (*this).zone_,
            );
        } else {
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::emplace_Zone_ptr_ref(
                &raw mut (*this).lookaround_clock_array_allocator_,
                &raw mut (*this).zone_,
            );
            __Cr_optional_15d95::<RecyclingZoneAllocator<i32>>::emplace_Zone_ptr_ref(
                &raw mut (*this).lookaround_match_index_array_allocator_,
                &raw mut (*this).zone_,
            );
            optional_ZoneVector_ZoneVector_bool::__Cr_emplace_Zone_ptr_ref_0_Zone_ptr_ref_467_96302(
                &raw mut (*this).lookaround_table_,
                &raw mut (*this).zone_,
            );
            let mut i =
                ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::length(&raw const (*this).lookarounds_).wrapping_sub(1);
            while i >= 0 {
                ZoneVector::<ZoneVector<bool>>::emplace_back_i32_Zone_ptr_ref(
                    optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(&raw mut (*this).lookaround_table_),
                    &mut (*this).input_.length().wrapping_add(1),
                    &raw mut (*this).zone_,
                );
                i = i.wrapping_sub(1);
            }
        }
        // Precomputes the memory consumption of a single thread, to be used by
        // `CheckMemoryConsumption()`.
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::emplace_Zone_ptr_ref(
                &raw mut (*this).quantifier_array_allocator_,
                &raw mut (*this).zone_,
            );
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::emplace_Zone_ptr_ref(
                &raw mut (*this).capture_clock_array_allocator_,
                &raw mut (*this).zone_,
            );
            // RegisterArray
            // QuantifierClockArray
            // CaptureClockArray
            // LookaroundClockArray
            // LookaroundMatchIndexArray
            (*this).memory_consumption_per_thread_ = ((*this).register_count_per_match_ as usize)
                .wrapping_mul(size_of::<i32>())
                .wrapping_add(((*this).quantifier_count_ as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add(((*this).register_count_per_match_ as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add(
                    (ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::length(&raw const (*this).lookarounds_) as usize)
                        .wrapping_mul(size_of::<usize>()),
                )
                .wrapping_add(
                    (ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::length(&raw const (*this).lookarounds_) as usize)
                        .wrapping_mul(size_of::<i32>()),
                )
                .wrapping_add(size_of::<NfaInterpreter_InterpreterThread<u8>>());
        }
        __Cr_fill_T_T_T_57_ecb6f::<NfaInterpreter_LastInputIndex<u8>>(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_LastInputIndex::<u8>::new(),
        );
    }

    /// Finds matches and writes their concatenated capture registers to
    /// `output_registers`.  `output_registers[i]` has to be valid for all i <
    /// output_register_count.  The search continues until all remaining matches
    /// have been found or there is no space left in `output_registers`.  Returns
    /// the number of matches found.
    #[inline]
    pub unsafe fn local_FindMatches_i32_ptr_i32_2160f(
        this: *mut Self,
        mut output_registers: *mut i32,
        output_register_count: i32,
    ) -> i32 {
        let max_match_num: i32 = rt::div(output_register_count, (*this).register_count_per_match_);
        if !(*this).only_captureless_lookbehinds_ {
            let mut err_code = Self::local_FillLookaroundTable_62d90(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        let mut match_num: i32 = 0;
        while match_num != max_match_num {
            let mut err_code = Self::local_FindNextMatch_9457c(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            if !Self::FoundMatch(this) {
                break;
            }
            let mut registers = base_Vector_02473::<i32>::new();
            err_code = Self::local_GetFilteredRegisters_InterpreterThread_Vector_i32_ref_acccb(
                this,
                *__Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u8>>::__Cr_op_deref_c7901(
                    &raw mut (*this).best_match_thread_,
                ),
                &raw mut registers,
            );
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            output_registers = __Cr_copy_T_T_T_128_8e2cf::<i32>(registers.begin(), registers.end(), output_registers);
            match_num = match_num.wrapping_add(1);
            let match_begin = *registers.op_index(0);
            let match_end = *registers.op_index(1);
            let match_length = match_end.wrapping_sub(match_begin);
            if match_length != 0 {
                Self::SetInputIndex(this, match_end);
            } else if match_end == (*this).input_.length() {
                // Zero-length match, input exhausted.
                Self::SetInputIndex(this, match_end);
                break;
            } else {
                // Zero-length match, more input.  We don't want to report more matches
                // here endlessly, so we advance by 1.
                Self::SetInputIndex(this, match_end.wrapping_add(1));
                // TODO(mbid,v8:10765): If we're in unicode mode, we have to advance to
                // the next codepoint, not to the next code unit. See also
                // `Utils::AdvanceStringIndex`.
            }
        }
        match_num
    }

    #[inline]
    pub unsafe fn local_FillLookaroundTable_62d90(this: *mut Self) -> i32 {
        if ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::is_empty(&raw const (*this).lookarounds_) {
            return RegExp::kInternalRegExpSuccess;
        }
        __Cr_fill_T_T_T_57_ecb6f::<NfaInterpreter_LastInputIndex<u8>>(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_LastInputIndex::<u8>::new(),
        );
        let old_input_index = (*this).input_index_;
        let mut i =
            ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::length(&raw const (*this).lookarounds_).wrapping_sub(1);
        while i >= 0 {
            // Clean up left-over data from last iteration.
            for t in rt::values(
                ZoneList::<NfaInterpreter_InterpreterThread<u8>>::begin(&raw mut (*this).blocked_threads_),
                ZoneList::<NfaInterpreter_InterpreterThread<u8>>::end(&raw mut (*this).blocked_threads_),
            ) {
                Self::DestroyThread(this, t);
            }
            ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Rewind(&raw mut (*this).blocked_threads_, 0);
            for t in rt::values(
                ZoneList::<NfaInterpreter_InterpreterThread<u8>>::begin(&raw mut (*this).active_threads_),
                ZoneList::<NfaInterpreter_InterpreterThread<u8>>::end(&raw mut (*this).active_threads_),
            ) {
                Self::DestroyThread(this, t);
            }
            ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Rewind(&raw mut (*this).active_threads_, 0);
            (*this).current_lookaround_ = i;
            (*this).reverse_ = (*ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::at(&raw const (*this).lookarounds_, i))
                .type_
                == Lookaround::LOOKAHEAD;
            (*this).input_index_ = if (*this).reverse_ { (*this).input_.length() } else { 0 };
            ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Add_InterpreterThread_ref(
                &raw mut (*this).active_threads_,
                &Self::NewEmptyThread(
                    this,
                    (*ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::at(&raw const (*this).lookarounds_, i)).match_pc,
                ),
                (*this).zone_,
            );
            let err_code = Self::local_RunActiveThreadsToEnd_b0561(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            i = i.wrapping_sub(1);
        }
        (*this).reverse_ = false;
        (*this).current_lookaround_ = -1;
        (*this).input_index_ = old_input_index;
        RegExp::kInternalRegExpSuccess
    }

    /// Update the capture groups for matched lookarounds.
    #[inline]
    pub unsafe fn local_FillLookaroundCaptures_InterpreterThread_ref_ba50b(
        this: *mut Self,
        main_thread: *mut NfaInterpreter_InterpreterThread<u8>,
    ) -> i32 {
        if ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::is_empty(&raw const (*this).lookarounds_) {
            return RegExp::kInternalRegExpSuccess;
        }
        // We need to capture the lookarounds from parents to childrens, since we
        // need the index on which the lookaround was matched, and those indexes are
        // computed when the parent expression is captured.
        let mut i: i32 = 0;
        while i < ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::length(&raw const (*this).lookarounds_) {
            'next: {
                if *Self::GetLookaroundMatchIndexArray(this, *main_thread).op_index(i as usize)
                    == kUndefinedMatchIndexValue
                {
                    break 'next;
                }
                let lookaround =
                    ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::op_index(&raw const (*this).lookarounds_, i);
                __Cr_fill_T_T_T_57_ecb6f::<NfaInterpreter_LastInputIndex<u8>>(
                    (*this).pc_last_input_index_.begin(),
                    (*this).pc_last_input_index_.end(),
                    &NfaInterpreter_LastInputIndex::<u8>::new(),
                );
                // Clean up left-over data from last iteration.
                for t in rt::values(
                    ZoneList::<NfaInterpreter_InterpreterThread<u8>>::begin(&raw mut (*this).blocked_threads_),
                    ZoneList::<NfaInterpreter_InterpreterThread<u8>>::end(&raw mut (*this).blocked_threads_),
                ) {
                    Self::DestroyThread(this, t);
                }
                ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Rewind(&raw mut (*this).blocked_threads_, 0);
                for t in rt::values(
                    ZoneList::<NfaInterpreter_InterpreterThread<u8>>::begin(&raw mut (*this).active_threads_),
                    ZoneList::<NfaInterpreter_InterpreterThread<u8>>::end(&raw mut (*this).active_threads_),
                ) {
                    Self::DestroyThread(this, t);
                }
                ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Rewind(&raw mut (*this).active_threads_, 0);
                __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u8>>::op_assign_nullopt_t(
                    &raw mut (*this).best_match_thread_,
                    nullopt,
                );
                (*this).reverse_ = (*lookaround).type_ == Lookaround::LOOKBEHIND;
                (*this).input_index_ = *Self::GetLookaroundMatchIndexArray(this, *main_thread).op_index(i as usize);
                // We reuse the same thread as initial thread, to avoid having to merge
                // the new `best_match_thread_` with the previous results.
                (*main_thread).pc = (*lookaround).capture_pc;
                (*main_thread).consumed_since_last_quantifier =
                    nfa_interpreter_interpreter_thread_consumed_character::DidConsume;
                ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Add_InterpreterThread_ref(
                    &raw mut (*this).active_threads_,
                    main_thread,
                    (*this).zone_,
                );
                let err_code = Self::local_RunActiveThreadsToEnd_b0561(this);
                if err_code != RegExp::kInternalRegExpSuccess {
                    return err_code;
                }
                // The lookaround has already been matched once on this position during
                // the match research.
                NfaInterpreter_InterpreterThread::<u8>::op_assign(
                    main_thread,
                    __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u8>>::__Cr_op_deref_c7901(
                        &raw mut (*this).best_match_thread_,
                    ),
                );
            }
            i = i.wrapping_add(1);
        }
        RegExp::kInternalRegExpSuccess
    }

    #[inline]
    pub unsafe fn local_RunActiveThreadsToEnd_b0561(this: *mut Self) -> i32 {
        // Run the initial thread, potentially forking new threads, until every
        // thread is blocked without further input.
        let error_code = Self::local_RunActiveThreads_74ee5(this);
        if error_code != RegExp::kInternalRegExpSuccess {
            return error_code;
        }
        // We stop if one of the following conditions hold:
        // - We have exhausted the entire input.
        // - We have found a match at some point, and there are no remaining
        //   threads with higher priority than the thread that produced the match.
        //   Threads with low priority have been aborted earlier, and the remaining
        //   threads are blocked here, so the latter simply means that
        //   `blocked_threads_` is empty.
        while if (*this).reverse_ {
            0 < (*this).input_index_ && (*this).input_index_ <= (*this).input_.length()
        } else {
            0 <= (*this).input_index_ && (*this).input_index_ < (*this).input_.length()
        } && !(Self::FoundMatch(this)
            && ZoneList::<NfaInterpreter_InterpreterThread<u8>>::is_empty(&raw const (*this).blocked_threads_))
        {
            if __optional_storage_base_ZoneList_bool::__Cr_has_value_const_8f61d(
                &raw const (*this).lookbehind_table_.base.base.base.base.base,
            ) {
                __Cr_fill_T_T_T_57_ecb6f::<bool>(ZoneList::<bool>::begin(__Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_op_arrow_92809(&raw mut (*this).lookbehind_table_)), ZoneList::<bool>::end(__Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_op_arrow_92809(&raw mut (*this).lookbehind_table_)), &false);
            }
            if (*this).reverse_ {
                (*this).input_index_ = (*this).input_index_.wrapping_sub(1);
            }
            let input_char = *(*this).input_.op_index((*this).input_index_ as usize) as u16;
            if !(*this).reverse_ {
                (*this).input_index_ = (*this).input_index_.wrapping_add(1);
            }
            if (*this).input_index_ % NfaInterpreter_RunActiveThreadsToEnd_kTicksBetweenInterruptHandling == 0 {
                let err_code = Self::local_HandleInterrupts_ab2a8(this);
                if err_code != RegExp::kInternalRegExpSuccess {
                    return err_code;
                }
            }
            // We unblock all blocked_threads_ by feeding them the input char.
            Self::FlushBlockedThreads(this, input_char);
            // Run all threads until they block or accept.
            let error_code = Self::local_RunActiveThreads_74ee5(this);
            if error_code != RegExp::kInternalRegExpSuccess {
                return error_code;
            }
        }
        RegExp::kInternalRegExpSuccess
    }

    /// Handles pending interrupts if there are any.  Returns
    /// RegExp::kInternalRegExpSuccess if execution can continue, and an error
    /// code otherwise.
    #[inline]
    pub unsafe fn local_HandleInterrupts_ab2a8(this: *mut Self) -> i32 {
        let mut check = StackLimitCheck::new((*this).isolate_);
        if (*this).call_origin_ == RegExp::kFromJs {
            // Direct calls from JavaScript can be interrupted in two ways:
            // 1. A real stack overflow, in which case we let the caller throw the
            //    exception.
            // 2. The stack guard was used to interrupt execution for another purpose,
            //    forcing the call through the runtime system.
            if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
                return RegExp::kInternalRegExpException;
            } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
                return RegExp::kInternalRegExpRetry;
            }
        } else {
            let _handles = rt::scoped(HandleScope::new((*this).isolate_));
            let bytecode_handle = DirectHandle::<TrustedByteArray>::internal_new_T_Isolate_ptr_439a9(
                (*this).bytecode_object_,
                (*this).isolate_,
            );
            let input_handle =
                DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9((*this).input_object_, (*this).isolate_);
            if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
                // We abort the interpreter now anyway, so gc can't invalidate any
                // pointers.
                Isolate::StackOverflow((*this).isolate_);
                return RegExp::kInternalRegExpException;
            } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
                // TODO(mbid): Is this really equivalent to whether the string is
                // one-byte or two-byte? A comment at the declaration of
                // IsOneByteRepresentationUnderneath says that this might fail for
                // external strings.
                let was_one_byte = String_::IsOneByteRepresentationUnderneath((*this).input_object_);
                let result = StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kAnyEffect,
                );
                if IsExceptionHole(result) {
                    return RegExp::kInternalRegExpException;
                }
                // If we changed between a LATIN1 and a UC16 string, we need to restart
                // regexp matching with the appropriate template instantiation of
                // RawMatch.
                if String_::IsOneByteRepresentationUnderneath(input_handle.internal_op_deref_const_6bcd5())
                    != was_one_byte
                {
                    return RegExp::kInternalRegExpRetry;
                }
                // Update objects and pointers in case they have changed during gc.
                (*this).bytecode_object_ = bytecode_handle.internal_op_deref_const_6bcd5();
                (*this).bytecode_ = ToInstructionVector((*this).bytecode_object_, (*this).no_gc_)
                    .to_Vector_const_Instruction_Instruction();
                (*this).input_object_ = input_handle.internal_op_deref_const_6bcd5();
                (*this).input_ = ToCharacterVector_u8((*this).input_object_, &raw const (*this).no_gc_);
            }
        }
        RegExp::kInternalRegExpSuccess
    }

    /// Find the next match and return the corresponding capture registers and
    /// write its capture registers to `best_match_thread_`.  The search starts
    /// at the current `input_index_`.  Returns RegExp::kInternalRegExpSuccess if
    /// execution could finish regularly (with or without a match) and an error
    /// code due to interrupt otherwise.
    #[inline]
    pub unsafe fn local_FindNextMatch_9457c(this: *mut Self) -> i32 {
        // TODO(mbid,v8:10765): Can we get around resetting `pc_last_input_index_`
        // here? As long as
        //
        //   pc_last_input_index_[pc] < input_index_
        //
        // for all possible program counters pc that are reachable without input
        // from pc = 0 and
        //
        //   pc_last_input_index_[k] <= input_index_
        //
        // for all k > 0 hold I think everything should be fine.  Maybe we can do
        // something about this in `SetInputIndex`.
        __Cr_fill_T_T_T_57_ecb6f::<NfaInterpreter_LastInputIndex<u8>>(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_LastInputIndex::<u8>::new(),
        );
        // Clean up left-over data from a previous call to FindNextMatch.
        for t in rt::values(
            ZoneList::<NfaInterpreter_InterpreterThread<u8>>::begin(&raw mut (*this).blocked_threads_),
            ZoneList::<NfaInterpreter_InterpreterThread<u8>>::end(&raw mut (*this).blocked_threads_),
        ) {
            Self::DestroyThread(this, t);
        }
        ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Rewind(&raw mut (*this).blocked_threads_, 0);
        for t in rt::values(
            ZoneList::<NfaInterpreter_InterpreterThread<u8>>::begin(&raw mut (*this).active_threads_),
            ZoneList::<NfaInterpreter_InterpreterThread<u8>>::end(&raw mut (*this).active_threads_),
        ) {
            Self::DestroyThread(this, t);
        }
        ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Rewind(&raw mut (*this).active_threads_, 0);
        if __Cr___optional_storage_base_InterpreterThread_c42cc::__Cr_has_value_const_8f61d(
            &raw const (*this).best_match_thread_.base.base.base.base.base,
        ) {
            Self::DestroyThread(
                this,
                *__Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u8>>::__Cr_op_deref_c7901(
                    &raw mut (*this).best_match_thread_,
                ),
            );
            __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u8>>::op_assign_nullopt_t(
                &raw mut (*this).best_match_thread_,
                nullopt,
            );
        }
        ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Add_InterpreterThread_ref(
            &raw mut (*this).active_threads_,
            &Self::NewEmptyThread(this, 0),
            (*this).zone_,
        );
        if (*this).only_captureless_lookbehinds_ {
            let mut i: i32 = 0;
            while i < ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::length(&raw const (*this).lookarounds_) {
                ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Add_InterpreterThread_ref(
                    &raw mut (*this).active_threads_,
                    &Self::NewEmptyThread(
                        this,
                        (*ZoneList::<NfaInterpreter_LookaroundInfo<u8>>::at(&raw const (*this).lookarounds_, i))
                            .match_pc,
                    ),
                    (*this).zone_,
                );
                i = i.wrapping_add(1);
            }
        }
        let err_code = Self::local_RunActiveThreadsToEnd_b0561(this);
        if err_code != RegExp::kInternalRegExpSuccess {
            return err_code;
        }
        RegExp::kInternalRegExpSuccess
    }

    /// Run an active thread `t` until it executes a CONSUME_RANGE or ACCEPT
    /// or RANGE_COUNT instruction, or its PC value was already processed.
    /// - If processing of `t` can't continue because of CONSUME_RANGE or
    ///   RANGE_COUNT, it is pushed on `blocked_threads_`.
    /// - If `t` executes ACCEPT, set `best_match` according to `t.match_begin` and
    ///   the current input index. All remaining `active_threads_` are discarded.
    #[inline]
    pub unsafe fn local_RunActiveThread_InterpreterThread_3e7a5(
        this: *mut Self,
        mut t: NfaInterpreter_InterpreterThread<u8>,
    ) -> i32 {
        loop {
            let _cmp = CmpGEImpl_i32_i32(t.pc, 0);
            rt::check!(_cmp, V8_Fatal, c"t.pc >= 0");
            let _cmp = CmpLTImpl_i32_usize(t.pc, (*this).bytecode_.size());
            rt::check!(_cmp, V8_Fatal, c"t.pc < bytecode_.size()");
            (*this).clock = (*this).clock.wrapping_add(1);
            // Since the clock is a `uint64_t`, it is almost guaranteed
            // not to overflow. An `uint64_t` being at least 64 bits, it
            // would take at least a hundred years to overflow if the clock was
            // incremented at each cycle of a 3 GHz processor.
            if Self::IsPcProcessed(this, t.pc, t.consumed_since_last_quantifier) {
                Self::DestroyThread(this, t);
                return RegExp::kInternalRegExpSuccess;
            }
            Self::MarkPcProcessed(this, t.pc, t.consumed_since_last_quantifier);
            let mut inst = *(*this).bytecode_.op_index(t.pc as usize);
            match inst.opcode {
                Instruction::CONSUME_RANGE | Instruction::RANGE_COUNT => {
                    ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Add_InterpreterThread_ref(
                        &raw mut (*this).blocked_threads_,
                        &raw const t,
                        (*this).zone_,
                    );
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::ASSERTION => {
                    if !SatisfiesAssertion_u8(*inst.payload.assertion_type(), (*this).input_, (*this).input_index_) {
                        Self::DestroyThread(this, t);
                        return RegExp::kInternalRegExpSuccess;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::FORK => {
                    let mut fork = Self::NewUninitializedThread(this, *inst.payload.pc());
                    fork.consumed_since_last_quantifier = t.consumed_since_last_quantifier;
                    let fork_registers = Self::GetRegisterArray(this, fork);
                    let t_registers = Self::GetRegisterArray(this, t);
                    __Cr_copy_T_T_T_128_8e2cf::<i32>(t_registers.begin(), t_registers.end(), fork_registers.begin());
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        let fork_quantifier_clocks = Self::GetQuantifierClockArray(this, fork);
                        let t_fork_quantifier_clocks = Self::GetQuantifierClockArray(this, t);
                        __Cr_copy_T_T_T_128_8e2cf::<usize>(
                            t_fork_quantifier_clocks.begin(),
                            t_fork_quantifier_clocks.end(),
                            fork_quantifier_clocks.begin(),
                        );
                        let fork_capture_clocks = Self::GetCaptureClockArray(this, fork);
                        let t_fork_capture_clocks = Self::GetCaptureClockArray(this, t);
                        __Cr_copy_T_T_T_128_8e2cf::<usize>(
                            t_fork_capture_clocks.begin(),
                            t_fork_capture_clocks.end(),
                            fork_capture_clocks.begin(),
                        );
                        if !(*this).only_captureless_lookbehinds_ {
                            let fork_lookaround_match_index = Self::GetLookaroundMatchIndexArray(this, fork);
                            let t_fork_lookaround_match_index = Self::GetLookaroundMatchIndexArray(this, t);
                            __Cr_copy_T_T_T_128_8e2cf::<i32>(
                                t_fork_lookaround_match_index.begin(),
                                t_fork_lookaround_match_index.end(),
                                fork_lookaround_match_index.begin(),
                            );
                            let fork_lookaround_clocks = Self::GetLookaroundClockArray(this, fork);
                            let t_fork_lookaround_clocks = Self::GetLookaroundClockArray(this, t);
                            __Cr_copy_T_T_T_128_8e2cf::<usize>(
                                t_fork_lookaround_clocks.begin(),
                                t_fork_lookaround_clocks.end(),
                                fork_lookaround_clocks.begin(),
                            );
                        }
                    }
                    ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Add_InterpreterThread_ref(
                        &raw mut (*this).active_threads_,
                        &raw const fork,
                        (*this).zone_,
                    );
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        let err_code = Self::CheckMemoryConsumption(this);
                        if err_code != RegExp::kInternalRegExpSuccess {
                            return err_code;
                        }
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::JMP => {
                    t.pc = *inst.payload.pc();
                }
                Instruction::ACCEPT => {
                    if __Cr___optional_storage_base_InterpreterThread_c42cc::__Cr_has_value_const_8f61d(
                        &raw const (*this).best_match_thread_.base.base.base.base.base,
                    ) {
                        Self::DestroyThread(
                            this,
                            *__Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u8>>::__Cr_op_deref_c7901(
                                &raw mut (*this).best_match_thread_,
                            ),
                        );
                    }
                    __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u8>>::op_assign_InterpreterThread_ref(
                        &raw mut (*this).best_match_thread_,
                        &raw mut t,
                    );
                    for s in rt::values(
                        ZoneList::<NfaInterpreter_InterpreterThread<u8>>::begin(&raw mut (*this).active_threads_),
                        ZoneList::<NfaInterpreter_InterpreterThread<u8>>::end(&raw mut (*this).active_threads_),
                    ) {
                        Self::DestroyThread(this, s);
                    }
                    ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Rewind(&raw mut (*this).active_threads_, 0);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::SET_QUANTIFIER_TO_CLOCK => {
                    *Self::GetQuantifierClockArray(this, t).op_index(*inst.payload.quantifier_id() as usize) =
                        (*this).clock;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::CLEAR_REGISTER => {
                    let _cmp = CmpLTImpl_u32_u32(
                        *inst.payload.register_index() as u32,
                        (*this).register_count_per_match_ as u32,
                    );
                    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *Self::GetRegisterArray(this, t).op_index(*inst.payload.register_index() as usize) =
                        kUndefinedRegisterValue;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::SET_REGISTER_TO_CP => {
                    let _cmp = CmpLTImpl_u32_u32(
                        *inst.payload.register_index() as u32,
                        (*this).register_count_per_match_ as u32,
                    );
                    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *Self::GetRegisterArray(this, t).op_index(*inst.payload.register_index() as usize) =
                        (*this).input_index_;
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        *Self::GetCaptureClockArray(this, t).op_index(*inst.payload.register_index() as usize) =
                            (*this).clock;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::FILTER_QUANTIFIER
                | Instruction::FILTER_GROUP
                | Instruction::FILTER_LOOKAROUND
                | Instruction::FILTER_CHILD => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                Instruction::BEGIN_LOOP => {
                    t.consumed_since_last_quantifier =
                        nfa_interpreter_interpreter_thread_consumed_character::DidNotConsume;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::END_LOOP => {
                    // If the thread did not consume any character during a whole
                    // quantifier iteration,then it must be destroyed, since quantifier
                    // repetitions are not allowed to match the empty string.
                    if t.consumed_since_last_quantifier
                        == nfa_interpreter_interpreter_thread_consumed_character::DidNotConsume
                    {
                        Self::DestroyThread(this, t);
                        return RegExp::kInternalRegExpSuccess;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::START_LOOKAROUND => {
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::END_LOOKAROUND => {
                    if __Cr___optional_storage_base_InterpreterThread_c42cc::__Cr_has_value_const_8f61d(
                        &raw const (*this).best_match_thread_.base.base.base.base.base,
                    ) {
                        Self::DestroyThread(
                            this,
                            *__Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u8>>::__Cr_op_deref_c7901(
                                &raw mut (*this).best_match_thread_,
                            ),
                        );
                    }
                    __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u8>>::op_assign_InterpreterThread_ref(
                        &raw mut (*this).best_match_thread_,
                        &raw mut t,
                    );
                    for s in rt::values(
                        ZoneList::<NfaInterpreter_InterpreterThread<u8>>::begin(&raw mut (*this).active_threads_),
                        ZoneList::<NfaInterpreter_InterpreterThread<u8>>::end(&raw mut (*this).active_threads_),
                    ) {
                        Self::DestroyThread(this, s);
                    }
                    ZoneList::<NfaInterpreter_InterpreterThread<u8>>::Rewind(&raw mut (*this).active_threads_, 0);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::WRITE_LOOKAROUND_TABLE => {
                    // Reaching this instruction means that the current lookaround thread
                    // has found a match and needs to be destroyed. Since the lookaround
                    // is verified at this position, we update the `lookaround_table_`.

                    if !(*this).only_captureless_lookbehinds_ {
                        let _cmp = CmpLTImpl_u32_usize(
                            (*this).current_lookaround_ as u32,
                            ZoneVector::<ZoneVector<bool>>::size(
                                optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(
                                    &raw mut (*this).lookaround_table_,
                                ),
                            ),
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(current_lookaround_)>>(current_lookaround_) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        *ZoneVector::<bool>::op_index(
                            ZoneVector::<ZoneVector<bool>>::op_index(
                                optional_ZoneVector_ZoneVector_bool::__Cr_op_deref_6c06b(
                                    &raw mut (*this).lookaround_table_,
                                ),
                                (*this).current_lookaround_ as usize,
                            ),
                            (*this).input_index_ as usize,
                        ) = true;
                    } else {
                        let _cmp = CmpLTImpl_u32_u32(
                            *inst.payload.lookaround_id() as u32,
                            ZoneList::<bool>::length(__Cr_optional_695cf::<
                                ZoneList<bool>,
                                __optional_move_base_ZoneList_bool_0,
                            >::__Cr_op_arrow_92809(
                                &raw mut (*this).lookbehind_table_
                            )) as u32,
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround_id)>>(inst.payload.lookaround_id) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        ZoneList::<bool>::Set(__Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_op_arrow_92809(&raw mut (*this).lookbehind_table_), *inst.payload.lookaround_id(), true);
                    }
                    Self::DestroyThread(this, t);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::READ_LOOKAROUND_TABLE => {
                    // Destroy the thread if the corresponding lookaround did or did not
                    // complete a match at the current position (depending on whether or
                    // not the lookaround is positive). The lookaround priority list
                    // ensures that all the relevant lookarounds has already been run.

                    if !(*this).only_captureless_lookbehinds_ {
                        let _cmp = CmpLTImpl_u32_usize(
                            (*inst.payload.lookaround()).index(),
                            ZoneVector::<ZoneVector<bool>>::size(
                                optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(
                                    &raw mut (*this).lookaround_table_,
                                ),
                            ),
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround.index())>>(inst.payload.lookaround.index()) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        if *ZoneVector::<bool>::op_index(
                            ZoneVector::<ZoneVector<bool>>::op_index(
                                optional_ZoneVector_ZoneVector_bool::__Cr_op_deref_6c06b(
                                    &raw mut (*this).lookaround_table_,
                                ),
                                (*inst.payload.lookaround()).index() as usize,
                            ),
                            (*this).input_index_ as usize,
                        ) != (*inst.payload.lookaround()).is_positive()
                        {
                            Self::DestroyThread(this, t);
                            return RegExp::kInternalRegExpSuccess;
                        }
                        // Store the match informations for positive lookarounds.
                        if (*inst.payload.lookaround()).is_positive() && !(*this).only_captureless_lookbehinds_ {
                            *Self::GetLookaroundClockArray(this, t)
                                .op_index((*inst.payload.lookaround()).index() as usize) = (*this).clock;
                            *Self::GetLookaroundMatchIndexArray(this, t)
                                .op_index((*inst.payload.lookaround()).index() as usize) = (*this).input_index_;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    } else {
                        let lookbehind_index = (*inst.payload.lookaround()).index() as i32;
                        let _cmp = CmpLTImpl_u32_u32(
                            lookbehind_index as u32,
                            ZoneList::<bool>::length(__Cr_optional_695cf::<
                                ZoneList<bool>,
                                __optional_move_base_ZoneList_bool_0,
                            >::__Cr_op_arrow_92809(
                                &raw mut (*this).lookbehind_table_
                            )) as u32,
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(lookbehind_index)>>(lookbehind_index) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        if *ZoneList::<bool>::at(__Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_op_arrow_92809(&raw mut (*this).lookbehind_table_), lookbehind_index) != (*inst.payload.lookaround()).is_positive() {
                            Self::DestroyThread(this, t);
                            return RegExp::kInternalRegExpSuccess;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    }
                }
                _ => {}
            }
        }
    }

    /// Run each active thread until it can't continue without further input.
    /// `active_threads_` is empty afterwards.  `blocked_threads_` are sorted from
    /// low to high priority.
    #[inline]
    pub unsafe fn local_RunActiveThreads_74ee5(this: *mut Self) -> i32 {
        while !ZoneList::<NfaInterpreter_InterpreterThread<u8>>::is_empty(&raw const (*this).active_threads_) {
            let err_code = Self::local_RunActiveThread_InterpreterThread_3e7a5(
                this,
                ZoneList::<NfaInterpreter_InterpreterThread<u8>>::RemoveLast(&raw mut (*this).active_threads_),
            );
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        RegExp::kInternalRegExpSuccess
    }

    #[inline]
    pub unsafe fn local_GetFilteredRegisters_InterpreterThread_Vector_i32_ref_acccb(
        this: *mut Self,
        mut main_thread: NfaInterpreter_InterpreterThread<u8>,
        filtered_registers: *mut base_Vector_02473<i32>,
    ) -> i32 {
        if !(*this).only_captureless_lookbehinds_ {
            let err_code = Self::local_FillLookaroundCaptures_InterpreterThread_ref_ba50b(this, &raw mut main_thread);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        let registers = Self::GetRegisterArray(this, main_thread);
        if (*this).filter_groups_pc_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *filtered_registers = base_Vector_02473::<i32>::new_T_usize(
                Self::NewRegisterArray(this, kUndefinedRegisterValue),
                (*this).register_count_per_match_ as usize,
            );
            *(*filtered_registers).op_index(0) = *registers.op_index(0);
            *(*filtered_registers).op_index(1) = *registers.op_index(1);
            *filtered_registers = FilterGroups::Filter(
                *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut (*this).filter_groups_pc_),
                Self::GetRegisterArray(this, main_thread),
                Self::GetQuantifierClockArray(this, main_thread),
                Self::GetCaptureClockArray(this, main_thread),
                if (*this).only_captureless_lookbehinds_ {
                    __Cr_optional_15d95::<base_Vector_02473<usize>>::__Cr_new_nullopt_t_7c9c5(nullopt)
                } else {
                    __Cr_optional_15d95::<base_Vector_02473<usize>>::__Cr_new_T_389_124fd(
                        Self::GetLookaroundClockArray(this, main_thread),
                    )
                },
                *filtered_registers,
                (*this).bytecode_,
                (*this).zone_,
            );
        } else {
            *filtered_registers = registers;
        }
        RegExp::kInternalRegExpSuccess
    }
}

impl NfaInterpreter<u16> {
    #[inline]
    pub unsafe fn local_ctor_Isolate_ptr_CallOrigin_Tagged_TrustedByteArray__fc4db(
        this: *mut Self,
        isolate: *mut Isolate,
        call_origin: RegExp_CallOrigin,
        bytecode: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
        register_count_per_match: i32,
        input: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        input_index: i32,
        zone: *mut Zone,
    ) {
        (*this).isolate_ = isolate;
        (*this).call_origin_ = call_origin;
        _ = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        (*this).bytecode_object_ = bytecode;
        (*this).bytecode_ = ToInstructionVector(bytecode, (*this).no_gc_).to_Vector_const_Instruction_Instruction();
        (*this).register_count_per_match_ = register_count_per_match;
        (*this).quantifier_count_ = 0;
        (*this).input_object_ = input;
        (*this).input_ = ToCharacterVector_u16(input, &raw const (*this).no_gc_);
        (*this).input_index_ = input_index;
        (*this).clock = 0;
        (*this).pc_last_input_index_ = base_Vector_02473::<NfaInterpreter_LastInputIndex<u16>>::new_T_usize(
            Zone::AllocateArray::<NfaInterpreter_LastInputIndex<u16>>(
                zone,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                    bytecode.op_arrow() as *const TrustedFixedArrayBase,
                )) as usize,
            ),
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                bytecode.op_arrow() as *const TrustedFixedArrayBase,
            )) as usize,
        );
        (*this).active_threads_ = ZoneList::<NfaInterpreter_InterpreterThread<u16>>::new_i32(0, zone);
        (*this).blocked_threads_ = ZoneList::<NfaInterpreter_InterpreterThread<u16>>::new_i32(0, zone);
        (*this).register_array_allocator_ = RecyclingZoneAllocator::<i32>::new(zone);
        (*this).lookaround_match_index_array_allocator_ =
            __Cr_optional_15d95::<RecyclingZoneAllocator<i32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        (*this).lookaround_clock_array_allocator_ =
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        (*this).quantifier_array_allocator_ =
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        (*this).capture_clock_array_allocator_ =
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        (*this).best_match_thread_ =
            __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u16>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        (*this).lookarounds_ = ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::new_i32(0, zone);
        (*this).lookaround_table_ = optional_ZoneVector_ZoneVector_bool::__Cr_new_nullopt_t_77985(nullopt);
        (*this).lookbehind_table_ =
            __Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_new_nullopt_t_9c70a(
                nullopt,
            );
        (*this).only_captureless_lookbehinds_ = true;
        (*this).reverse_ = false;
        (*this).current_lookaround_ = -1;
        (*this).filter_groups_pc_ = __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        (*this).zone_ = zone;
        // Iterate over the bytecode to find the PC of the filtering
        // instructions and lookarounds, and the number of quantifiers.
        let mut lookaround = __Cr_optional_15d95::<NfaInterpreter_LookaroundInfo<u16>>::__Cr_new_0c043();
        let mut in_lookaround = false;
        let mut lookaround_index: i32 = 0;
        let mut i: i32 = 0;
        while i < (*this).bytecode_.length().wrapping_sub(1) {
            let inst = (*this).bytecode_.op_index(i as usize);
            if (*inst).opcode == Instruction::START_LOOKAROUND {
                in_lookaround = true;
                // Stores the partial information for a lookaround. The rest will be
                // determined upon reaching a `WRITE_LOOKAROUND_TABLE` instruction.
                lookaround_index = (*(*inst).payload.lookaround()).index() as i32;
                __Cr_optional_15d95::<NfaInterpreter_LookaroundInfo<u16>>::__Cr_op_assign_T_444_1bbeb(
                    &raw mut lookaround,
                    NfaInterpreter_LookaroundInfo::<u16> {
                        match_pc: i,
                        capture_pc: -1,
                        type_: (*(*inst).payload.lookaround()).type_(),
                        _of: std::marker::PhantomData,
                    },
                );
                if (*(*inst).payload.lookaround()).type_() == Lookaround::LOOKAHEAD {
                    (*this).only_captureless_lookbehinds_ = false;
                }
            }
            if (*inst).opcode == Instruction::SET_REGISTER_TO_CP && in_lookaround {
                (*this).only_captureless_lookbehinds_ = false;
            }
            if (*inst).opcode == Instruction::WRITE_LOOKAROUND_TABLE {
                // Fills the current lookaround data.
                (*__Cr_optional_15d95::<NfaInterpreter_LookaroundInfo<u16>>::__Cr_op_arrow_020a9(
                    &raw mut lookaround,
                ))
                .capture_pc = i.wrapping_add(1);
                // Since the lookarounds are not in order in the `lookarounds_` array,
                // we first fill it until it has the correct size.
                while ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::length(&raw const (*this).lookarounds_)
                    <= lookaround_index
                {
                    ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::internal_Add_T_Zone_ptr_a1ac3(
                        &raw mut (*this).lookarounds_,
                        &NfaInterpreter_LookaroundInfo::<u16> {
                            match_pc: -1,
                            capture_pc: -1,
                            type_: Lookaround::LOOKBEHIND,
                            _of: std::marker::PhantomData,
                        },
                        (*this).zone_,
                    );
                }
                ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::Set(
                    &raw mut (*this).lookarounds_,
                    lookaround_index,
                    *__Cr_optional_15d95::<NfaInterpreter_LookaroundInfo<u16>>::__Cr_op_deref_67575(
                        &raw mut lookaround,
                    ),
                );
                lookaround = __Cr_optional_15d95::<NfaInterpreter_LookaroundInfo<u16>>::__Cr_new_0c043();
            }
            if (*inst).opcode == Instruction::END_LOOKAROUND {
                in_lookaround = false;
            }
            // The first `FILTER_*` instruction encountered is the start of the
            // `FILTER_*` section.
            if !(*this).filter_groups_pc_.base.base.base.base.base.__Cr_has_value_const_bef97()
                && Instruction::IsFilter(*inst)
            {
                (*this).filter_groups_pc_ = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(i);
            }
            if (*inst).opcode == Instruction::SET_QUANTIFIER_TO_CLOCK {
                (*this).quantifier_count_ =
                    (*this).quantifier_count_.max((*(*inst).payload.quantifier_id()).wrapping_add(1));
            }
            i = i.wrapping_add(1);
        }
        // Iniitializes the lookaround truth table and required allocators.
        if (*this).only_captureless_lookbehinds_ {
            __Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::emplace_i32_ref(
                &raw mut (*this).lookbehind_table_,
                &mut ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::length(&raw const (*this).lookarounds_),
                &raw mut (*this).zone_,
            );
            ZoneList::<bool>::AddBlock(
                __Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_op_arrow_92809(
                    &raw mut (*this).lookbehind_table_,
                ),
                false,
                ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::length(&raw const (*this).lookarounds_),
                (*this).zone_,
            );
        } else {
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::emplace_Zone_ptr_ref(
                &raw mut (*this).lookaround_clock_array_allocator_,
                &raw mut (*this).zone_,
            );
            __Cr_optional_15d95::<RecyclingZoneAllocator<i32>>::emplace_Zone_ptr_ref(
                &raw mut (*this).lookaround_match_index_array_allocator_,
                &raw mut (*this).zone_,
            );
            optional_ZoneVector_ZoneVector_bool::__Cr_emplace_Zone_ptr_ref_0_Zone_ptr_ref_467_96302(
                &raw mut (*this).lookaround_table_,
                &raw mut (*this).zone_,
            );
            let mut i =
                ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::length(&raw const (*this).lookarounds_).wrapping_sub(1);
            while i >= 0 {
                ZoneVector::<ZoneVector<bool>>::emplace_back_i32_Zone_ptr_ref(
                    optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(&raw mut (*this).lookaround_table_),
                    &mut (*this).input_.length().wrapping_add(1),
                    &raw mut (*this).zone_,
                );
                i = i.wrapping_sub(1);
            }
        }
        // Precomputes the memory consumption of a single thread, to be used by
        // `CheckMemoryConsumption()`.
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::emplace_Zone_ptr_ref(
                &raw mut (*this).quantifier_array_allocator_,
                &raw mut (*this).zone_,
            );
            __Cr_optional_15d95::<RecyclingZoneAllocator<usize>>::emplace_Zone_ptr_ref(
                &raw mut (*this).capture_clock_array_allocator_,
                &raw mut (*this).zone_,
            );
            // RegisterArray
            // QuantifierClockArray
            // CaptureClockArray
            // LookaroundClockArray
            // LookaroundMatchIndexArray
            (*this).memory_consumption_per_thread_ = ((*this).register_count_per_match_ as usize)
                .wrapping_mul(size_of::<i32>())
                .wrapping_add(((*this).quantifier_count_ as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add(((*this).register_count_per_match_ as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add(
                    (ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::length(&raw const (*this).lookarounds_) as usize)
                        .wrapping_mul(size_of::<usize>()),
                )
                .wrapping_add(
                    (ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::length(&raw const (*this).lookarounds_) as usize)
                        .wrapping_mul(size_of::<i32>()),
                )
                .wrapping_add(size_of::<NfaInterpreter_InterpreterThread<u16>>());
        }
        __Cr_fill_T_T_T_57_ecb6f::<NfaInterpreter_LastInputIndex<u16>>(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_LastInputIndex::<u16>::new(),
        );
    }

    #[inline]
    pub unsafe fn local_FindMatches_i32_ptr_i32_1f126(
        this: *mut Self,
        mut output_registers: *mut i32,
        output_register_count: i32,
    ) -> i32 {
        let max_match_num: i32 = rt::div(output_register_count, (*this).register_count_per_match_);
        if !(*this).only_captureless_lookbehinds_ {
            let mut err_code = Self::local_FillLookaroundTable_656cb(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        let mut match_num: i32 = 0;
        while match_num != max_match_num {
            let mut err_code = Self::local_FindNextMatch_cd9fa(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            if !Self::FoundMatch(this) {
                break;
            }
            let mut registers = base_Vector_02473::<i32>::new();
            err_code = Self::local_GetFilteredRegisters_InterpreterThread_Vector_i32_ref_10179(
                this,
                *__Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u16>>::__Cr_op_deref_c7901(
                    &raw mut (*this).best_match_thread_,
                ),
                &raw mut registers,
            );
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            output_registers = __Cr_copy_T_T_T_128_8e2cf::<i32>(registers.begin(), registers.end(), output_registers);
            match_num = match_num.wrapping_add(1);
            let match_begin = *registers.op_index(0);
            let match_end = *registers.op_index(1);
            let match_length = match_end.wrapping_sub(match_begin);
            if match_length != 0 {
                Self::SetInputIndex(this, match_end);
            } else if match_end == (*this).input_.length() {
                // Zero-length match, input exhausted.
                Self::SetInputIndex(this, match_end);
                break;
            } else {
                // Zero-length match, more input.  We don't want to report more matches
                // here endlessly, so we advance by 1.
                Self::SetInputIndex(this, match_end.wrapping_add(1));
                // TODO(mbid,v8:10765): If we're in unicode mode, we have to advance to
                // the next codepoint, not to the next code unit. See also
                // `Utils::AdvanceStringIndex`.
            }
        }
        match_num
    }

    #[inline]
    pub unsafe fn local_FillLookaroundTable_656cb(this: *mut Self) -> i32 {
        if ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::is_empty(&raw const (*this).lookarounds_) {
            return RegExp::kInternalRegExpSuccess;
        }
        __Cr_fill_T_T_T_57_ecb6f::<NfaInterpreter_LastInputIndex<u16>>(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_LastInputIndex::<u16>::new(),
        );
        let old_input_index = (*this).input_index_;
        let mut i =
            ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::length(&raw const (*this).lookarounds_).wrapping_sub(1);
        while i >= 0 {
            // Clean up left-over data from last iteration.
            for t in rt::values(
                ZoneList::<NfaInterpreter_InterpreterThread<u16>>::begin(&raw mut (*this).blocked_threads_),
                ZoneList::<NfaInterpreter_InterpreterThread<u16>>::end(&raw mut (*this).blocked_threads_),
            ) {
                Self::DestroyThread(this, t);
            }
            ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Rewind(&raw mut (*this).blocked_threads_, 0);
            for t in rt::values(
                ZoneList::<NfaInterpreter_InterpreterThread<u16>>::begin(&raw mut (*this).active_threads_),
                ZoneList::<NfaInterpreter_InterpreterThread<u16>>::end(&raw mut (*this).active_threads_),
            ) {
                Self::DestroyThread(this, t);
            }
            ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Rewind(&raw mut (*this).active_threads_, 0);
            (*this).current_lookaround_ = i;
            (*this).reverse_ =
                (*ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::at(&raw const (*this).lookarounds_, i)).type_
                    == Lookaround::LOOKAHEAD;
            (*this).input_index_ = if (*this).reverse_ { (*this).input_.length() } else { 0 };
            ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Add_InterpreterThread_ref(
                &raw mut (*this).active_threads_,
                &Self::NewEmptyThread(
                    this,
                    (*ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::at(&raw const (*this).lookarounds_, i)).match_pc,
                ),
                (*this).zone_,
            );
            let err_code = Self::local_RunActiveThreadsToEnd_51819(this);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
            i = i.wrapping_sub(1);
        }
        (*this).reverse_ = false;
        (*this).current_lookaround_ = -1;
        (*this).input_index_ = old_input_index;
        RegExp::kInternalRegExpSuccess
    }

    #[inline]
    pub unsafe fn local_FillLookaroundCaptures_InterpreterThread_ref_a0a5e(
        this: *mut Self,
        main_thread: *mut NfaInterpreter_InterpreterThread<u16>,
    ) -> i32 {
        if ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::is_empty(&raw const (*this).lookarounds_) {
            return RegExp::kInternalRegExpSuccess;
        }
        // We need to capture the lookarounds from parents to childrens, since we
        // need the index on which the lookaround was matched, and those indexes are
        // computed when the parent expression is captured.
        let mut i: i32 = 0;
        while i < ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::length(&raw const (*this).lookarounds_) {
            'next: {
                if *Self::GetLookaroundMatchIndexArray(this, *main_thread).op_index(i as usize)
                    == kUndefinedMatchIndexValue
                {
                    break 'next;
                }
                let lookaround =
                    ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::op_index(&raw const (*this).lookarounds_, i);
                __Cr_fill_T_T_T_57_ecb6f::<NfaInterpreter_LastInputIndex<u16>>(
                    (*this).pc_last_input_index_.begin(),
                    (*this).pc_last_input_index_.end(),
                    &NfaInterpreter_LastInputIndex::<u16>::new(),
                );
                // Clean up left-over data from last iteration.
                for t in rt::values(
                    ZoneList::<NfaInterpreter_InterpreterThread<u16>>::begin(&raw mut (*this).blocked_threads_),
                    ZoneList::<NfaInterpreter_InterpreterThread<u16>>::end(&raw mut (*this).blocked_threads_),
                ) {
                    Self::DestroyThread(this, t);
                }
                ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Rewind(&raw mut (*this).blocked_threads_, 0);
                for t in rt::values(
                    ZoneList::<NfaInterpreter_InterpreterThread<u16>>::begin(&raw mut (*this).active_threads_),
                    ZoneList::<NfaInterpreter_InterpreterThread<u16>>::end(&raw mut (*this).active_threads_),
                ) {
                    Self::DestroyThread(this, t);
                }
                ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Rewind(&raw mut (*this).active_threads_, 0);
                __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u16>>::op_assign_nullopt_t(
                    &raw mut (*this).best_match_thread_,
                    nullopt,
                );
                (*this).reverse_ = (*lookaround).type_ == Lookaround::LOOKBEHIND;
                (*this).input_index_ = *Self::GetLookaroundMatchIndexArray(this, *main_thread).op_index(i as usize);
                // We reuse the same thread as initial thread, to avoid having to merge
                // the new `best_match_thread_` with the previous results.
                (*main_thread).pc = (*lookaround).capture_pc;
                (*main_thread).consumed_since_last_quantifier =
                    nfa_interpreter_interpreter_thread_consumed_character::DidConsume;
                ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Add_InterpreterThread_ref(
                    &raw mut (*this).active_threads_,
                    main_thread,
                    (*this).zone_,
                );
                let err_code = Self::local_RunActiveThreadsToEnd_51819(this);
                if err_code != RegExp::kInternalRegExpSuccess {
                    return err_code;
                }
                // The lookaround has already been matched once on this position during
                // the match research.
                NfaInterpreter_InterpreterThread::<u16>::op_assign(
                    main_thread,
                    __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u16>>::__Cr_op_deref_c7901(
                        &raw mut (*this).best_match_thread_,
                    ),
                );
            }
            i = i.wrapping_add(1);
        }
        RegExp::kInternalRegExpSuccess
    }

    #[inline]
    pub unsafe fn local_RunActiveThreadsToEnd_51819(this: *mut Self) -> i32 {
        // Run the initial thread, potentially forking new threads, until every
        // thread is blocked without further input.
        let error_code = Self::local_RunActiveThreads_8c0a4(this);
        if error_code != RegExp::kInternalRegExpSuccess {
            return error_code;
        }
        // We stop if one of the following conditions hold:
        // - We have exhausted the entire input.
        // - We have found a match at some point, and there are no remaining
        //   threads with higher priority than the thread that produced the match.
        //   Threads with low priority have been aborted earlier, and the remaining
        //   threads are blocked here, so the latter simply means that
        //   `blocked_threads_` is empty.
        while if (*this).reverse_ {
            0 < (*this).input_index_ && (*this).input_index_ <= (*this).input_.length()
        } else {
            0 <= (*this).input_index_ && (*this).input_index_ < (*this).input_.length()
        } && !(Self::FoundMatch(this)
            && ZoneList::<NfaInterpreter_InterpreterThread<u16>>::is_empty(&raw const (*this).blocked_threads_))
        {
            if __optional_storage_base_ZoneList_bool::__Cr_has_value_const_8f61d(
                &raw const (*this).lookbehind_table_.base.base.base.base.base,
            ) {
                __Cr_fill_T_T_T_57_ecb6f::<bool>(ZoneList::<bool>::begin(__Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_op_arrow_92809(&raw mut (*this).lookbehind_table_)), ZoneList::<bool>::end(__Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_op_arrow_92809(&raw mut (*this).lookbehind_table_)), &false);
            }
            if (*this).reverse_ {
                (*this).input_index_ = (*this).input_index_.wrapping_sub(1);
            }
            let input_char = *(*this).input_.op_index((*this).input_index_ as usize);
            if !(*this).reverse_ {
                (*this).input_index_ = (*this).input_index_.wrapping_add(1);
            }
            if (*this).input_index_ % NfaInterpreter_RunActiveThreadsToEnd_kTicksBetweenInterruptHandling == 0 {
                let err_code = Self::local_HandleInterrupts_3a59c(this);
                if err_code != RegExp::kInternalRegExpSuccess {
                    return err_code;
                }
            }
            // We unblock all blocked_threads_ by feeding them the input char.
            Self::FlushBlockedThreads(this, input_char);
            // Run all threads until they block or accept.
            let error_code = Self::local_RunActiveThreads_8c0a4(this);
            if error_code != RegExp::kInternalRegExpSuccess {
                return error_code;
            }
        }
        RegExp::kInternalRegExpSuccess
    }

    #[inline]
    pub unsafe fn local_HandleInterrupts_3a59c(this: *mut Self) -> i32 {
        let mut check = StackLimitCheck::new((*this).isolate_);
        if (*this).call_origin_ == RegExp::kFromJs {
            // Direct calls from JavaScript can be interrupted in two ways:
            // 1. A real stack overflow, in which case we let the caller throw the
            //    exception.
            // 2. The stack guard was used to interrupt execution for another purpose,
            //    forcing the call through the runtime system.
            if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
                return RegExp::kInternalRegExpException;
            } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
                return RegExp::kInternalRegExpRetry;
            }
        } else {
            let _handles = rt::scoped(HandleScope::new((*this).isolate_));
            let bytecode_handle = DirectHandle::<TrustedByteArray>::internal_new_T_Isolate_ptr_439a9(
                (*this).bytecode_object_,
                (*this).isolate_,
            );
            let input_handle =
                DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9((*this).input_object_, (*this).isolate_);
            if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
                // We abort the interpreter now anyway, so gc can't invalidate any
                // pointers.
                Isolate::StackOverflow((*this).isolate_);
                return RegExp::kInternalRegExpException;
            } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
                // TODO(mbid): Is this really equivalent to whether the string is
                // one-byte or two-byte? A comment at the declaration of
                // IsOneByteRepresentationUnderneath says that this might fail for
                // external strings.
                let was_one_byte = String_::IsOneByteRepresentationUnderneath((*this).input_object_);
                let result = StackGuard::HandleInterrupts(
                    Isolate::stack_guard((*this).isolate_),
                    stack_guard_interrupt_level::kAnyEffect,
                );
                if IsExceptionHole(result) {
                    return RegExp::kInternalRegExpException;
                }
                // If we changed between a LATIN1 and a UC16 string, we need to restart
                // regexp matching with the appropriate template instantiation of
                // RawMatch.
                if String_::IsOneByteRepresentationUnderneath(input_handle.internal_op_deref_const_6bcd5())
                    != was_one_byte
                {
                    return RegExp::kInternalRegExpRetry;
                }
                // Update objects and pointers in case they have changed during gc.
                (*this).bytecode_object_ = bytecode_handle.internal_op_deref_const_6bcd5();
                (*this).bytecode_ = ToInstructionVector((*this).bytecode_object_, (*this).no_gc_)
                    .to_Vector_const_Instruction_Instruction();
                (*this).input_object_ = input_handle.internal_op_deref_const_6bcd5();
                (*this).input_ = ToCharacterVector_u16((*this).input_object_, &raw const (*this).no_gc_);
            }
        }
        RegExp::kInternalRegExpSuccess
    }

    #[inline]
    pub unsafe fn local_FindNextMatch_cd9fa(this: *mut Self) -> i32 {
        // TODO(mbid,v8:10765): Can we get around resetting `pc_last_input_index_`
        // here? As long as
        //
        //   pc_last_input_index_[pc] < input_index_
        //
        // for all possible program counters pc that are reachable without input
        // from pc = 0 and
        //
        //   pc_last_input_index_[k] <= input_index_
        //
        // for all k > 0 hold I think everything should be fine.  Maybe we can do
        // something about this in `SetInputIndex`.
        __Cr_fill_T_T_T_57_ecb6f::<NfaInterpreter_LastInputIndex<u16>>(
            (*this).pc_last_input_index_.begin(),
            (*this).pc_last_input_index_.end(),
            &NfaInterpreter_LastInputIndex::<u16>::new(),
        );
        // Clean up left-over data from a previous call to FindNextMatch.
        for t in rt::values(
            ZoneList::<NfaInterpreter_InterpreterThread<u16>>::begin(&raw mut (*this).blocked_threads_),
            ZoneList::<NfaInterpreter_InterpreterThread<u16>>::end(&raw mut (*this).blocked_threads_),
        ) {
            Self::DestroyThread(this, t);
        }
        ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Rewind(&raw mut (*this).blocked_threads_, 0);
        for t in rt::values(
            ZoneList::<NfaInterpreter_InterpreterThread<u16>>::begin(&raw mut (*this).active_threads_),
            ZoneList::<NfaInterpreter_InterpreterThread<u16>>::end(&raw mut (*this).active_threads_),
        ) {
            Self::DestroyThread(this, t);
        }
        ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Rewind(&raw mut (*this).active_threads_, 0);
        if __Cr___optional_storage_base_InterpreterThread_cefc9::__Cr_has_value_const_8f61d(
            &raw const (*this).best_match_thread_.base.base.base.base.base,
        ) {
            Self::DestroyThread(
                this,
                *__Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u16>>::__Cr_op_deref_c7901(
                    &raw mut (*this).best_match_thread_,
                ),
            );
            __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u16>>::op_assign_nullopt_t(
                &raw mut (*this).best_match_thread_,
                nullopt,
            );
        }
        ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Add_InterpreterThread_ref(
            &raw mut (*this).active_threads_,
            &Self::NewEmptyThread(this, 0),
            (*this).zone_,
        );
        if (*this).only_captureless_lookbehinds_ {
            let mut i: i32 = 0;
            while i < ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::length(&raw const (*this).lookarounds_) {
                ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Add_InterpreterThread_ref(
                    &raw mut (*this).active_threads_,
                    &Self::NewEmptyThread(
                        this,
                        (*ZoneList::<NfaInterpreter_LookaroundInfo<u16>>::at(&raw const (*this).lookarounds_, i))
                            .match_pc,
                    ),
                    (*this).zone_,
                );
                i = i.wrapping_add(1);
            }
        }
        let err_code = Self::local_RunActiveThreadsToEnd_51819(this);
        if err_code != RegExp::kInternalRegExpSuccess {
            return err_code;
        }
        RegExp::kInternalRegExpSuccess
    }

    #[inline]
    pub unsafe fn local_RunActiveThread_InterpreterThread_f1c31(
        this: *mut Self,
        mut t: NfaInterpreter_InterpreterThread<u16>,
    ) -> i32 {
        loop {
            let _cmp = CmpGEImpl_i32_i32(t.pc, 0);
            rt::check!(_cmp, V8_Fatal, c"t.pc >= 0");
            let _cmp = CmpLTImpl_i32_usize(t.pc, (*this).bytecode_.size());
            rt::check!(_cmp, V8_Fatal, c"t.pc < bytecode_.size()");
            (*this).clock = (*this).clock.wrapping_add(1);
            // Since the clock is a `uint64_t`, it is almost guaranteed
            // not to overflow. An `uint64_t` being at least 64 bits, it
            // would take at least a hundred years to overflow if the clock was
            // incremented at each cycle of a 3 GHz processor.
            if Self::IsPcProcessed(this, t.pc, t.consumed_since_last_quantifier) {
                Self::DestroyThread(this, t);
                return RegExp::kInternalRegExpSuccess;
            }
            Self::MarkPcProcessed(this, t.pc, t.consumed_since_last_quantifier);
            let mut inst = *(*this).bytecode_.op_index(t.pc as usize);
            match inst.opcode {
                Instruction::CONSUME_RANGE | Instruction::RANGE_COUNT => {
                    ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Add_InterpreterThread_ref(
                        &raw mut (*this).blocked_threads_,
                        &raw const t,
                        (*this).zone_,
                    );
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::ASSERTION => {
                    if !SatisfiesAssertion_u16(*inst.payload.assertion_type(), (*this).input_, (*this).input_index_) {
                        Self::DestroyThread(this, t);
                        return RegExp::kInternalRegExpSuccess;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::FORK => {
                    let mut fork = Self::NewUninitializedThread(this, *inst.payload.pc());
                    fork.consumed_since_last_quantifier = t.consumed_since_last_quantifier;
                    let fork_registers = Self::GetRegisterArray(this, fork);
                    let t_registers = Self::GetRegisterArray(this, t);
                    __Cr_copy_T_T_T_128_8e2cf::<i32>(t_registers.begin(), t_registers.end(), fork_registers.begin());
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        let fork_quantifier_clocks = Self::GetQuantifierClockArray(this, fork);
                        let t_fork_quantifier_clocks = Self::GetQuantifierClockArray(this, t);
                        __Cr_copy_T_T_T_128_8e2cf::<usize>(
                            t_fork_quantifier_clocks.begin(),
                            t_fork_quantifier_clocks.end(),
                            fork_quantifier_clocks.begin(),
                        );
                        let fork_capture_clocks = Self::GetCaptureClockArray(this, fork);
                        let t_fork_capture_clocks = Self::GetCaptureClockArray(this, t);
                        __Cr_copy_T_T_T_128_8e2cf::<usize>(
                            t_fork_capture_clocks.begin(),
                            t_fork_capture_clocks.end(),
                            fork_capture_clocks.begin(),
                        );
                        if !(*this).only_captureless_lookbehinds_ {
                            let fork_lookaround_match_index = Self::GetLookaroundMatchIndexArray(this, fork);
                            let t_fork_lookaround_match_index = Self::GetLookaroundMatchIndexArray(this, t);
                            __Cr_copy_T_T_T_128_8e2cf::<i32>(
                                t_fork_lookaround_match_index.begin(),
                                t_fork_lookaround_match_index.end(),
                                fork_lookaround_match_index.begin(),
                            );
                            let fork_lookaround_clocks = Self::GetLookaroundClockArray(this, fork);
                            let t_fork_lookaround_clocks = Self::GetLookaroundClockArray(this, t);
                            __Cr_copy_T_T_T_128_8e2cf::<usize>(
                                t_fork_lookaround_clocks.begin(),
                                t_fork_lookaround_clocks.end(),
                                fork_lookaround_clocks.begin(),
                            );
                        }
                    }
                    ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Add_InterpreterThread_ref(
                        &raw mut (*this).active_threads_,
                        &raw const fork,
                        (*this).zone_,
                    );
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        let err_code = Self::CheckMemoryConsumption(this);
                        if err_code != RegExp::kInternalRegExpSuccess {
                            return err_code;
                        }
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::JMP => {
                    t.pc = *inst.payload.pc();
                }
                Instruction::ACCEPT => {
                    if __Cr___optional_storage_base_InterpreterThread_cefc9::__Cr_has_value_const_8f61d(
                        &raw const (*this).best_match_thread_.base.base.base.base.base,
                    ) {
                        Self::DestroyThread(
                            this,
                            *__Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u16>>::__Cr_op_deref_c7901(
                                &raw mut (*this).best_match_thread_,
                            ),
                        );
                    }
                    __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u16>>::op_assign_InterpreterThread_ref(
                        &raw mut (*this).best_match_thread_,
                        &raw mut t,
                    );
                    for s in rt::values(
                        ZoneList::<NfaInterpreter_InterpreterThread<u16>>::begin(&raw mut (*this).active_threads_),
                        ZoneList::<NfaInterpreter_InterpreterThread<u16>>::end(&raw mut (*this).active_threads_),
                    ) {
                        Self::DestroyThread(this, s);
                    }
                    ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Rewind(&raw mut (*this).active_threads_, 0);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::SET_QUANTIFIER_TO_CLOCK => {
                    *Self::GetQuantifierClockArray(this, t).op_index(*inst.payload.quantifier_id() as usize) =
                        (*this).clock;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::CLEAR_REGISTER => {
                    let _cmp = CmpLTImpl_u32_u32(
                        *inst.payload.register_index() as u32,
                        (*this).register_count_per_match_ as u32,
                    );
                    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *Self::GetRegisterArray(this, t).op_index(*inst.payload.register_index() as usize) =
                        kUndefinedRegisterValue;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::SET_REGISTER_TO_CP => {
                    let _cmp = CmpLTImpl_u32_u32(
                        *inst.payload.register_index() as u32,
                        (*this).register_count_per_match_ as u32,
                    );
                    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *Self::GetRegisterArray(this, t).op_index(*inst.payload.register_index() as usize) =
                        (*this).input_index_;
                    if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
                        *Self::GetCaptureClockArray(this, t).op_index(*inst.payload.register_index() as usize) =
                            (*this).clock;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::FILTER_QUANTIFIER
                | Instruction::FILTER_GROUP
                | Instruction::FILTER_LOOKAROUND
                | Instruction::FILTER_CHILD => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                Instruction::BEGIN_LOOP => {
                    t.consumed_since_last_quantifier =
                        nfa_interpreter_interpreter_thread_consumed_character::DidNotConsume;
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::END_LOOP => {
                    // If the thread did not consume any character during a whole
                    // quantifier iteration,then it must be destroyed, since quantifier
                    // repetitions are not allowed to match the empty string.
                    if t.consumed_since_last_quantifier
                        == nfa_interpreter_interpreter_thread_consumed_character::DidNotConsume
                    {
                        Self::DestroyThread(this, t);
                        return RegExp::kInternalRegExpSuccess;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::START_LOOKAROUND => {
                    t.pc = t.pc.wrapping_add(1);
                }
                Instruction::END_LOOKAROUND => {
                    if __Cr___optional_storage_base_InterpreterThread_cefc9::__Cr_has_value_const_8f61d(
                        &raw const (*this).best_match_thread_.base.base.base.base.base,
                    ) {
                        Self::DestroyThread(
                            this,
                            *__Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u16>>::__Cr_op_deref_c7901(
                                &raw mut (*this).best_match_thread_,
                            ),
                        );
                    }
                    __Cr_optional_15d95::<NfaInterpreter_InterpreterThread<u16>>::op_assign_InterpreterThread_ref(
                        &raw mut (*this).best_match_thread_,
                        &raw mut t,
                    );
                    for s in rt::values(
                        ZoneList::<NfaInterpreter_InterpreterThread<u16>>::begin(&raw mut (*this).active_threads_),
                        ZoneList::<NfaInterpreter_InterpreterThread<u16>>::end(&raw mut (*this).active_threads_),
                    ) {
                        Self::DestroyThread(this, s);
                    }
                    ZoneList::<NfaInterpreter_InterpreterThread<u16>>::Rewind(&raw mut (*this).active_threads_, 0);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::WRITE_LOOKAROUND_TABLE => {
                    // Reaching this instruction means that the current lookaround thread
                    // has found a match and needs to be destroyed. Since the lookaround
                    // is verified at this position, we update the `lookaround_table_`.

                    if !(*this).only_captureless_lookbehinds_ {
                        let _cmp = CmpLTImpl_u32_usize(
                            (*this).current_lookaround_ as u32,
                            ZoneVector::<ZoneVector<bool>>::size(
                                optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(
                                    &raw mut (*this).lookaround_table_,
                                ),
                            ),
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(current_lookaround_)>>(current_lookaround_) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        *ZoneVector::<bool>::op_index(
                            ZoneVector::<ZoneVector<bool>>::op_index(
                                optional_ZoneVector_ZoneVector_bool::__Cr_op_deref_6c06b(
                                    &raw mut (*this).lookaround_table_,
                                ),
                                (*this).current_lookaround_ as usize,
                            ),
                            (*this).input_index_ as usize,
                        ) = true;
                    } else {
                        let _cmp = CmpLTImpl_u32_u32(
                            *inst.payload.lookaround_id() as u32,
                            ZoneList::<bool>::length(__Cr_optional_695cf::<
                                ZoneList<bool>,
                                __optional_move_base_ZoneList_bool_0,
                            >::__Cr_op_arrow_92809(
                                &raw mut (*this).lookbehind_table_
                            )) as u32,
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround_id)>>(inst.payload.lookaround_id) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        ZoneList::<bool>::Set(__Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_op_arrow_92809(&raw mut (*this).lookbehind_table_), *inst.payload.lookaround_id(), true);
                    }
                    Self::DestroyThread(this, t);
                    return RegExp::kInternalRegExpSuccess;
                }
                Instruction::READ_LOOKAROUND_TABLE => {
                    // Destroy the thread if the corresponding lookaround did or did not
                    // complete a match at the current position (depending on whether or
                    // not the lookaround is positive). The lookaround priority list
                    // ensures that all the relevant lookarounds has already been run.

                    if !(*this).only_captureless_lookbehinds_ {
                        let _cmp = CmpLTImpl_u32_usize(
                            (*inst.payload.lookaround()).index(),
                            ZoneVector::<ZoneVector<bool>>::size(
                                optional_ZoneVector_ZoneVector_bool::__Cr_op_arrow_85e75(
                                    &raw mut (*this).lookaround_table_,
                                ),
                            ),
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround.index())>>(inst.payload.lookaround.index()) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        if *ZoneVector::<bool>::op_index(
                            ZoneVector::<ZoneVector<bool>>::op_index(
                                optional_ZoneVector_ZoneVector_bool::__Cr_op_deref_6c06b(
                                    &raw mut (*this).lookaround_table_,
                                ),
                                (*inst.payload.lookaround()).index() as usize,
                            ),
                            (*this).input_index_ as usize,
                        ) != (*inst.payload.lookaround()).is_positive()
                        {
                            Self::DestroyThread(this, t);
                            return RegExp::kInternalRegExpSuccess;
                        }
                        // Store the match informations for positive lookarounds.
                        if (*inst.payload.lookaround()).is_positive() && !(*this).only_captureless_lookbehinds_ {
                            *Self::GetLookaroundClockArray(this, t)
                                .op_index((*inst.payload.lookaround()).index() as usize) = (*this).clock;
                            *Self::GetLookaroundMatchIndexArray(this, t)
                                .op_index((*inst.payload.lookaround()).index() as usize) = (*this).input_index_;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    } else {
                        let lookbehind_index = (*inst.payload.lookaround()).index() as i32;
                        let _cmp = CmpLTImpl_u32_u32(
                            lookbehind_index as u32,
                            ZoneList::<bool>::length(__Cr_optional_695cf::<
                                ZoneList<bool>,
                                __optional_move_base_ZoneList_bool_0,
                            >::__Cr_op_arrow_92809(
                                &raw mut (*this).lookbehind_table_
                            )) as u32,
                        );
                        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(lookbehind_index)>>(lookbehind_index) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        if *ZoneList::<bool>::at(__Cr_optional_695cf::<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>::__Cr_op_arrow_92809(&raw mut (*this).lookbehind_table_), lookbehind_index) != (*inst.payload.lookaround()).is_positive() {
                            Self::DestroyThread(this, t);
                            return RegExp::kInternalRegExpSuccess;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    }
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn local_RunActiveThreads_8c0a4(this: *mut Self) -> i32 {
        while !ZoneList::<NfaInterpreter_InterpreterThread<u16>>::is_empty(&raw const (*this).active_threads_) {
            let err_code = Self::local_RunActiveThread_InterpreterThread_f1c31(
                this,
                ZoneList::<NfaInterpreter_InterpreterThread<u16>>::RemoveLast(&raw mut (*this).active_threads_),
            );
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        RegExp::kInternalRegExpSuccess
    }

    #[inline]
    pub unsafe fn local_GetFilteredRegisters_InterpreterThread_Vector_i32_ref_10179(
        this: *mut Self,
        mut main_thread: NfaInterpreter_InterpreterThread<u16>,
        filtered_registers: *mut base_Vector_02473<i32>,
    ) -> i32 {
        if !(*this).only_captureless_lookbehinds_ {
            let err_code = Self::local_FillLookaroundCaptures_InterpreterThread_ref_a0a5e(this, &raw mut main_thread);
            if err_code != RegExp::kInternalRegExpSuccess {
                return err_code;
            }
        }
        let registers = Self::GetRegisterArray(this, main_thread);
        if (*this).filter_groups_pc_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *filtered_registers = base_Vector_02473::<i32>::new_T_usize(
                Self::NewRegisterArray(this, kUndefinedRegisterValue),
                (*this).register_count_per_match_ as usize,
            );
            *(*filtered_registers).op_index(0) = *registers.op_index(0);
            *(*filtered_registers).op_index(1) = *registers.op_index(1);
            *filtered_registers = FilterGroups::Filter(
                *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut (*this).filter_groups_pc_),
                Self::GetRegisterArray(this, main_thread),
                Self::GetQuantifierClockArray(this, main_thread),
                Self::GetCaptureClockArray(this, main_thread),
                if (*this).only_captureless_lookbehinds_ {
                    __Cr_optional_15d95::<base_Vector_02473<usize>>::__Cr_new_nullopt_t_7c9c5(nullopt)
                } else {
                    __Cr_optional_15d95::<base_Vector_02473<usize>>::__Cr_new_T_389_124fd(
                        Self::GetLookaroundClockArray(this, main_thread),
                    )
                },
                *filtered_registers,
                (*this).bytecode_,
                (*this).zone_,
            );
        } else {
            *filtered_registers = registers;
        }
        RegExp::kInternalRegExpSuccess
    }
}

/// The state of a "thread" executing experimental regexp bytecode.  (Not to
/// be confused with an OS thread.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_InterpreterThread<Character> {
    /// This thread's program counter, i.e. the index within `bytecode_` of the
    /// next instruction to be executed.
    pub pc: i32,
    /// Pointer to the array of registers, which is always size
    /// `register_count_per_match_`.  Should be deallocated with
    /// `register_array_allocator_`.
    pub register_array_begin: *mut i32,
    /// Pointer to an array containing the input index when the thread did match
    /// a lookaround. Should be deallocated with
    /// `lookaround_match_index_array_allocator_`.
    pub lookaround_match_index_array_begin: *mut i32,
    /// Pointer to an array containing the clock when the
    /// register/quantifier/lookaround was last saved.  Should be deallocated
    /// with, respectively, `quantifier_array_allocator_`,
    /// `capture_clock_array_allocator_` and `lookaround_clock_array_allocator_`.
    pub quantifier_clock_array_begin: *mut usize,
    pub captures_clock_array_begin: *mut usize,
    pub lookaround_clock_array_begin: *mut usize,
    /// Describe whether the thread consumed a character since it last entered a
    /// quantifier. Since quantifier iterations that match the empty string are
    /// not allowed, we need to distinguish threads that are allowed to exit a
    /// quantifier iteration from those that are not.
    pub consumed_since_last_quantifier: NfaInterpreter_InterpreterThread_ConsumedCharacter,
    pub _of: std::marker::PhantomData<Character>,
}

impl<Character: Copy> NfaInterpreter_InterpreterThread<Character> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).pc = (*p1).pc;
        (*this).register_array_begin = (*p1).register_array_begin;
        (*this).lookaround_match_index_array_begin = (*p1).lookaround_match_index_array_begin;
        (*this).quantifier_clock_array_begin = (*p1).quantifier_clock_array_begin;
        (*this).captures_clock_array_begin = (*p1).captures_clock_array_begin;
        (*this).lookaround_clock_array_begin = (*p1).lookaround_clock_array_begin;
        (*this).consumed_since_last_quantifier = (*p1).consumed_since_last_quantifier;
        this
    }

    #[inline]
    pub unsafe fn new(
        pc: i32,
        register_array_begin: *mut i32,
        lookaround_match_index_array_begin: *mut i32,
        quantifier_clock_array_begin: *mut usize,
        capture_clock_array_begin: *mut usize,
        lookaround_clock_array_begin: *mut usize,
        consumed_since_last_quantifier: NfaInterpreter_InterpreterThread_ConsumedCharacter,
    ) -> Self {
        Self {
            pc,
            register_array_begin,
            lookaround_match_index_array_begin,
            quantifier_clock_array_begin,
            captures_clock_array_begin: capture_clock_array_begin,
            lookaround_clock_array_begin,
            consumed_since_last_quantifier,
            _of: std::marker::PhantomData,
        }
    }
}

pub type NfaInterpreter_InterpreterThread_ConsumedCharacter = i32;
pub mod nfa_interpreter_interpreter_thread_consumed_character {
    pub const DidConsume: i32 = 0;
    pub const DidNotConsume: i32 = 1;
}

pub const NfaInterpreter_RunActiveThreadsToEnd_kTicksBetweenInterruptHandling: i32 = 64;

/// Stores the last input index at which a thread was activated for a given pc.
/// Two values are stored, depending on the value
/// consumed_since_last_quantifier of the thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_LastInputIndex<Character> {
    pub having_consumed_character: i32,
    pub not_having_consumed_character: i32,
    pub _of: std::marker::PhantomData<Character>,
}

impl<Character: Copy> NfaInterpreter_LastInputIndex<Character> {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_i32(-1, -1) }

    #[inline]
    pub unsafe fn new_i32(having_consumed_character: i32, not_having_consumed_character: i32) -> Self {
        Self { having_consumed_character, not_having_consumed_character, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter_LookaroundInfo<Character> {
    pub match_pc: i32,
    pub capture_pc: i32,
    pub type_: Lookaround_Type,
    pub _of: std::marker::PhantomData<Character>,
}

impl ExperimentalRegExpInterpreter {
    /// Executes a bytecode program in breadth-first NFA mode, without
    /// backtracking, to find matching substrings.  Tries to find up to
    /// `max_match_num` matches in `input`, starting at `start_index`.  Returns
    /// the actual number of matches found.  The boundaries of matching subranges
    /// are written to `matches_out`.  Provided in variants for one-byte and
    /// two-byte strings.
    pub unsafe fn FindMatches(
        isolate: *mut Isolate,
        call_origin: RegExp_CallOrigin,
        bytecode: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
        register_count_per_match: i32,
        input: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        start_index: i32,
        output_registers: *mut i32,
        output_register_count: i32,
        zone: *mut Zone,
    ) -> i32 {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        if {
            let mut t_1 = rt::room!(String__FlatContent);
            String_::GetFlatContent(&raw mut t_1, input.op_arrow(), &raw const no_gc);
            String__FlatContent::IsOneByte(&raw mut t_1)
        } {
            rt::local!(interpreter, NfaInterpreter<u8>);
            NfaInterpreter::<u8>::local_ctor_Isolate_ptr_CallOrigin_Tagged_TrustedByteArray__18e16(
                interpreter,
                isolate,
                call_origin,
                bytecode,
                register_count_per_match,
                input,
                start_index,
                zone,
            );
            let _interpreter = rt::guard(interpreter);
            NfaInterpreter::<u8>::local_FindMatches_i32_ptr_i32_2160f(
                interpreter,
                output_registers,
                output_register_count,
            )
        } else {
            rt::local!(interpreter, NfaInterpreter<u16>);
            NfaInterpreter::<u16>::local_ctor_Isolate_ptr_CallOrigin_Tagged_TrustedByteArray__fc4db(
                interpreter,
                isolate,
                call_origin,
                bytecode,
                register_count_per_match,
                input,
                start_index,
                zone,
            );
            let _interpreter_2 = rt::guard(interpreter);
            NfaInterpreter::<u16>::local_FindMatches_i32_ptr_i32_1f126(
                interpreter,
                output_registers,
                output_register_count,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalRegExpInterpreter {
    pub _empty: u8,
}
