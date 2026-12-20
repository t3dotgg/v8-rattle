// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental-interpreter.cc, src/regexp/experimental/experimental-interpreter.h

use crate::include::v8_internal::MB;
use crate::lib::algorithm::{copy, fill};
use crate::lib::optional::{
    NULLOPT, OptionalDestructBaseTrue, OptionalMoveBaseBoolZoneList, OptionalMoveBaseBoolZoneVector,
    OptionalStorageBaseBoolZoneList, OptionalStorageBaseUsizeVector_2, __optional_storage_base, optional, optional_2,
};
use crate::lib::stack::stack;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::copies::base::logging::{cmp_lt_impl_i32_usize, cmp_lt_impl_lhs_usize};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::oddball_predicates::is_exception_hole_object;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::tagged::Tagged;
use crate::src::regexp::experimental::experimental_bytecode::{Instruction, InstructionOpcode};
use crate::src::regexp::regexp::{RegExp, RegExpCallOrigin};
use crate::src::regexp::regexp_ast::{AssertionType, LookaroundType};
use crate::src::sandbox::check::{sbxcheck_bounds, sbxcheck_ge};
use crate::src::strings::char_predicates::is_regexp_word;
use crate::src::strings::unicode::is_line_terminator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use crate::src::zone::zone_containers::{ZoneDeque, ZoneStack, ZoneVector};
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalRegExpInterpreter {
    pub _empty: u8,
}

pub const UNDEFINED_REGISTER_VALUE: i32 = -1;

pub const UNDEFINED_MATCH_INDEX_VALUE: i32 = -1;

pub const UNDEFINED_CLOCK_VALUE: usize = usize::MAX;

pub unsafe fn satisfies_assertion_u8(type_: AssertionType, context: ConstVector<u8>, position: i32) -> bool {
    match type_ {
        AssertionType::START_OF_INPUT => position == 0,
        AssertionType::END_OF_INPUT => position == context.length(),
        AssertionType::END_OF_BUFFER => {
            // \Z requires /u, which the experimental engine doesn't accept,
            // so this assertion type never reaches the interpreter.
            unreachable!()
        }
        AssertionType::START_OF_LINE => {
            if position == 0 {
                return true;
            }
            is_line_terminator(*context.index(position.wrapping_sub(1) as usize) as u32)
        }
        AssertionType::END_OF_LINE => {
            if position == context.length() {
                return true;
            }
            is_line_terminator(*context.index(position as usize) as u32)
        }
        AssertionType::BOUNDARY => {
            if context.length() == 0 {
                false
            } else if position == 0 {
                is_regexp_word(*context.index(position as usize) as u32)
            } else if position == context.length() {
                is_regexp_word(*context.index(position.wrapping_sub(1) as usize) as u32)
            } else {
                is_regexp_word(*context.index(position.wrapping_sub(1) as usize) as u32)
                    != is_regexp_word(*context.index(position as usize) as u32)
            }
        }
        AssertionType::NON_BOUNDARY => !satisfies_assertion_u8(AssertionType::BOUNDARY, context, position),
    }
}

pub unsafe fn satisfies_assertion_u16(type_: AssertionType, context: ConstVector<u16>, position: i32) -> bool {
    match type_ {
        AssertionType::START_OF_INPUT => position == 0,
        AssertionType::END_OF_INPUT => position == context.length(),
        AssertionType::END_OF_BUFFER => {
            // \Z requires /u, which the experimental engine doesn't accept,
            // so this assertion type never reaches the interpreter.
            unreachable!()
        }
        AssertionType::START_OF_LINE => {
            if position == 0 {
                return true;
            }
            is_line_terminator(*context.index(position.wrapping_sub(1) as usize) as u32)
        }
        AssertionType::END_OF_LINE => {
            if position == context.length() {
                return true;
            }
            is_line_terminator(*context.index(position as usize) as u32)
        }
        AssertionType::BOUNDARY => {
            if context.length() == 0 {
                false
            } else if position == 0 {
                is_regexp_word(*context.index(position as usize) as u32)
            } else if position == context.length() {
                is_regexp_word(*context.index(position.wrapping_sub(1) as usize) as u32)
            } else {
                is_regexp_word(*context.index(position.wrapping_sub(1) as usize) as u32)
                    != is_regexp_word(*context.index(position as usize) as u32)
            }
        }
        AssertionType::NON_BOUNDARY => !satisfies_assertion_u16(AssertionType::BOUNDARY, context, position),
    }
}

rt::forward!(AssertionType as SatisfiesAssertion<u8>: satisfies_assertion(type_: Self, context: ConstVector<u8>, position: i32) -> bool = satisfies_assertion_u8);
rt::forward!(AssertionType as SatisfiesAssertion<u16>: satisfies_assertion(type_: Self, context: ConstVector<u16>, position: i32) -> bool = satisfies_assertion_u16);

pub unsafe fn to_instruction_vector(
    raw_bytes: Tagged<TrustedByteArray>,
    no_gc: DisallowGarbageCollection,
) -> Vector<Instruction> {
    let inst_begin = PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
        raw_bytes.arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
    ) as *mut Instruction;
    let raw_bytes_len = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
        raw_bytes.arrow() as *const TrustedFixedArrayBase
    ));
    let inst_num = (raw_bytes_len as usize / size_of::<Instruction>()) as u32;
    Vector::with_data(inst_begin, inst_num as usize)
}

pub unsafe fn to_character_vector(str_: Tagged<String>, no_gc: *const DisallowGarbageCollection) -> ConstVector<u8> {
    let mut content = rt::room!(FlatContent);
    String::get_flat_content(&raw mut content, str_.arrow(), no_gc);
    FlatContent::to_one_byte_vector(&raw const content)
}

rt::forward!(Tagged<String> as ToCharacterVector<u8>: to_character_vector(str_: Self, no_gc: *const DisallowGarbageCollection) -> ConstVector<u8> = to_character_vector);

pub unsafe fn to_character_vector_u16(
    str_: Tagged<String>,
    no_gc: *const DisallowGarbageCollection,
) -> ConstVector<u16> {
    let mut content = rt::room!(FlatContent);
    String::get_flat_content(&raw mut content, str_.arrow(), no_gc);
    FlatContent::to_uc16_vector(&raw const content)
}

rt::forward!(Tagged<String> as ToCharacterVector<u16>: to_character_vector(str_: Self, no_gc: *const DisallowGarbageCollection) -> ConstVector<u16> = to_character_vector_u16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterGroups {
    pub pc: i32,
    /// The last clock encountered (either from a quantifier or a capture group).
    /// Any groups whose clock is less then max_clock needs to be discarded.
    pub max_clock: usize,
    /// Stores pc and max_clock when the interpreter enters a node.
    pub pc_stack: ZoneStack<i32>,
    pub max_clock_stack: ZoneStack<usize>,
    pub bytecode: ConstVector<Instruction>,
}

impl FilterGroups {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneStack::<usize>::destroy::<64, 64>(&raw mut (*this).max_clock_stack);
        ZoneStack::<i32>::destroy::<128, 128>(&raw mut (*this).pc_stack);
    }

    #[inline]
    pub unsafe fn filter(
        pc: i32,
        registers: Vector<i32>,
        quantifiers_clocks: Vector<usize>,
        capture_clocks: Vector<usize>,
        lookaround_clocks: optional<Vector<usize>>,
        filtered_registers: Vector<i32>,
        bytecode: ConstVector<Instruction>,
        zone: *mut Zone,
    ) -> Vector<i32> {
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

        rt::temp!(t, Self);
        Self::construct(t.p(), pc, bytecode, zone);
        Self::run(t.live(), registers, quantifiers_clocks, capture_clocks, lookaround_clocks, filtered_registers)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, pc: i32, bytecode: ConstVector<Instruction>, zone: *mut Zone) {
        (*this).pc = pc;
        (*this).max_clock = 0;
        (*this).pc_stack = ZoneStack::<i32>::new(zone);
        (*this).max_clock_stack = ZoneStack::<usize>::new(zone);
        (*this).bytecode = bytecode;
    }

    /// Goes back to the parent node, restoring pc and max_clock. If already at
    /// the root of the tree, completes the filtering process.
    #[inline]
    pub unsafe fn up(this: *mut Self) {
        if stack::<i32, ZoneDeque<i32>>::size(&raw const (*this).pc_stack.base) > 0 {
            (*this).pc = *stack::<i32, ZoneDeque<i32>>::top_mut_2::<128>(&raw mut (*this).pc_stack.base);
            (*this).max_clock =
                *stack::<usize, ZoneDeque<usize>>::top_mut_2::<64>(&raw mut (*this).max_clock_stack.base);
            stack::<i32, ZoneDeque<i32>>::pop::<128>(&raw mut (*this).pc_stack.base);
            stack::<usize, ZoneDeque<usize>>::pop::<64>(&raw mut (*this).max_clock_stack.base);
        }
    }

    /// Increments pc. When at the end of a node, goes back to the parent node.
    #[inline]
    pub unsafe fn increment_pc(this: *mut Self) {
        if Self::is_at_node_end(this) {
            Self::up(this);
        } else {
            (*this).pc = (*this).pc.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn is_at_node_end(this: *mut Self) -> bool {
        (*this).pc.wrapping_add(1) == (*this).bytecode.length()
            || !matches!(
                (*(*this).bytecode.index((*this).pc.wrapping_add(1) as usize)).opcode,
                InstructionOpcode::FILTER_CHILD
            )
    }

    #[inline]
    pub unsafe fn run(
        this: *mut Self,
        registers_: Vector<i32>,
        quantifiers_clocks_: Vector<usize>,
        capture_clocks_: Vector<usize>,
        mut lookaround_clocks: optional<Vector<usize>>,
        filtered_registers_: Vector<i32>,
    ) -> Vector<i32> {
        stack::<i32, ZoneDeque<i32>>::push_copy::<128>(&raw mut (*this).pc_stack.base, &raw const (*this).pc);
        stack::<usize, ZoneDeque<usize>>::push_copy::<64>(
            &raw mut (*this).max_clock_stack.base,
            &raw const (*this).max_clock,
        );
        while !stack::<i32, ZoneDeque<i32>>::empty(&raw const (*this).pc_stack.base) {
            let mut instr = *(*this).bytecode.index((*this).pc as usize);
            match instr.opcode {
                InstructionOpcode::FILTER_CHILD => {
                    // We only need to come back for the next instructions if we are at
                    // the end of the node.
                    if !Self::is_at_node_end(this) {
                        stack::<i32, ZoneDeque<i32>>::push::<128>(
                            &raw mut (*this).pc_stack.base,
                            &mut (*this).pc.wrapping_add(1),
                        );
                        stack::<usize, ZoneDeque<usize>>::push_copy::<64>(
                            &raw mut (*this).max_clock_stack.base,
                            &raw const (*this).max_clock,
                        );
                    }
                    // Enter the child's node.
                    (*this).pc = *instr.payload.pc();
                }
                InstructionOpcode::FILTER_GROUP => {
                    let group_id = *instr.payload.group_id();
                    // Checks whether the captured group should be saved or discarded.
                    let register_id: i32 = 2i32.wrapping_mul(group_id);
                    if *capture_clocks_.index(register_id as usize) >= (*this).max_clock
                        && *capture_clocks_.index(register_id as usize) != UNDEFINED_CLOCK_VALUE
                    {
                        *filtered_registers_.index(register_id as usize) = *registers_.index(register_id as usize);
                        *filtered_registers_.index(register_id.wrapping_add(1) as usize) =
                            *registers_.index(register_id.wrapping_add(1) as usize);
                        Self::increment_pc(this);
                    } else {
                        // If the node should be discarded, all its children should be too.
                        // By going back to the parent, we don't visit the children, and
                        // therefore don't copy their registers.
                        Self::up(this);
                    }
                }
                InstructionOpcode::FILTER_QUANTIFIER => {
                    let quantifier_id = *instr.payload.quantifier_id();
                    // Checks whether the quantifier should be saved or discarded.
                    if *quantifiers_clocks_.index(quantifier_id as usize) >= (*this).max_clock {
                        (*this).max_clock = *quantifiers_clocks_.index(quantifier_id as usize);
                        Self::increment_pc(this);
                    } else {
                        // If the node should be discarded, all its children should be too.
                        // By going back to the parent, we don't visit the children, and
                        // therefore don't copy their registers.
                        Self::up(this);
                    }
                }
                InstructionOpcode::FILTER_LOOKAROUND => {
                    // Checks whether the lookaround should be saved or discarded.
                    if !OptionalStorageBaseUsizeVector_2::has_value_2(
                        &raw const lookaround_clocks.base.base.base.base.base,
                    ) || *(*optional::<Vector<usize>>::arrow_mut(&raw mut lookaround_clocks))
                        .at(*instr.payload.lookaround_id() as usize)
                        >= (*this).max_clock
                    {
                        // lookaround_clocks->at(instr.payload.lookaround_id);
                        Self::increment_pc(this);
                    } else {
                        // If the node should be discarded, all its children should be
                        // too. By going back to the parent, we don't visit the
                        // children, and therefore don't copy their registers.
                        Self::up(this);
                    }
                }
                _ => {
                    unreachable!();
                }
            }
        }
        filtered_registers_
    }
}

impl rt::Destroy for FilterGroups {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterGroups) { FilterGroups::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter<Character> {
    pub isolate: *mut Isolate,
    pub call_origin: RegExpCallOrigin,
    pub no_gc: DisallowGarbageCollection,
    pub bytecode_object: Tagged<TrustedByteArray>,
    pub bytecode: ConstVector<Instruction>,
    /// Number of registers used per thread.
    pub register_count_per_match: i32,
    /// Number of quantifiers in the regexp.
    pub quantifier_count: i32,
    pub input_object: Tagged<String>,
    pub input: ConstVector<Character>,
    pub input_index: i32,
    /// Global clock counting the total of executed instructions.
    pub clock: usize,
    /// pc_last_input_index[k] records the values of input_index the last
    /// time a thread t such that t.pc == k was activated for both values of
    /// consumed_since_last_quantifier. Thus pc_last_input_index.size() ==
    /// bytecode.size(). See also `run_active_thread`.
    pub pc_last_input_index: Vector<LastInputIndex<Character>>,
    /// Active threads can potentially (but not necessarily) continue without
    /// input.  Sorted from low to high priority.
    pub active_threads: ZoneList<InterpreterThread<Character>>,
    /// The pc of a blocked thread points to an instruction that consumes a
    /// character. Sorted from high to low priority (so the opposite of
    /// `active_threads`).
    pub blocked_threads: ZoneList<InterpreterThread<Character>>,
    /// RecyclingZoneAllocator maintains a linked list through freed allocations
    /// for reuse if possible.
    pub register_array_allocator: RecyclingZoneAllocator<i32>,
    pub lookaround_match_index_array_allocator: optional<RecyclingZoneAllocator<i32>>,
    pub lookaround_clock_array_allocator: optional<RecyclingZoneAllocator<usize>>,
    pub quantifier_array_allocator: optional<RecyclingZoneAllocator<usize>>,
    pub capture_clock_array_allocator: optional<RecyclingZoneAllocator<usize>>,
    pub best_match_thread: optional<InterpreterThread<Character>>,
    /// Stores the match pc, capture pc and direction of each lookaround,
    /// mapped by lookaround id. Computed during the NFA instantiation (see the
    /// constructor). It also serves as a priority list: the compilation ensures
    /// that a lookaround's bytecode appears before the bytecode of all the
    /// lookarounds it contains. Thus lookarounds must be run from the last to the
    /// first (regarding their appearance order) to never execute a lookaround
    /// before one of its child.
    pub lookarounds: ZoneList<LookaroundInfo<Character>>,
    /// Truth table for the lookarounds. lookaround_table[l][r] indicates
    /// whether the lookaround of index l did complete a match on the position
    /// r.
    /// Only used when `only_captureless_lookbehinds` is false.
    pub lookaround_table: optional_2<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVector>,
    /// Truth table for the lookbehinds. lookbehind_table[k] indicates whether
    /// the lookbehind of index k did complete a match on the current position.
    /// Only used when `only_captureless_lookbehinds` is true.
    pub lookbehind_table: optional_2<ZoneList<bool>, OptionalMoveBaseBoolZoneList>,
    /// This indicates whether the regexp only contains captureless lookbehinds. In
    /// that case, it can benefit from a huge optimization, and is available
    /// without the `--experimental_regexp_engine_capture_group_opt` flag.
    pub only_captureless_lookbehinds: bool,
    /// Whether we are traversing the input from end to start.
    pub reverse: bool,
    /// When computing the `lookaround_table`, the id of the lookaround
    /// currently being ran.
    pub current_lookaround: i32,
    /// PC of the first FILTER_* instruction. Computed during the NFA
    /// instantiation (see the constructor). May be empty if their are no such
    /// instructions (in the case where there are no capture groups or
    /// quantifiers).
    pub filter_groups_pc: optional<i32>,
    pub memory_consumption_per_thread: usize,
    pub zone: *mut Zone,
}

impl<Character: Copy> NfaInterpreter<Character> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVector>::destroy_2(
            &raw mut (*this).lookaround_table,
        );
    }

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
    // threads will write into the `lookbehind_table` when they find a match.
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
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        call_origin: RegExpCallOrigin,
        bytecode: Tagged<TrustedByteArray>,
        register_count_per_match: i32,
        input: Tagged<String>,
        input_index: i32,
        zone: *mut Zone,
    ) where
        Tagged<String>: ToCharacterVector<Character>,
    {
        (*this).isolate = isolate;
        (*this).call_origin = call_origin;
        _ = DisallowGarbageCollection::new();
        (*this).bytecode_object = bytecode;
        (*this).bytecode = to_instruction_vector(bytecode, (*this).no_gc).to_instruction_vector();
        (*this).register_count_per_match = register_count_per_match;
        (*this).quantifier_count = 0;
        (*this).input_object = input;
        (*this).input =
            <Tagged<String> as ToCharacterVector<Character>>::to_character_vector(input, &raw const (*this).no_gc);
        (*this).input_index = input_index;
        (*this).clock = 0;
        (*this).pc_last_input_index = Vector::<LastInputIndex<Character>>::with_data(
            Zone::allocate_array::<LastInputIndex<Character>>(
                zone,
                *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                    bytecode.arrow() as *const TrustedFixedArrayBase
                )) as usize,
            ),
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                bytecode.arrow() as *const TrustedFixedArrayBase
            )) as usize,
        );
        (*this).active_threads = ZoneList::<InterpreterThread<Character>>::new(0, zone);
        (*this).blocked_threads = ZoneList::<InterpreterThread<Character>>::new(0, zone);
        (*this).register_array_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        (*this).lookaround_match_index_array_allocator =
            optional::<RecyclingZoneAllocator<i32>>::from_nullopt_t(NULLOPT);
        (*this).lookaround_clock_array_allocator = optional::<RecyclingZoneAllocator<usize>>::from_nullopt_t(NULLOPT);
        (*this).quantifier_array_allocator = optional::<RecyclingZoneAllocator<usize>>::from_nullopt_t(NULLOPT);
        (*this).capture_clock_array_allocator = optional::<RecyclingZoneAllocator<usize>>::from_nullopt_t(NULLOPT);
        (*this).best_match_thread = optional::<InterpreterThread<Character>>::from_nullopt_t(NULLOPT);
        (*this).lookarounds = ZoneList::<LookaroundInfo<Character>>::new(0, zone);
        (*this).lookaround_table =
            optional_2::<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVector>::from_nullopt_t(NULLOPT);
        (*this).lookbehind_table = optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::from_nullopt_t(NULLOPT);
        (*this).only_captureless_lookbehinds = true;
        (*this).reverse = false;
        (*this).current_lookaround = -1;
        (*this).filter_groups_pc = optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        (*this).zone = zone;
        // Iterate over the bytecode to find the PC of the filtering
        // instructions and lookarounds, and the number of quantifiers.
        let mut lookaround = optional::<LookaroundInfo<Character>>::new();
        let mut in_lookaround = false;
        let mut lookaround_index: i32 = 0;
        let mut i: i32 = 0;
        while i < (*this).bytecode.length().wrapping_sub(1) {
            let inst = (*this).bytecode.index(i as usize);
            if matches!((*inst).opcode, InstructionOpcode::START_LOOKAROUND) {
                in_lookaround = true;
                // Stores the partial information for a lookaround. The rest will be
                // determined upon reaching a `WRITE_LOOKAROUND_TABLE` instruction.
                lookaround_index = (*(*inst).payload.lookaround()).index() as i32;
                optional::<LookaroundInfo<Character>>::assign_v(
                    &raw mut lookaround,
                    LookaroundInfo::<Character> {
                        match_pc: i,
                        capture_pc: -1,
                        type_: (*(*inst).payload.lookaround()).type_(),
                        _of: std::marker::PhantomData,
                    },
                );
                if matches!((*(*inst).payload.lookaround()).type_(), LookaroundType::LOOKAHEAD) {
                    (*this).only_captureless_lookbehinds = false;
                }
            }
            if matches!((*inst).opcode, InstructionOpcode::SET_REGISTER_TO_CP) && in_lookaround {
                (*this).only_captureless_lookbehinds = false;
            }
            if matches!((*inst).opcode, InstructionOpcode::WRITE_LOOKAROUND_TABLE) {
                // Fills the current lookaround data.
                (*optional::<LookaroundInfo<Character>>::arrow_mut_2(&raw mut lookaround)).capture_pc =
                    i.wrapping_add(1);
                // Since the lookarounds are not in order in the `lookarounds` array,
                // we first fill it until it has the correct size.
                while ZoneList::<LookaroundInfo<Character>>::length(&raw const (*this).lookarounds) <= lookaround_index
                {
                    ZoneList::<LookaroundInfo<Character>>::add(
                        &raw mut (*this).lookarounds,
                        &LookaroundInfo::<Character> {
                            match_pc: -1,
                            capture_pc: -1,
                            type_: LookaroundType::LOOKBEHIND,
                            _of: std::marker::PhantomData,
                        },
                        (*this).zone,
                    );
                }
                ZoneList::<LookaroundInfo<Character>>::set(
                    &raw mut (*this).lookarounds,
                    lookaround_index,
                    *optional::<LookaroundInfo<Character>>::deref_mut(&raw mut lookaround),
                );
                lookaround = optional::<LookaroundInfo<Character>>::new();
            }
            if matches!((*inst).opcode, InstructionOpcode::END_LOOKAROUND) {
                in_lookaround = false;
            }
            // The first `FILTER_*` instruction encountered is the start of the
            // `FILTER_*` section.
            if !(*this).filter_groups_pc.base.base.base.base.base.has_value() && Instruction::is_filter(*inst) {
                (*this).filter_groups_pc = optional::<i32>::from_v_ref(i);
            }
            if matches!((*inst).opcode, InstructionOpcode::SET_QUANTIFIER_TO_CLOCK) {
                (*this).quantifier_count =
                    (*this).quantifier_count.max((*(*inst).payload.quantifier_id()).wrapping_add(1));
            }
            i = i.wrapping_add(1);
        }
        // Iniitializes the lookaround truth table and required allocators.
        if (*this).only_captureless_lookbehinds {
            optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::emplace_0::<i32, *mut Zone, i32, *mut *mut Zone>(
                &raw mut (*this).lookbehind_table,
                &mut ZoneList::<LookaroundInfo<Character>>::length(&raw const (*this).lookarounds),
                &raw mut (*this).zone,
            );
            ZoneList::<bool>::add_block(
                optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::arrow_mut_2(
                    &raw mut (*this).lookbehind_table,
                ),
                false,
                ZoneList::<LookaroundInfo<Character>>::length(&raw const (*this).lookarounds),
                (*this).zone,
            );
        } else {
            optional::<RecyclingZoneAllocator<usize>>::emplace_0::<*mut Zone>(
                &raw mut (*this).lookaround_clock_array_allocator,
                &raw mut (*this).zone,
            );
            optional::<RecyclingZoneAllocator<i32>>::emplace_0::<*mut Zone>(
                &raw mut (*this).lookaround_match_index_array_allocator,
                &raw mut (*this).zone,
            );
            optional_2::<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVector>::emplace_ref_0::<Zone>(
                &raw mut (*this).lookaround_table,
                &raw mut (*this).zone,
            );
            let mut i = ZoneList::<LookaroundInfo<Character>>::length(&raw const (*this).lookarounds).wrapping_sub(1);
            while i >= 0 {
                ZoneVector::<ZoneVector<bool>>::emplace_back_bool(
                    optional_2::<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVector>::arrow_mut_2(
                        &raw mut (*this).lookaround_table,
                    ),
                    &mut (*this).input.length().wrapping_add(1),
                    &raw mut (*this).zone,
                );
                i -= 1;
            }
        }
        // Precomputes the memory consumption of a single thread, to be used by
        // `check_memory_consumption()`.
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_bool() {
            optional::<RecyclingZoneAllocator<usize>>::emplace_0::<*mut Zone>(
                &raw mut (*this).quantifier_array_allocator,
                &raw mut (*this).zone,
            );
            optional::<RecyclingZoneAllocator<usize>>::emplace_0::<*mut Zone>(
                &raw mut (*this).capture_clock_array_allocator,
                &raw mut (*this).zone,
            );
            // register_array
            // QuantifierClockArray
            // CaptureClockArray
            // LookaroundClockArray
            // LookaroundMatchIndexArray
            (*this).memory_consumption_per_thread = ((*this).register_count_per_match as usize)
                .wrapping_mul(size_of::<i32>())
                .wrapping_add(((*this).quantifier_count as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add(((*this).register_count_per_match as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add(
                    (ZoneList::<LookaroundInfo<Character>>::length(&raw const (*this).lookarounds) as usize)
                        .wrapping_mul(size_of::<usize>()),
                )
                .wrapping_add(
                    (ZoneList::<LookaroundInfo<Character>>::length(&raw const (*this).lookarounds) as usize)
                        .wrapping_mul(size_of::<i32>()),
                )
                .wrapping_add(size_of::<InterpreterThread<Character>>());
        }
        fill::<*mut LastInputIndex<Character>, LastInputIndex<Character>>(
            (*this).pc_last_input_index.begin(),
            (*this).pc_last_input_index.end(),
            &LastInputIndex::<Character>::new(),
        );
    }

    /// Finds matches and writes their concatenated capture registers to
    /// `output_registers`.  `output_registers[i]` has to be valid for all i <
    /// output_register_count.  The search continues until all remaining matches
    /// have been found or there is no space left in `output_registers`.  Returns
    /// the number of matches found.
    #[inline]
    pub unsafe fn find_matches(this: *mut Self, mut output_registers: *mut i32, output_register_count: i32) -> i32
    where
        Self: RunActiveThreadsToEnd,
    {
        let max_match_num: i32 = rt::div(output_register_count, (*this).register_count_per_match);
        if !(*this).only_captureless_lookbehinds {
            let mut err_code = Self::fill_lookaround_table(this);
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
        }
        let mut match_num: i32 = 0;
        while match_num != max_match_num {
            let mut err_code = Self::find_next_match(this);
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
            if !Self::found_match(this) {
                break;
            }
            let mut registers = Vector::<i32>::new();
            err_code = Self::get_filtered_registers(
                this,
                *optional::<InterpreterThread<Character>>::deref_mut_2(&raw mut (*this).best_match_thread),
                &raw mut registers,
            );
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
            output_registers =
                copy::<*mut i32, *mut i32, *mut i32>(registers.begin(), registers.end(), output_registers);
            match_num = match_num.wrapping_add(1);
            let match_begin = *registers.index(0);
            let match_end = *registers.index(1);
            let match_length = match_end.wrapping_sub(match_begin);
            if match_length != 0 {
                Self::set_input_index(this, match_end);
            } else if match_end == (*this).input.length() {
                // Zero-length match, input exhausted.
                Self::set_input_index(this, match_end);
                break;
            } else {
                // Zero-length match, more input.  We don't want to report more matches
                // here endlessly, so we advance by 1.
                Self::set_input_index(this, match_end.wrapping_add(1));
                // TODO(mbid,v8:10765): If we're in unicode mode, we have to advance to
                // the next codepoint, not to the next code unit. See also
                // `Utils::advance_string_index`.
            }
        }
        match_num
    }

    #[inline]
    pub unsafe fn fill_lookaround_table(this: *mut Self) -> i32
    where
        Self: RunActiveThreadsToEnd,
    {
        if ZoneList::<LookaroundInfo<Character>>::is_empty(&raw const (*this).lookarounds) {
            return RegExp::INTERNAL_REGEXP_SUCCESS;
        }
        fill::<*mut LastInputIndex<Character>, LastInputIndex<Character>>(
            (*this).pc_last_input_index.begin(),
            (*this).pc_last_input_index.end(),
            &LastInputIndex::<Character>::new(),
        );
        let old_input_index = (*this).input_index;
        let mut i = ZoneList::<LookaroundInfo<Character>>::length(&raw const (*this).lookarounds).wrapping_sub(1);
        while i >= 0 {
            // Clean up left-over data from last iteration.
            for t in rt::values(
                ZoneList::<InterpreterThread<Character>>::begin_mut(&raw mut (*this).blocked_threads),
                ZoneList::<InterpreterThread<Character>>::end_mut(&raw mut (*this).blocked_threads),
            ) {
                Self::destroy_thread(this, t);
            }
            ZoneList::<InterpreterThread<Character>>::rewind(&raw mut (*this).blocked_threads, 0);
            for t in rt::values(
                ZoneList::<InterpreterThread<Character>>::begin_mut(&raw mut (*this).active_threads),
                ZoneList::<InterpreterThread<Character>>::end_mut(&raw mut (*this).active_threads),
            ) {
                Self::destroy_thread(this, t);
            }
            ZoneList::<InterpreterThread<Character>>::rewind(&raw mut (*this).active_threads, 0);
            (*this).current_lookaround = i;
            (*this).reverse = matches!(
                (*ZoneList::<LookaroundInfo<Character>>::at(&raw const (*this).lookarounds, i)).type_,
                LookaroundType::LOOKAHEAD
            );
            (*this).input_index = if (*this).reverse { (*this).input.length() } else { 0 };
            ZoneList::<InterpreterThread<Character>>::add_interpreter_thread(
                &raw mut (*this).active_threads,
                &Self::new_empty_thread(
                    this,
                    (*ZoneList::<LookaroundInfo<Character>>::at(&raw const (*this).lookarounds, i)).match_pc,
                ),
                (*this).zone,
            );
            let err_code = <Self as RunActiveThreadsToEnd>::run_active_threads_to_end(this);
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
            i -= 1;
        }
        (*this).reverse = false;
        (*this).current_lookaround = -1;
        (*this).input_index = old_input_index;
        RegExp::INTERNAL_REGEXP_SUCCESS
    }

    /// Update the capture groups for matched lookarounds.
    #[inline]
    pub unsafe fn fill_lookaround_captures(this: *mut Self, main_thread: *mut InterpreterThread<Character>) -> i32
    where
        Self: RunActiveThreadsToEnd,
    {
        if ZoneList::<LookaroundInfo<Character>>::is_empty(&raw const (*this).lookarounds) {
            return RegExp::INTERNAL_REGEXP_SUCCESS;
        }
        // We need to capture the lookarounds from parents to childrens, since we
        // need the index on which the lookaround was matched, and those indexes are
        // computed when the parent expression is captured.
        let mut i: i32 = 0;
        while i < ZoneList::<LookaroundInfo<Character>>::length(&raw const (*this).lookarounds) {
            'next: {
                if *Self::get_lookaround_match_index_array(this, *main_thread).index(i as usize)
                    == UNDEFINED_MATCH_INDEX_VALUE
                {
                    break 'next;
                }
                let lookaround = ZoneList::<LookaroundInfo<Character>>::index(&raw const (*this).lookarounds, i);
                fill::<*mut LastInputIndex<Character>, LastInputIndex<Character>>(
                    (*this).pc_last_input_index.begin(),
                    (*this).pc_last_input_index.end(),
                    &LastInputIndex::<Character>::new(),
                );
                // Clean up left-over data from last iteration.
                for t in rt::values(
                    ZoneList::<InterpreterThread<Character>>::begin_mut(&raw mut (*this).blocked_threads),
                    ZoneList::<InterpreterThread<Character>>::end_mut(&raw mut (*this).blocked_threads),
                ) {
                    Self::destroy_thread(this, t);
                }
                ZoneList::<InterpreterThread<Character>>::rewind(&raw mut (*this).blocked_threads, 0);
                for t in rt::values(
                    ZoneList::<InterpreterThread<Character>>::begin_mut(&raw mut (*this).active_threads),
                    ZoneList::<InterpreterThread<Character>>::end_mut(&raw mut (*this).active_threads),
                ) {
                    Self::destroy_thread(this, t);
                }
                ZoneList::<InterpreterThread<Character>>::rewind(&raw mut (*this).active_threads, 0);
                optional::<InterpreterThread<Character>>::assign(&raw mut (*this).best_match_thread, NULLOPT);
                (*this).reverse = matches!((*lookaround).type_, LookaroundType::LOOKBEHIND);
                (*this).input_index = *Self::get_lookaround_match_index_array(this, *main_thread).index(i as usize);
                // We reuse the same thread as initial thread, to avoid having to merge
                // the new `best_match_thread` with the previous results.
                (*main_thread).pc = (*lookaround).capture_pc;
                (*main_thread).consumed_since_last_quantifier = ConsumedCharacter::DidConsume;
                ZoneList::<InterpreterThread<Character>>::add_interpreter_thread(
                    &raw mut (*this).active_threads,
                    main_thread,
                    (*this).zone,
                );
                let err_code = <Self as RunActiveThreadsToEnd>::run_active_threads_to_end(this);
                if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                    return err_code;
                }
                // The lookaround has already been matched once on this position during
                // the match research.
                InterpreterThread::<Character>::assign(
                    main_thread,
                    optional::<InterpreterThread<Character>>::deref_mut_2(&raw mut (*this).best_match_thread),
                );
            }
            i += 1;
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }

    /// Handles pending interrupts if there are any.  Returns
    /// RegExp::INTERNAL_REGEXP_SUCCESS if execution can continue, and an error
    /// code otherwise.
    #[inline]
    pub unsafe fn handle_interrupts(this: *mut Self) -> i32
    where
        Tagged<String>: ToCharacterVector<Character>,
    {
        let mut check = StackLimitCheck::new((*this).isolate);
        if matches!((*this).call_origin, RegExpCallOrigin::FromJs) {
            // Direct calls from JavaScript can be interrupted in two ways:
            // 1. A real stack overflow, in which case we let the caller throw the
            //    exception.
            // 2. The stack guard was used to interrupt execution for another purpose,
            //    forcing the call through the runtime system.
            if StackLimitCheck::js_has_overflowed(&raw const check, 0) {
                return RegExp::INTERNAL_REGEXP_EXCEPTION;
            } else if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::AnyEffect) {
                return RegExp::INTERNAL_REGEXP_RETRY;
            }
        } else {
            let _handles = rt::scoped(HandleScope::new((*this).isolate));
            let bytecode_handle =
                DirectHandle::<TrustedByteArray>::with_object((*this).bytecode_object, (*this).isolate);
            let input_handle = DirectHandle::<String>::with_object((*this).input_object, (*this).isolate);
            if StackLimitCheck::js_has_overflowed(&raw const check, 0) {
                // We abort the interpreter now anyway, so gc can't invalidate any
                // pointers.
                Isolate::stack_overflow((*this).isolate);
                return RegExp::INTERNAL_REGEXP_EXCEPTION;
            } else if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::AnyEffect) {
                // TODO(mbid): Is this really equivalent to whether the string is
                // one-byte or two-byte? A comment at the declaration of
                // is_one_byte_representation_underneath says that this might fail for
                // external strings.
                let was_one_byte = String::is_one_byte_representation_underneath((*this).input_object);
                let result =
                    StackGuard::handle_interrupts(Isolate::stack_guard((*this).isolate), InterruptLevel::AnyEffect);
                if is_exception_hole_object(result) {
                    return RegExp::INTERNAL_REGEXP_EXCEPTION;
                }
                // If we changed between a LATIN1 and a UC16 string, we need to restart
                // regexp matching with the appropriate template instantiation of
                // raw_match.
                if String::is_one_byte_representation_underneath(input_handle.deref()) != was_one_byte {
                    return RegExp::INTERNAL_REGEXP_RETRY;
                }
                // Update objects and pointers in case they have changed during gc.
                (*this).bytecode_object = bytecode_handle.deref();
                (*this).bytecode =
                    to_instruction_vector((*this).bytecode_object, (*this).no_gc).to_instruction_vector();
                (*this).input_object = input_handle.deref();
                (*this).input = <Tagged<String> as ToCharacterVector<Character>>::to_character_vector(
                    (*this).input_object,
                    &raw const (*this).no_gc,
                );
            }
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }

    /// Change the current input index for future calls to `find_next_match`.
    #[inline]
    pub unsafe fn set_input_index(this: *mut Self, new_input_index: i32) { (*this).input_index = new_input_index; }

    /// Find the next match and return the corresponding capture registers and
    /// write its capture registers to `best_match_thread`.  The search starts
    /// at the current `input_index`.  Returns RegExp::INTERNAL_REGEXP_SUCCESS if
    /// execution could finish regularly (with or without a match) and an error
    /// code due to interrupt otherwise.
    #[inline]
    pub unsafe fn find_next_match(this: *mut Self) -> i32
    where
        Self: RunActiveThreadsToEnd,
    {
        // TODO(mbid,v8:10765): Can we get around resetting `pc_last_input_index`
        // here? As long as
        //
        //   pc_last_input_index[pc] < input_index
        //
        // for all possible program counters pc that are reachable without input
        // from pc = 0 and
        //
        //   pc_last_input_index[k] <= input_index
        //
        // for all k > 0 hold I think everything should be fine.  Maybe we can do
        // something about this in `set_input_index`.
        fill::<*mut LastInputIndex<Character>, LastInputIndex<Character>>(
            (*this).pc_last_input_index.begin(),
            (*this).pc_last_input_index.end(),
            &LastInputIndex::<Character>::new(),
        );
        // Clean up left-over data from a previous call to find_next_match.
        for t in rt::values(
            ZoneList::<InterpreterThread<Character>>::begin_mut(&raw mut (*this).blocked_threads),
            ZoneList::<InterpreterThread<Character>>::end_mut(&raw mut (*this).blocked_threads),
        ) {
            Self::destroy_thread(this, t);
        }
        ZoneList::<InterpreterThread<Character>>::rewind(&raw mut (*this).blocked_threads, 0);
        for t in rt::values(
            ZoneList::<InterpreterThread<Character>>::begin_mut(&raw mut (*this).active_threads),
            ZoneList::<InterpreterThread<Character>>::end_mut(&raw mut (*this).active_threads),
        ) {
            Self::destroy_thread(this, t);
        }
        ZoneList::<InterpreterThread<Character>>::rewind(&raw mut (*this).active_threads, 0);
        if __optional_storage_base::<InterpreterThread<Character>, OptionalDestructBaseTrue<InterpreterThread<Character>>>::has_value_2(&raw const (*this).best_match_thread.base.base.base.base.base) {
            Self::destroy_thread(this, *optional::<InterpreterThread<Character>>::deref_mut_2(&raw mut (*this).best_match_thread));
            optional::<InterpreterThread<Character>>::assign(&raw mut (*this).best_match_thread, NULLOPT);
        }
        ZoneList::<InterpreterThread<Character>>::add_interpreter_thread(
            &raw mut (*this).active_threads,
            &Self::new_empty_thread(this, 0),
            (*this).zone,
        );
        if (*this).only_captureless_lookbehinds {
            let mut i: i32 = 0;
            while i < ZoneList::<LookaroundInfo<Character>>::length(&raw const (*this).lookarounds) {
                ZoneList::<InterpreterThread<Character>>::add_interpreter_thread(
                    &raw mut (*this).active_threads,
                    &Self::new_empty_thread(
                        this,
                        (*ZoneList::<LookaroundInfo<Character>>::at(&raw const (*this).lookarounds, i)).match_pc,
                    ),
                    (*this).zone,
                );
                i += 1;
            }
        }
        let err_code = <Self as RunActiveThreadsToEnd>::run_active_threads_to_end(this);
        if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
            return err_code;
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }

    /// Run an active thread `t` until it executes a CONSUME_RANGE or ACCEPT
    /// or RANGE_COUNT instruction, or its PC value was already processed.
    /// - If processing of `t` can't continue because of CONSUME_RANGE or
    ///   RANGE_COUNT, it is pushed on `blocked_threads`.
    /// - If `t` executes ACCEPT, set `best_match` according to `t.match_begin` and
    ///   the current input index. All remaining `active_threads` are discarded.
    #[inline]
    pub unsafe fn run_active_thread(this: *mut Self, mut t: InterpreterThread<Character>) -> i32
    where
        AssertionType: SatisfiesAssertion<Character>,
    {
        loop {
            sbxcheck_ge!(t.pc, 0, c"t.pc >= 0");
            let _cmp = cmp_lt_impl_i32_usize(t.pc, (*this).bytecode.size());
            rt::check!(_cmp, v8_fatal, c"t.pc < bytecode_.size()");
            (*this).clock = (*this).clock.wrapping_add(1);
            // Since the clock is a `uint64_t`, it is almost guaranteed
            // not to overflow. An `uint64_t` being at least 64 bits, it
            // would take at least a hundred years to overflow if the clock was
            // incremented at each cycle of a 3 GHz processor.
            if Self::is_pc_processed(this, t.pc, t.consumed_since_last_quantifier) {
                Self::destroy_thread(this, t);
                return RegExp::INTERNAL_REGEXP_SUCCESS;
            }
            Self::mark_pc_processed(this, t.pc, t.consumed_since_last_quantifier);
            let mut inst = *(*this).bytecode.index(t.pc as usize);
            match inst.opcode {
                InstructionOpcode::CONSUME_RANGE | InstructionOpcode::RANGE_COUNT => {
                    ZoneList::<InterpreterThread<Character>>::add_interpreter_thread(
                        &raw mut (*this).blocked_threads,
                        &raw const t,
                        (*this).zone,
                    );
                    return RegExp::INTERNAL_REGEXP_SUCCESS;
                }
                InstructionOpcode::ASSERTION => {
                    if !<AssertionType as SatisfiesAssertion<Character>>::satisfies_assertion(
                        *inst.payload.assertion_type(),
                        (*this).input,
                        (*this).input_index,
                    ) {
                        Self::destroy_thread(this, t);
                        return RegExp::INTERNAL_REGEXP_SUCCESS;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::FORK => {
                    let mut fork = Self::new_uninitialized_thread(this, *inst.payload.pc());
                    fork.consumed_since_last_quantifier = t.consumed_since_last_quantifier;
                    let fork_registers = Self::get_register_array(this, fork);
                    let t_registers = Self::get_register_array(this, t);
                    copy::<*mut i32, *mut i32, *mut i32>(
                        t_registers.begin(),
                        t_registers.end(),
                        fork_registers.begin(),
                    );
                    if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_bool() {
                        let fork_quantifier_clocks = Self::get_quantifier_clock_array(this, fork);
                        let t_fork_quantifier_clocks = Self::get_quantifier_clock_array(this, t);
                        copy::<*mut usize, *mut usize, *mut usize>(
                            t_fork_quantifier_clocks.begin(),
                            t_fork_quantifier_clocks.end(),
                            fork_quantifier_clocks.begin(),
                        );
                        let fork_capture_clocks = Self::get_capture_clock_array(this, fork);
                        let t_fork_capture_clocks = Self::get_capture_clock_array(this, t);
                        copy::<*mut usize, *mut usize, *mut usize>(
                            t_fork_capture_clocks.begin(),
                            t_fork_capture_clocks.end(),
                            fork_capture_clocks.begin(),
                        );
                        if !(*this).only_captureless_lookbehinds {
                            let fork_lookaround_match_index = Self::get_lookaround_match_index_array(this, fork);
                            let t_fork_lookaround_match_index = Self::get_lookaround_match_index_array(this, t);
                            copy::<*mut i32, *mut i32, *mut i32>(
                                t_fork_lookaround_match_index.begin(),
                                t_fork_lookaround_match_index.end(),
                                fork_lookaround_match_index.begin(),
                            );
                            let fork_lookaround_clocks = Self::get_lookaround_clock_array(this, fork);
                            let t_fork_lookaround_clocks = Self::get_lookaround_clock_array(this, t);
                            copy::<*mut usize, *mut usize, *mut usize>(
                                t_fork_lookaround_clocks.begin(),
                                t_fork_lookaround_clocks.end(),
                                fork_lookaround_clocks.begin(),
                            );
                        }
                    }
                    ZoneList::<InterpreterThread<Character>>::add_interpreter_thread(
                        &raw mut (*this).active_threads,
                        &raw const fork,
                        (*this).zone,
                    );
                    if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_bool() {
                        let err_code = Self::check_memory_consumption(this);
                        if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                            return err_code;
                        }
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::JMP => {
                    t.pc = *inst.payload.pc();
                }
                InstructionOpcode::ACCEPT => {
                    if __optional_storage_base::<
                        InterpreterThread<Character>,
                        OptionalDestructBaseTrue<InterpreterThread<Character>>,
                    >::has_value_2(&raw const (*this).best_match_thread.base.base.base.base.base)
                    {
                        Self::destroy_thread(
                            this,
                            *optional::<InterpreterThread<Character>>::deref_mut_2(&raw mut (*this).best_match_thread),
                        );
                    }
                    optional::<InterpreterThread<Character>>::assign_v_interpreter_thread(
                        &raw mut (*this).best_match_thread,
                        &raw mut t,
                    );
                    for s in rt::values(
                        ZoneList::<InterpreterThread<Character>>::begin_mut(&raw mut (*this).active_threads),
                        ZoneList::<InterpreterThread<Character>>::end_mut(&raw mut (*this).active_threads),
                    ) {
                        Self::destroy_thread(this, s);
                    }
                    ZoneList::<InterpreterThread<Character>>::rewind(&raw mut (*this).active_threads, 0);
                    return RegExp::INTERNAL_REGEXP_SUCCESS;
                }
                InstructionOpcode::SET_QUANTIFIER_TO_CLOCK => {
                    *Self::get_quantifier_clock_array(this, t).index(*inst.payload.quantifier_id() as usize) =
                        (*this).clock;
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::CLEAR_REGISTER => {
                    sbxcheck_bounds!(*inst.payload.register_index() as u32, (*this).register_count_per_match as u32, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *Self::get_register_array(this, t).index(*inst.payload.register_index() as usize) =
                        UNDEFINED_REGISTER_VALUE;
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::SET_REGISTER_TO_CP => {
                    sbxcheck_bounds!(*inst.payload.register_index() as u32, (*this).register_count_per_match as u32, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *Self::get_register_array(this, t).index(*inst.payload.register_index() as usize) =
                        (*this).input_index;
                    if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_bool() {
                        *Self::get_capture_clock_array(this, t).index(*inst.payload.register_index() as usize) =
                            (*this).clock;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::FILTER_QUANTIFIER
                | InstructionOpcode::FILTER_GROUP
                | InstructionOpcode::FILTER_LOOKAROUND
                | InstructionOpcode::FILTER_CHILD => {
                    unreachable!();
                }
                InstructionOpcode::BEGIN_LOOP => {
                    t.consumed_since_last_quantifier = ConsumedCharacter::DidNotConsume;
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::END_LOOP => {
                    // If the thread did not consume any character during a whole
                    // quantifier iteration,then it must be destroyed, since quantifier
                    // repetitions are not allowed to match the empty string.
                    if matches!(t.consumed_since_last_quantifier, ConsumedCharacter::DidNotConsume) {
                        Self::destroy_thread(this, t);
                        return RegExp::INTERNAL_REGEXP_SUCCESS;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::START_LOOKAROUND => {
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::END_LOOKAROUND => {
                    if __optional_storage_base::<
                        InterpreterThread<Character>,
                        OptionalDestructBaseTrue<InterpreterThread<Character>>,
                    >::has_value_2(&raw const (*this).best_match_thread.base.base.base.base.base)
                    {
                        Self::destroy_thread(
                            this,
                            *optional::<InterpreterThread<Character>>::deref_mut_2(&raw mut (*this).best_match_thread),
                        );
                    }
                    optional::<InterpreterThread<Character>>::assign_v_interpreter_thread(
                        &raw mut (*this).best_match_thread,
                        &raw mut t,
                    );
                    for s in rt::values(
                        ZoneList::<InterpreterThread<Character>>::begin_mut(&raw mut (*this).active_threads),
                        ZoneList::<InterpreterThread<Character>>::end_mut(&raw mut (*this).active_threads),
                    ) {
                        Self::destroy_thread(this, s);
                    }
                    ZoneList::<InterpreterThread<Character>>::rewind(&raw mut (*this).active_threads, 0);
                    return RegExp::INTERNAL_REGEXP_SUCCESS;
                }
                InstructionOpcode::WRITE_LOOKAROUND_TABLE => {
                    // Reaching this instruction means that the current lookaround thread
                    // has found a match and needs to be destroyed. Since the lookaround
                    // is verified at this position, we update the `lookaround_table`.

                    if !(*this).only_captureless_lookbehinds {
                        let _cmp = cmp_lt_impl_lhs_usize(
                            (*this).current_lookaround as u32,
                            ZoneVector::<ZoneVector<bool>>::size(optional_2::<
                                ZoneVector<ZoneVector<bool>>,
                                OptionalMoveBaseBoolZoneVector,
                            >::arrow_mut_2(
                                &raw mut (*this).lookaround_table
                            )),
                        );
                        rt::check!(_cmp, v8_fatal, c"static_cast<std::make_unsigned_t<decltype(current_lookaround_)>>(current_lookaround_) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        *ZoneVector::<bool>::index_mut(
                            ZoneVector::<ZoneVector<bool>>::index_mut(
                                optional_2::<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVector>::deref_mut(
                                    &raw mut (*this).lookaround_table,
                                ),
                                (*this).current_lookaround as usize,
                            ),
                            (*this).input_index as usize,
                        ) = true;
                    } else {
                        sbxcheck_bounds!(*inst.payload.lookaround_id() as u32, ZoneList::<bool>::length(optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::arrow_mut_2(&raw mut (*this).lookbehind_table)) as u32, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround_id)>>(inst.payload.lookaround_id) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        ZoneList::<bool>::set(
                            optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::arrow_mut_2(
                                &raw mut (*this).lookbehind_table,
                            ),
                            *inst.payload.lookaround_id(),
                            true,
                        );
                    }
                    Self::destroy_thread(this, t);
                    return RegExp::INTERNAL_REGEXP_SUCCESS;
                }
                InstructionOpcode::READ_LOOKAROUND_TABLE => {
                    // Destroy the thread if the corresponding lookaround did or did not
                    // complete a match at the current position (depending on whether or
                    // not the lookaround is positive). The lookaround priority list
                    // ensures that all the relevant lookarounds has already been run.

                    if !(*this).only_captureless_lookbehinds {
                        let _cmp = cmp_lt_impl_lhs_usize(
                            (*inst.payload.lookaround()).index(),
                            ZoneVector::<ZoneVector<bool>>::size(optional_2::<
                                ZoneVector<ZoneVector<bool>>,
                                OptionalMoveBaseBoolZoneVector,
                            >::arrow_mut_2(
                                &raw mut (*this).lookaround_table
                            )),
                        );
                        rt::check!(_cmp, v8_fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround.index())>>(inst.payload.lookaround.index()) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        if *ZoneVector::<bool>::index_mut(
                            ZoneVector::<ZoneVector<bool>>::index_mut(
                                optional_2::<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVector>::deref_mut(
                                    &raw mut (*this).lookaround_table,
                                ),
                                (*inst.payload.lookaround()).index() as usize,
                            ),
                            (*this).input_index as usize,
                        ) != (*inst.payload.lookaround()).is_positive()
                        {
                            Self::destroy_thread(this, t);
                            return RegExp::INTERNAL_REGEXP_SUCCESS;
                        }
                        // Store the match informations for positive lookarounds.
                        if (*inst.payload.lookaround()).is_positive() && !(*this).only_captureless_lookbehinds {
                            *Self::get_lookaround_clock_array(this, t)
                                .index((*inst.payload.lookaround()).index() as usize) = (*this).clock;
                            *Self::get_lookaround_match_index_array(this, t)
                                .index((*inst.payload.lookaround()).index() as usize) = (*this).input_index;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    } else {
                        let lookbehind_index = (*inst.payload.lookaround()).index() as i32;
                        sbxcheck_bounds!(lookbehind_index as u32, ZoneList::<bool>::length(optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::arrow_mut_2(&raw mut (*this).lookbehind_table)) as u32, c"static_cast<std::make_unsigned_t<decltype(lookbehind_index)>>(lookbehind_index) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        if *ZoneList::<bool>::at(
                            optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::arrow_mut_2(
                                &raw mut (*this).lookbehind_table,
                            ),
                            lookbehind_index,
                        ) != (*inst.payload.lookaround()).is_positive()
                        {
                            Self::destroy_thread(this, t);
                            return RegExp::INTERNAL_REGEXP_SUCCESS;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    }
                }
            }
        }
    }

    /// Run each active thread until it can't continue without further input.
    /// `active_threads` is empty afterwards.  `blocked_threads` are sorted from
    /// low to high priority.
    #[inline]
    pub unsafe fn run_active_threads(this: *mut Self) -> i32
    where
        AssertionType: SatisfiesAssertion<Character>,
    {
        while !ZoneList::<InterpreterThread<Character>>::is_empty(&raw const (*this).active_threads) {
            let err_code = Self::run_active_thread(
                this,
                ZoneList::<InterpreterThread<Character>>::remove_last(&raw mut (*this).active_threads),
            );
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }

    /// Unblock all blocked_threads by feeding them an `input_char`.  Should only
    /// be called with `input_index` pointing to the character *after*
    /// `input_char` so that `pc_last_input_index` is updated correctly.
    #[inline]
    pub unsafe fn flush_blocked_threads(this: *mut Self, input_char: u16) {
        // The threads in blocked_threads are sorted from high to low priority,
        // but active_threads needs to be sorted from low to high priority, so we
        // need to activate blocked threads in reverse order.
        let mut i =
            ZoneList::<InterpreterThread<Character>>::length(&raw const (*this).blocked_threads).wrapping_sub(1);
        while i >= 0 {
            let mut t = *ZoneList::<InterpreterThread<Character>>::index(&raw const (*this).blocked_threads, i);
            // Number of ranges to check.
            let mut ranges: i32 = 1;
            // Consume success.
            let mut has_matched = false;
            if matches!((*(*this).bytecode.index(t.pc as usize)).opcode, InstructionOpcode::RANGE_COUNT) {
                ranges = (*(*this).bytecode.index(t.pc as usize)).payload.num_ranges;
                t.pc = t.pc.wrapping_add(1);
            }
            // pc of the instruction after all ranges.
            let next_pc = t.pc.wrapping_add(ranges);
            // Checking all ranges.
            for pc in t.pc..next_pc {
                let mut inst = *(*this).bytecode.index(pc as usize);
                let range = *inst.payload.consume_range();
                if input_char >= range.min && input_char <= range.max {
                    // The current char matches the current range.
                    t.pc = next_pc;
                    t.consumed_since_last_quantifier = ConsumedCharacter::DidConsume;
                    has_matched = true;
                    break;
                }
            }
            if has_matched {
                ZoneList::<InterpreterThread<Character>>::add_interpreter_thread(
                    &raw mut (*this).active_threads,
                    &raw const t,
                    (*this).zone,
                );
            } else {
                Self::destroy_thread(this, t);
            }
            i -= 1;
        }
        ZoneList::<InterpreterThread<Character>>::rewind(&raw mut (*this).blocked_threads, 0);
    }

    #[inline]
    pub unsafe fn found_match(this: *const Self) -> bool {
        __optional_storage_base::<InterpreterThread<Character>, OptionalDestructBaseTrue<InterpreterThread<Character>>>::has_value_2(&raw const (*this).best_match_thread.base.base.base.base.base)
    }

    /// Checks that the approximative memory usage does not go past a fixed
    /// threshold. Returns the appropriate error code.
    #[inline]
    pub unsafe fn check_memory_consumption(this: *mut Self) -> i32 {
        // Computes an approximation of the total current memory usage of the
        // interpreter. It is based only on the threads' consumption, since the rest
        // is negligible in comparison.
        let approx = (ZoneList::<InterpreterThread<Character>>::length(&raw const (*this).blocked_threads)
            .wrapping_add(ZoneList::<InterpreterThread<Character>>::length(&raw const (*this).active_threads))
            as usize)
            .wrapping_mul((*this).memory_consumption_per_thread);
        let enough_memory = approx
            < V8_FLAGS
                .experimental_regexp_engine_capture_group_opt_max_memory_usage
                .to_usize()
                .wrapping_mul(MB as usize);
        if enough_memory {
            return RegExp::INTERNAL_REGEXP_SUCCESS;
        }
        // For Call From JS the exception is thrown in the Builtin
        // (regexp_exec_internal)
        if matches!((*this).call_origin, RegExpCallOrigin::FromRuntime) {
            // Allow allocation for exception.
            Isolate::stack_overflow((*this).isolate);
        }
        RegExp::INTERNAL_REGEXP_EXCEPTION
    }

    #[inline]
    pub unsafe fn get_register_array(this: *mut Self, t: InterpreterThread<Character>) -> Vector<i32> {
        Vector::<i32>::with_data(t.register_array_begin, (*this).register_count_per_match as usize)
    }

    #[inline]
    pub unsafe fn get_lookaround_match_index_array(this: *mut Self, t: InterpreterThread<Character>) -> Vector<i32> {
        Vector::<i32>::with_data(
            t.lookaround_match_index_array_begin,
            ZoneVector::<ZoneVector<bool>>::size(optional_2::<
                ZoneVector<ZoneVector<bool>>,
                OptionalMoveBaseBoolZoneVector,
            >::arrow_mut_2(&raw mut (*this).lookaround_table)),
        )
    }

    #[inline]
    pub unsafe fn get_quantifier_clock_array(this: *mut Self, t: InterpreterThread<Character>) -> Vector<usize> {
        Vector::<usize>::with_data(t.quantifier_clock_array_begin, (*this).quantifier_count as usize)
    }

    #[inline]
    pub unsafe fn get_capture_clock_array(this: *mut Self, t: InterpreterThread<Character>) -> Vector<usize> {
        Vector::<usize>::with_data(t.captures_clock_array_begin, (*this).register_count_per_match as usize)
    }

    #[inline]
    pub unsafe fn get_lookaround_clock_array(this: *mut Self, t: InterpreterThread<Character>) -> Vector<usize> {
        Vector::<usize>::with_data(
            t.lookaround_clock_array_begin,
            ZoneVector::<ZoneVector<bool>>::size(optional_2::<
                ZoneVector<ZoneVector<bool>>,
                OptionalMoveBaseBoolZoneVector,
            >::arrow_mut_2(&raw mut (*this).lookaround_table)),
        )
    }

    #[inline]
    pub unsafe fn new_register_array_uninitialized(this: *mut Self) -> *mut i32 {
        RecyclingZoneAllocator::<i32>::allocate(
            &raw mut (*this).register_array_allocator,
            (*this).register_count_per_match as usize,
        )
    }

    #[inline]
    pub unsafe fn new_register_array(this: *mut Self, fill_value: i32) -> *mut i32 {
        let array_begin = Self::new_register_array_uninitialized(this);
        let array_end = array_begin.offset((*this).register_count_per_match as isize);
        fill::<*mut i32, i32>(array_begin, array_end, &raw const fill_value);
        array_begin
    }

    #[inline]
    pub unsafe fn free_register_array(this: *mut Self, register_array_begin: *mut i32) {
        RecyclingZoneAllocator::<i32>::deallocate(
            &raw mut (*this).register_array_allocator,
            register_array_begin,
            (*this).register_count_per_match as usize,
        );
    }

    #[inline]
    pub unsafe fn new_lookaround_match_index_array_uninitialized(this: *mut Self) -> *mut i32 {
        RecyclingZoneAllocator::<i32>::allocate(
            optional::<RecyclingZoneAllocator<i32>>::arrow_mut(&raw mut (*this).lookaround_match_index_array_allocator),
            ZoneVector::<ZoneVector<bool>>::size(optional_2::<
                ZoneVector<ZoneVector<bool>>,
                OptionalMoveBaseBoolZoneVector,
            >::arrow_mut_2(&raw mut (*this).lookaround_table)),
        )
    }

    #[inline]
    pub unsafe fn new_lookaround_match_index_array(this: *mut Self, fill_value: i32) -> *mut i32 {
        let array_begin = Self::new_lookaround_match_index_array_uninitialized(this);
        let array_end = array_begin.add(ZoneVector::<ZoneVector<bool>>::size(optional_2::<
            ZoneVector<ZoneVector<bool>>,
            OptionalMoveBaseBoolZoneVector,
        >::arrow_mut_2(
            &raw mut (*this).lookaround_table
        )));
        fill::<*mut i32, i32>(array_begin, array_end, &raw const fill_value);
        array_begin
    }

    #[inline]
    pub unsafe fn free_lookaround_match_index_array(this: *mut Self, lookaround_match_index_array_begin: *mut i32) {
        RecyclingZoneAllocator::<i32>::deallocate(
            optional::<RecyclingZoneAllocator<i32>>::arrow_mut(&raw mut (*this).lookaround_match_index_array_allocator),
            lookaround_match_index_array_begin,
            ZoneVector::<ZoneVector<bool>>::size(optional_2::<
                ZoneVector<ZoneVector<bool>>,
                OptionalMoveBaseBoolZoneVector,
            >::arrow_mut_2(&raw mut (*this).lookaround_table)),
        );
    }

    #[inline]
    pub unsafe fn new_quantifier_clock_array_uninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator::<usize>::allocate(
            optional::<RecyclingZoneAllocator<usize>>::arrow_mut(&raw mut (*this).quantifier_array_allocator),
            (*this).quantifier_count as usize,
        )
    }

    #[inline]
    pub unsafe fn new_quantifier_clock_array(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::new_quantifier_clock_array_uninitialized(this);
        let array_end = array_begin.offset((*this).quantifier_count as isize);
        fill::<*mut usize, usize>(array_begin, array_end, &raw const fill_value);
        array_begin
    }

    #[inline]
    pub unsafe fn free_quantifier_clock_array(this: *mut Self, quantifier_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator::<usize>::deallocate(
            optional::<RecyclingZoneAllocator<usize>>::arrow_mut(&raw mut (*this).quantifier_array_allocator),
            quantifier_clock_array_begin,
            (*this).quantifier_count as usize,
        );
    }

    #[inline]
    pub unsafe fn new_capture_clock_array_uninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator::<usize>::allocate(
            optional::<RecyclingZoneAllocator<usize>>::arrow_mut(&raw mut (*this).capture_clock_array_allocator),
            (*this).register_count_per_match as usize,
        )
    }

    #[inline]
    pub unsafe fn new_capture_clock_array(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::new_capture_clock_array_uninitialized(this);
        let array_end = array_begin.offset((*this).register_count_per_match as isize);
        fill::<*mut usize, usize>(array_begin, array_end, &raw const fill_value);
        array_begin
    }

    #[inline]
    pub unsafe fn free_capture_clock_array(this: *mut Self, capture_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator::<usize>::deallocate(
            optional::<RecyclingZoneAllocator<usize>>::arrow_mut(&raw mut (*this).capture_clock_array_allocator),
            capture_clock_array_begin,
            (*this).register_count_per_match as usize,
        );
    }

    #[inline]
    pub unsafe fn new_lookaround_clock_array_uninitialized(this: *mut Self) -> *mut usize {
        RecyclingZoneAllocator::<usize>::allocate(
            optional::<RecyclingZoneAllocator<usize>>::arrow_mut(&raw mut (*this).lookaround_clock_array_allocator),
            ZoneVector::<ZoneVector<bool>>::size(optional_2::<
                ZoneVector<ZoneVector<bool>>,
                OptionalMoveBaseBoolZoneVector,
            >::arrow_mut_2(&raw mut (*this).lookaround_table)),
        )
    }

    #[inline]
    pub unsafe fn new_lookaround_clock_array(this: *mut Self, fill_value: usize) -> *mut usize {
        let array_begin = Self::new_lookaround_clock_array_uninitialized(this);
        let array_end = array_begin.add(ZoneVector::<ZoneVector<bool>>::size(optional_2::<
            ZoneVector<ZoneVector<bool>>,
            OptionalMoveBaseBoolZoneVector,
        >::arrow_mut_2(
            &raw mut (*this).lookaround_table
        )));
        fill::<*mut usize, usize>(array_begin, array_end, &raw const fill_value);
        array_begin
    }

    #[inline]
    pub unsafe fn free_lookaround_clock_array(this: *mut Self, lookaround_clock_array_begin: *mut usize) {
        RecyclingZoneAllocator::<usize>::deallocate(
            optional::<RecyclingZoneAllocator<usize>>::arrow_mut(&raw mut (*this).lookaround_clock_array_allocator),
            lookaround_clock_array_begin,
            ZoneVector::<ZoneVector<bool>>::size(optional_2::<
                ZoneVector<ZoneVector<bool>>,
                OptionalMoveBaseBoolZoneVector,
            >::arrow_mut_2(&raw mut (*this).lookaround_table)),
        );
    }

    /// Creates an `InterpreterThread` at the given pc and allocates its arrays.
    /// The register array is initialized to `UNDEFINED_REGISTER_VALUE`. The clocks'
    /// arrays are set to `nullptr` if irrelevant, or initialized to 0.
    #[inline]
    pub unsafe fn new_empty_thread(this: *mut Self, pc: i32) -> InterpreterThread<Character> {
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_bool() {
            InterpreterThread::<Character>::new(
                pc,
                Self::new_register_array(this, UNDEFINED_REGISTER_VALUE),
                if (*this).only_captureless_lookbehinds {
                    std::ptr::null_mut::<i32>()
                } else {
                    Self::new_lookaround_match_index_array(this, UNDEFINED_MATCH_INDEX_VALUE)
                },
                Self::new_quantifier_clock_array(this, 0),
                Self::new_capture_clock_array(this, 0),
                if (*this).only_captureless_lookbehinds {
                    std::ptr::null_mut::<usize>()
                } else {
                    Self::new_lookaround_clock_array(this, 0)
                },
                ConsumedCharacter::DidConsume,
            )
        } else {
            InterpreterThread::<Character>::new(
                pc,
                Self::new_register_array(this, UNDEFINED_REGISTER_VALUE),
                std::ptr::null_mut::<i32>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                ConsumedCharacter::DidConsume,
            )
        }
    }

    /// Creates an `InterpreterThread` at the given pc and allocates its arrays.
    /// The clocks' arrays are set to `nullptr` if irrelevant. All arrays are left
    /// uninitialized.
    #[inline]
    pub unsafe fn new_uninitialized_thread(this: *mut Self, pc: i32) -> InterpreterThread<Character> {
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_bool() {
            InterpreterThread::<Character>::new(
                pc,
                Self::new_register_array_uninitialized(this),
                if (*this).only_captureless_lookbehinds {
                    std::ptr::null_mut::<i32>()
                } else {
                    Self::new_lookaround_match_index_array_uninitialized(this)
                },
                Self::new_quantifier_clock_array_uninitialized(this),
                Self::new_capture_clock_array_uninitialized(this),
                if (*this).only_captureless_lookbehinds {
                    std::ptr::null_mut::<usize>()
                } else {
                    Self::new_lookaround_clock_array_uninitialized(this)
                },
                ConsumedCharacter::DidConsume,
            )
        } else {
            InterpreterThread::<Character>::new(
                pc,
                Self::new_register_array_uninitialized(this),
                std::ptr::null_mut::<i32>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                std::ptr::null_mut::<usize>(),
                ConsumedCharacter::DidConsume,
            )
        }
    }

    #[inline]
    pub unsafe fn get_filtered_registers(
        this: *mut Self,
        mut main_thread: InterpreterThread<Character>,
        filtered_registers: *mut Vector<i32>,
    ) -> i32
    where
        Self: RunActiveThreadsToEnd,
    {
        if !(*this).only_captureless_lookbehinds {
            let err_code = Self::fill_lookaround_captures(this, &raw mut main_thread);
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
        }
        let registers = Self::get_register_array(this, main_thread);
        if (*this).filter_groups_pc.base.base.base.base.base.has_value() {
            *filtered_registers = Vector::<i32>::with_data(
                Self::new_register_array(this, UNDEFINED_REGISTER_VALUE),
                (*this).register_count_per_match as usize,
            );
            *(*filtered_registers).index(0) = *registers.index(0);
            *(*filtered_registers).index(1) = *registers.index(1);
            *filtered_registers = FilterGroups::filter(
                *optional::<i32>::deref_mut(&raw mut (*this).filter_groups_pc),
                Self::get_register_array(this, main_thread),
                Self::get_quantifier_clock_array(this, main_thread),
                Self::get_capture_clock_array(this, main_thread),
                if (*this).only_captureless_lookbehinds {
                    optional::<Vector<usize>>::from_nullopt_t(NULLOPT)
                } else {
                    optional::<Vector<usize>>::from_v(Self::get_lookaround_clock_array(this, main_thread))
                },
                *filtered_registers,
                (*this).bytecode,
                (*this).zone,
            );
        } else {
            *filtered_registers = registers;
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }

    #[inline]
    pub unsafe fn destroy_thread(this: *mut Self, t: InterpreterThread<Character>) {
        Self::free_register_array(this, t.register_array_begin);
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_bool() {
            Self::free_quantifier_clock_array(this, t.quantifier_clock_array_begin);
            Self::free_capture_clock_array(this, t.captures_clock_array_begin);
            if !(*this).only_captureless_lookbehinds {
                Self::free_lookaround_clock_array(this, t.lookaround_clock_array_begin);
                Self::free_lookaround_match_index_array(this, t.lookaround_match_index_array_begin);
            }
        }
    }

    /// It is redundant to have two threads t, t0 execute at the same PC and
    /// consumed_since_last_quantifier values, because one of t, t0 matches iff the
    /// other does.  We can thus discard the one with lower priority.  We check
    /// whether a thread executed at some PC value by recording for every possible
    /// value of PC what the value of input_index was the last time a thread
    /// executed at PC. If a thread tries to continue execution at a PC value that
    /// we have seen before at the current input index, we abort it. (We execute
    /// threads with higher priority first, so the second thread is guaranteed to
    /// have lower priority.)
    ///
    /// Check whether we've seen an active thread with a given pc and
    /// consumed_since_last_quantifier value since the last increment of
    /// `input_index`.
    #[inline]
    pub unsafe fn is_pc_processed(this: *mut Self, pc: i32, consumed_since_last_quantifier: ConsumedCharacter) -> bool {
        match consumed_since_last_quantifier {
            ConsumedCharacter::DidConsume => {
                (*(*this).pc_last_input_index.index(pc as usize)).having_consumed_character == (*this).input_index
            }
            ConsumedCharacter::DidNotConsume => {
                (*(*this).pc_last_input_index.index(pc as usize)).not_having_consumed_character == (*this).input_index
            }
        }
    }

    /// Mark a pc as having been processed since the last increment of
    /// `input_index`.
    #[inline]
    pub unsafe fn mark_pc_processed(this: *mut Self, pc: i32, consumed_since_last_quantifier: ConsumedCharacter) {
        match consumed_since_last_quantifier {
            ConsumedCharacter::DidConsume => {
                (*(*this).pc_last_input_index.index(pc as usize)).having_consumed_character = (*this).input_index;
            }
            ConsumedCharacter::DidNotConsume => {
                (*(*this).pc_last_input_index.index(pc as usize)).not_having_consumed_character = (*this).input_index;
            }
        }
    }
}

/// The state of a "thread" executing experimental regexp bytecode.  (Not to
/// be confused with an OS thread.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterThread<Character> {
    /// This thread's program counter, i.e. the index within `bytecode` of the
    /// next instruction to be executed.
    pub pc: i32,
    /// Pointer to the array of registers, which is always size
    /// `register_count_per_match`.  Should be deallocated with
    /// `register_array_allocator`.
    pub register_array_begin: *mut i32,
    /// Pointer to an array containing the input index when the thread did match
    /// a lookaround. Should be deallocated with
    /// `lookaround_match_index_array_allocator`.
    pub lookaround_match_index_array_begin: *mut i32,
    /// Pointer to an array containing the clock when the
    /// register/quantifier/lookaround was last saved.  Should be deallocated
    /// with, respectively, `quantifier_array_allocator`,
    /// `capture_clock_array_allocator` and `lookaround_clock_array_allocator`.
    pub quantifier_clock_array_begin: *mut usize,
    pub captures_clock_array_begin: *mut usize,
    pub lookaround_clock_array_begin: *mut usize,
    /// Describe whether the thread consumed a character since it last entered a
    /// quantifier. Since quantifier iterations that match the empty string are
    /// not allowed, we need to distinguish threads that are allowed to exit a
    /// quantifier iteration from those that are not.
    pub consumed_since_last_quantifier: ConsumedCharacter,
    pub _of: std::marker::PhantomData<Character>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConsumedCharacter {
    DidConsume,
    DidNotConsume,
}

impl<Character: Copy> InterpreterThread<Character> {
    #[inline]
    pub unsafe fn new(
        pc: i32,
        register_array_begin: *mut i32,
        lookaround_match_index_array_begin: *mut i32,
        quantifier_clock_array_begin: *mut usize,
        capture_clock_array_begin: *mut usize,
        lookaround_clock_array_begin: *mut usize,
        consumed_since_last_quantifier: ConsumedCharacter,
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

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).pc = (*other).pc;
        (*this).register_array_begin = (*other).register_array_begin;
        (*this).lookaround_match_index_array_begin = (*other).lookaround_match_index_array_begin;
        (*this).quantifier_clock_array_begin = (*other).quantifier_clock_array_begin;
        (*this).captures_clock_array_begin = (*other).captures_clock_array_begin;
        (*this).lookaround_clock_array_begin = (*other).lookaround_clock_array_begin;
        (*this).consumed_since_last_quantifier = (*other).consumed_since_last_quantifier;
        this
    }
}

/// Stores the last input index at which a thread was activated for a given pc.
/// Two values are stored, depending on the value
/// consumed_since_last_quantifier of the thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LastInputIndex<Character> {
    pub having_consumed_character: i32,
    pub not_having_consumed_character: i32,
    pub _of: std::marker::PhantomData<Character>,
}

impl<Character: Copy> LastInputIndex<Character> {
    #[inline]
    pub unsafe fn new() -> Self { Self::with_having_consumed_character(-1, -1) }

    #[inline]
    pub unsafe fn with_having_consumed_character(
        having_consumed_character: i32,
        not_having_consumed_character: i32,
    ) -> Self {
        Self { having_consumed_character, not_having_consumed_character, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookaroundInfo<Character> {
    pub match_pc: i32,
    pub capture_pc: i32,
    pub type_: LookaroundType,
    pub _of: std::marker::PhantomData<Character>,
}

impl NfaInterpreter<u8> {
    #[inline]
    pub unsafe fn run_active_threads_to_end(this: *mut Self) -> i32 {
        // Run the initial thread, potentially forking new threads, until every
        // thread is blocked without further input.
        let error_code = Self::run_active_threads(this);
        if error_code != RegExp::INTERNAL_REGEXP_SUCCESS {
            return error_code;
        }
        // We stop if one of the following conditions hold:
        // - We have exhausted the entire input.
        // - We have found a match at some point, and there are no remaining
        //   threads with higher priority than the thread that produced the match.
        //   Threads with low priority have been aborted earlier, and the remaining
        //   threads are blocked here, so the latter simply means that
        //   `blocked_threads` is empty.
        while if (*this).reverse {
            0 < (*this).input_index && (*this).input_index <= (*this).input.length()
        } else {
            0 <= (*this).input_index && (*this).input_index < (*this).input.length()
        } && !(Self::found_match(this)
            && ZoneList::<InterpreterThread<u8>>::is_empty(&raw const (*this).blocked_threads))
        {
            if OptionalStorageBaseBoolZoneList::has_value_2(
                &raw const (*this).lookbehind_table.base.base.base.base.base,
            ) {
                fill::<*mut bool, bool>(
                    ZoneList::<bool>::begin_mut(
                        optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::arrow_mut_2(
                            &raw mut (*this).lookbehind_table,
                        ),
                    ),
                    ZoneList::<bool>::end_mut(optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::arrow_mut_2(
                        &raw mut (*this).lookbehind_table,
                    )),
                    &false,
                );
            }
            if (*this).reverse {
                (*this).input_index = (*this).input_index.wrapping_sub(1);
            }
            let input_char = *(*this).input.index((*this).input_index as usize) as u16;
            if !(*this).reverse {
                (*this).input_index = (*this).input_index.wrapping_add(1);
            }
            if (*this).input_index % TICKS_BETWEEN_INTERRUPT_HANDLING == 0 {
                let err_code = Self::handle_interrupts(this);
                if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                    return err_code;
                }
            }
            // We unblock all blocked_threads by feeding them the input char.
            Self::flush_blocked_threads(this, input_char);
            // Run all threads until they block or accept.
            let error_code = Self::run_active_threads(this);
            if error_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return error_code;
            }
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }
}

impl NfaInterpreter<u16> {
    #[inline]
    pub unsafe fn run_active_threads_to_end(this: *mut Self) -> i32 {
        // Run the initial thread, potentially forking new threads, until every
        // thread is blocked without further input.
        let error_code = Self::run_active_threads(this);
        if error_code != RegExp::INTERNAL_REGEXP_SUCCESS {
            return error_code;
        }
        // We stop if one of the following conditions hold:
        // - We have exhausted the entire input.
        // - We have found a match at some point, and there are no remaining
        //   threads with higher priority than the thread that produced the match.
        //   Threads with low priority have been aborted earlier, and the remaining
        //   threads are blocked here, so the latter simply means that
        //   `blocked_threads` is empty.
        while if (*this).reverse {
            0 < (*this).input_index && (*this).input_index <= (*this).input.length()
        } else {
            0 <= (*this).input_index && (*this).input_index < (*this).input.length()
        } && !(Self::found_match(this)
            && ZoneList::<InterpreterThread<u16>>::is_empty(&raw const (*this).blocked_threads))
        {
            if OptionalStorageBaseBoolZoneList::has_value_2(
                &raw const (*this).lookbehind_table.base.base.base.base.base,
            ) {
                fill::<*mut bool, bool>(
                    ZoneList::<bool>::begin_mut(
                        optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::arrow_mut_2(
                            &raw mut (*this).lookbehind_table,
                        ),
                    ),
                    ZoneList::<bool>::end_mut(optional_2::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::arrow_mut_2(
                        &raw mut (*this).lookbehind_table,
                    )),
                    &false,
                );
            }
            if (*this).reverse {
                (*this).input_index = (*this).input_index.wrapping_sub(1);
            }
            let input_char = *(*this).input.index((*this).input_index as usize);
            if !(*this).reverse {
                (*this).input_index = (*this).input_index.wrapping_add(1);
            }
            if (*this).input_index % TICKS_BETWEEN_INTERRUPT_HANDLING == 0 {
                let err_code = Self::handle_interrupts(this);
                if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                    return err_code;
                }
            }
            // We unblock all blocked_threads by feeding them the input char.
            Self::flush_blocked_threads(this, input_char);
            // Run all threads until they block or accept.
            let error_code = Self::run_active_threads(this);
            if error_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return error_code;
            }
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }
}

pub const TICKS_BETWEEN_INTERRUPT_HANDLING: i32 = 64;

impl<Character: Copy> rt::Destroy for NfaInterpreter<Character> {
    #[inline(always)]
    unsafe fn destroy(this: *mut NfaInterpreter<Character>) { NfaInterpreter::<Character>::destroy(this) }
}

pub trait ToCharacterVector<Character>: Sized {
    unsafe fn to_character_vector(
        str_: Tagged<String>,
        no_gc: *const DisallowGarbageCollection,
    ) -> ConstVector<Character>;
}

pub trait RunActiveThreadsToEnd: Sized {
    unsafe fn run_active_threads_to_end(this: *mut Self) -> i32;
}

rt::forward!(NfaInterpreter<u8> as RunActiveThreadsToEnd: run_active_threads_to_end(this: *mut Self) -> i32 = NfaInterpreter::<u8>::run_active_threads_to_end);
rt::forward!(NfaInterpreter<u16> as RunActiveThreadsToEnd: run_active_threads_to_end(this: *mut Self) -> i32 = NfaInterpreter::<u16>::run_active_threads_to_end);

pub trait SatisfiesAssertion<Character>: Sized {
    unsafe fn satisfies_assertion(type_: AssertionType, context: ConstVector<Character>, position: i32) -> bool;
}

impl ExperimentalRegExpInterpreter {
    /// Executes a bytecode program in breadth-first NFA mode, without
    /// backtracking, to find matching substrings.  Tries to find up to
    /// `max_match_num` matches in `input`, starting at `start_index`.  Returns
    /// the actual number of matches found.  The boundaries of matching subranges
    /// are written to `matches_out`.  Provided in variants for one-byte and
    /// two-byte strings.
    pub unsafe fn find_matches(
        isolate: *mut Isolate,
        call_origin: RegExpCallOrigin,
        bytecode: Tagged<TrustedByteArray>,
        register_count_per_match: i32,
        input: Tagged<String>,
        start_index: i32,
        output_registers: *mut i32,
        output_register_count: i32,
        zone: *mut Zone,
    ) -> i32 {
        let no_gc = DisallowGarbageCollection::new();
        if {
            let mut t = rt::room!(FlatContent);
            String::get_flat_content(&raw mut t, input.arrow(), &raw const no_gc);
            FlatContent::is_one_byte(&raw mut t)
        } {
            rt::object!(
                interpreter = NfaInterpreter::<u8>::construct(
                    isolate,
                    call_origin,
                    bytecode,
                    register_count_per_match,
                    input,
                    start_index,
                    zone
                )
            );
            NfaInterpreter::<u8>::find_matches(interpreter, output_registers, output_register_count)
        } else {
            rt::object!(
                interpreter = NfaInterpreter::<u16>::construct(
                    isolate,
                    call_origin,
                    bytecode,
                    register_count_per_match,
                    input,
                    start_index,
                    zone
                )
            );
            NfaInterpreter::<u16>::find_matches(interpreter, output_registers, output_register_count)
        }
    }
}
