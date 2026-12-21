// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental-interpreter.cc, src/regexp/experimental/experimental-interpreter.h

use std::marker::PhantomData;
use crate::include::v8_internal::MB;
use crate::lib::algorithm::{copy, fill};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseBoolZoneList, OptionalMoveBaseBoolZoneVector, OptionalStorageBaseBoolZoneList,
    OptionalStorageBaseUsizeVector_2, optional, optional_2, optional_3,
};
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::copies::base::logging::cmp_lt_impl_i32_usize;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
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
use crate::src::zone::zone_containers::{ZoneStack, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalRegExpInterpreter {
    pub _empty: u8,
}

pub const UNDEFINED_REGISTER_VALUE: i32 = -1;

pub const UNDEFINED_MATCH_INDEX_VALUE: i32 = -1;

pub const UNDEFINED_CLOCK_VALUE: usize = usize::MAX;

pub unsafe fn satisfies_assertion_u8(type_: AssertionType, context: Vector<u8>, position: i32) -> bool {
    // DCHECK_LE(position, context.length());
    // DCHECK_GE(position, 0);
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

pub unsafe fn satisfies_assertion_u16(type_: AssertionType, context: Vector<u16>, position: i32) -> bool {
    // DCHECK_LE(position, context.length());
    // DCHECK_GE(position, 0);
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

rt::forward!(AssertionType as SatisfiesAssertion<u8>: satisfies_assertion(type_: Self, context: Vector<u8>, position: i32) -> bool = satisfies_assertion_u8);
rt::forward!(AssertionType as SatisfiesAssertion<u16>: satisfies_assertion(type_: Self, context: Vector<u16>, position: i32) -> bool = satisfies_assertion_u16);

pub unsafe fn to_instruction_vector(
    raw_bytes: Tagged<TrustedByteArray>,
    no_gc: DisallowGarbageCollection,
) -> Vector<Instruction> {
    let inst_begin = raw_bytes.begin().cast::<Instruction>();
    let raw_bytes_len = *Ptr::to(&mut raw_bytes.ulength()).value_move();
    let inst_num = (raw_bytes_len as usize / size_of::<Instruction>()) as u32;
    rt::dcheck!(size_of::<Instruction>() * inst_num as usize == raw_bytes_len as usize);
    Vector::with_data(inst_begin, inst_num as usize)
}

pub unsafe fn to_character_vector(str_: Tagged<String>, no_gc: Ptr<DisallowGarbageCollection>) -> Vector<u8> {
    // DCHECK(str->is_flat());
    rt::local!(FlatContent, mut content = str_.get_flat_content(no_gc));
    rt::dcheck!(content.is_one_byte());
    content.to_one_byte_vector()
}

rt::forward!(Tagged<String> as ToCharacterVector<u8>: to_character_vector(str_: Self, no_gc: Ptr<DisallowGarbageCollection>) -> Vector<u8> = to_character_vector);

pub unsafe fn to_character_vector_u16(str_: Tagged<String>, no_gc: Ptr<DisallowGarbageCollection>) -> Vector<u16> {
    // DCHECK(str->is_flat());
    rt::local!(FlatContent, mut content = str_.get_flat_content(no_gc));
    rt::dcheck!(content.is_two_byte());
    content.to_uc16_vector()
}

rt::forward!(Tagged<String> as ToCharacterVector<u16>: to_character_vector(str_: Self, no_gc: Ptr<DisallowGarbageCollection>) -> Vector<u16> = to_character_vector_u16);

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
    pub bytecode: Vector<Instruction>,
}

impl FilterGroups {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.max_clock_stack.destroy::<64, 64>();
        self.pc_stack.destroy::<128, 128>();
    }

    #[inline]
    pub unsafe fn filter(
        pc: i32,
        registers: Vector<i32>,
        quantifiers_clocks: Vector<usize>,
        capture_clocks: Vector<usize>,
        lookaround_clocks: optional_3<Vector<usize>>,
        filtered_registers: Vector<i32>,
        bytecode: Vector<Instruction>,
        zone: Ptr<Zone>,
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

        rt::object!(t = Self::construct(pc, bytecode, zone));
        t.run(registers, quantifiers_clocks, capture_clocks, lookaround_clocks, filtered_registers)
    }

    #[inline]
    pub unsafe fn construct(&self, pc: i32, bytecode: Vector<Instruction>, zone: Ptr<Zone>) {
        self.m().pc = pc;
        self.m().max_clock = 0;
        self.m().pc_stack = ZoneStack::<i32>::new(zone);
        self.m().max_clock_stack = ZoneStack::<usize>::new(zone);
        self.m().bytecode = bytecode;
    }

    /// Goes back to the parent node, restoring pc and max_clock. If already at
    /// the root of the tree, completes the filtering process.
    #[inline]
    pub unsafe fn up(&self) {
        if self.pc_stack.size() > 0 {
            self.m().pc = *self.pc_stack.top_mut_3();
            self.m().max_clock = *self.max_clock_stack.top_mut();
            self.pc_stack.pop::<128>();
            self.max_clock_stack.pop::<64>();
        }
    }

    /// Increments pc. When at the end of a node, goes back to the parent node.
    #[inline]
    pub unsafe fn increment_pc(&self) {
        if self.is_at_node_end() {
            self.up();
        } else {
            self.m().pc = self.pc.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn is_at_node_end(&self) -> bool {
        self.pc.wrapping_add(1) == self.bytecode.length()
            || !matches!(self.bytecode.index(self.pc.wrapping_add(1) as usize).opcode, InstructionOpcode::FILTER_CHILD)
    }

    #[inline]
    pub unsafe fn run(
        &self,
        registers_: Vector<i32>,
        quantifiers_clocks_: Vector<usize>,
        capture_clocks_: Vector<usize>,
        lookaround_clocks: optional_3<Vector<usize>>,
        filtered_registers_: Vector<i32>,
    ) -> Vector<i32> {
        self.pc_stack.push_copy_2(self.pc.p());
        self.max_clock_stack.push_copy(self.max_clock.p());
        while !self.pc_stack.empty() {
            let instr = *self.bytecode.index(self.pc as usize);
            match instr.opcode {
                InstructionOpcode::FILTER_CHILD => {
                    // We only need to come back for the next instructions if we are at
                    // the end of the node.
                    if !self.is_at_node_end() {
                        self.pc_stack.push_i32(Ptr::to(&mut self.pc.wrapping_add(1)));
                        self.max_clock_stack.push_copy(self.max_clock.p());
                    }
                    // Enter the child's node.
                    self.m().pc = *instr.payload.pc();
                }
                InstructionOpcode::FILTER_GROUP => {
                    let group_id = *instr.payload.group_id();
                    // Checks whether the captured group should be saved or discarded.
                    let register_id: i32 = 2i32.wrapping_mul(group_id);
                    if *capture_clocks_.index(register_id as usize) >= self.max_clock
                        && *capture_clocks_.index(register_id as usize) != UNDEFINED_CLOCK_VALUE
                    {
                        *filtered_registers_.index(register_id as usize).m() = *registers_.index(register_id as usize);
                        *filtered_registers_.index(register_id.wrapping_add(1) as usize).m() =
                            *registers_.index(register_id.wrapping_add(1) as usize);
                        self.increment_pc();
                    } else {
                        // If the node should be discarded, all its children should be too.
                        // By going back to the parent, we don't visit the children, and
                        // therefore don't copy their registers.
                        self.up();
                    }
                }
                InstructionOpcode::FILTER_QUANTIFIER => {
                    let quantifier_id = *instr.payload.quantifier_id();
                    // Checks whether the quantifier should be saved or discarded.
                    if *quantifiers_clocks_.index(quantifier_id as usize) >= self.max_clock {
                        self.m().max_clock = *quantifiers_clocks_.index(quantifier_id as usize);
                        self.increment_pc();
                    } else {
                        // If the node should be discarded, all its children should be too.
                        // By going back to the parent, we don't visit the children, and
                        // therefore don't copy their registers.
                        self.up();
                    }
                }
                InstructionOpcode::FILTER_LOOKAROUND => {
                    // Checks whether the lookaround should be saved or discarded.
                    if !OptionalStorageBaseUsizeVector_2::has_value_2(&lookaround_clocks.base)
                        || *lookaround_clocks.arrow_mut_2().at(*instr.payload.lookaround_id() as usize)
                            >= self.max_clock
                    {
                        // lookaround_clocks->at(instr.payload.lookaround_id);
                        self.increment_pc();
                    } else {
                        // If the node should be discarded, all its children should be
                        // too. By going back to the parent, we don't visit the
                        // children, and therefore don't copy their registers.
                        self.up();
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
    unsafe fn destroy(this: *mut FilterGroups) { FilterGroups::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NfaInterpreter<Character> {
    pub isolate: Ptr<Isolate>,
    pub call_origin: RegExpCallOrigin,
    pub no_gc: DisallowGarbageCollection,
    pub bytecode_object: Tagged<TrustedByteArray>,
    pub bytecode: Vector<Instruction>,
    /// Number of registers used per thread.
    pub register_count_per_match: i32,
    /// Number of quantifiers in the regexp.
    pub quantifier_count: i32,
    pub input_object: Tagged<String>,
    pub input: Vector<Character>,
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
    pub lookaround_match_index_array_allocator: optional_3<RecyclingZoneAllocator<i32>>,
    pub lookaround_clock_array_allocator: optional_3<RecyclingZoneAllocator<usize>>,
    pub quantifier_array_allocator: optional_3<RecyclingZoneAllocator<usize>>,
    pub capture_clock_array_allocator: optional_3<RecyclingZoneAllocator<usize>>,
    pub best_match_thread: optional_3<InterpreterThread<Character>>,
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
    pub lookaround_table: optional<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVector>,
    /// Truth table for the lookbehinds. lookbehind_table[k] indicates whether
    /// the lookbehind of index k did complete a match on the current position.
    /// Only used when `only_captureless_lookbehinds` is true.
    pub lookbehind_table: optional<ZoneList<bool>, OptionalMoveBaseBoolZoneList>,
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
    pub filter_groups_pc: optional_2<i32>,
    pub memory_consumption_per_thread: usize,
    pub zone: Ptr<Zone>,
}

impl<Character: Copy> NfaInterpreter<Character> {
    #[inline]
    pub unsafe fn destroy(&self) { self.lookaround_table.destroy_2(); }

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
        &self,
        isolate: Ptr<Isolate>,
        call_origin: RegExpCallOrigin,
        bytecode: Tagged<TrustedByteArray>,
        register_count_per_match: i32,
        input: Tagged<String>,
        input_index: i32,
        zone: Ptr<Zone>,
    ) where
        Tagged<String>: ToCharacterVector<Character>,
    {
        self.m().isolate = isolate;
        self.m().call_origin = call_origin;
        _ = DisallowGarbageCollection::new();
        self.m().bytecode_object = bytecode;
        self.m().bytecode = to_instruction_vector(bytecode, self.no_gc).to_vector();
        self.m().register_count_per_match = register_count_per_match;
        self.m().quantifier_count = 0;
        self.m().input_object = input;
        self.m().input = <Tagged<String> as ToCharacterVector<Character>>::to_character_vector(input, self.no_gc.p());
        self.m().input_index = input_index;
        self.m().clock = 0;
        self.m().pc_last_input_index = Vector::with_data(
            zone.allocate_array::<LastInputIndex<Character>>(*Ptr::to(&mut bytecode.ulength()).value_move() as usize),
            *Ptr::to(&mut bytecode.ulength()).value_move() as usize,
        );
        self.m().active_threads = ZoneList::<InterpreterThread<Character>>::new(0, zone);
        self.m().blocked_threads = ZoneList::<InterpreterThread<Character>>::new(0, zone);
        self.m().register_array_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        self.m().lookaround_match_index_array_allocator =
            optional_3::<RecyclingZoneAllocator<i32>>::from_nullopt_t(NULLOPT);
        self.m().lookaround_clock_array_allocator =
            optional_3::<RecyclingZoneAllocator<usize>>::from_nullopt_t(NULLOPT);
        self.m().quantifier_array_allocator = optional_3::<RecyclingZoneAllocator<usize>>::from_nullopt_t(NULLOPT);
        self.m().capture_clock_array_allocator = optional_3::<RecyclingZoneAllocator<usize>>::from_nullopt_t(NULLOPT);
        self.m().best_match_thread = optional_3::<InterpreterThread<Character>>::from_nullopt_t(NULLOPT);
        self.m().lookarounds = ZoneList::<LookaroundInfo<Character>>::new(0, zone);
        self.m().lookaround_table =
            optional::<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVector>::from_nullopt_t(NULLOPT);
        self.m().lookbehind_table = optional::<ZoneList<bool>, OptionalMoveBaseBoolZoneList>::from_nullopt_t(NULLOPT);
        self.m().only_captureless_lookbehinds = true;
        self.m().reverse = false;
        self.m().current_lookaround = -1;
        self.m().filter_groups_pc = optional_2::<i32>::from_nullopt_t(NULLOPT);
        self.m().zone = zone;
        // DCHECK(!bytecode.empty());
        // DCHECK_GE(input_index, 0);
        // DCHECK_LE(input_index, input.length());
        // Iterate over the bytecode to find the PC of the filtering
        // instructions and lookarounds, and the number of quantifiers.
        let mut lookaround = optional_3::<LookaroundInfo<Character>>::new();
        let mut in_lookaround = false;
        let mut lookaround_index: i32 = 0;
        let mut i: i32 = 0;
        while i < self.bytecode.length().wrapping_sub(1) {
            let inst = self.bytecode.index(i as usize);
            if matches!(inst.opcode, InstructionOpcode::START_LOOKAROUND) {
                // DCHECK(!lookaround.has_value());
                in_lookaround = true;
                // Stores the partial information for a lookaround. The rest will be
                // determined upon reaching a `WRITE_LOOKAROUND_TABLE` instruction.
                lookaround_index = inst.payload.lookaround().index() as i32;
                lookaround.assign_value(LookaroundInfo::<Character> {
                    match_pc: i,
                    capture_pc: -1,
                    type_: inst.payload.lookaround().type_(),
                    _of: PhantomData,
                });
                if matches!(inst.payload.lookaround().type_(), LookaroundType::LOOKAHEAD) {
                    self.m().only_captureless_lookbehinds = false;
                }
            }
            if matches!(inst.opcode, InstructionOpcode::SET_REGISTER_TO_CP) && in_lookaround {
                self.m().only_captureless_lookbehinds = false;
            }
            if matches!(inst.opcode, InstructionOpcode::WRITE_LOOKAROUND_TABLE) {
                // DCHECK(lookaround.has_value());
                // Fills the current lookaround data.
                lookaround.arrow_mut().m().capture_pc = i.wrapping_add(1);
                // Since the lookarounds are not in order in the `lookarounds` array,
                // we first fill it until it has the correct size.
                while self.lookarounds.length() <= lookaround_index {
                    self.lookarounds.add(
                        Ptr::to(&mut LookaroundInfo::<Character> {
                            match_pc: -1,
                            capture_pc: -1,
                            type_: LookaroundType::LOOKBEHIND,
                            _of: PhantomData,
                        }),
                        self.zone,
                    );
                }
                self.lookarounds.set(lookaround_index, *lookaround.deref_mut_2());
                lookaround = optional_3::<LookaroundInfo<Character>>::new();
            }
            if matches!(inst.opcode, InstructionOpcode::END_LOOKAROUND) {
                in_lookaround = false;
            }
            // The first `FILTER_*` instruction encountered is the start of the
            // `FILTER_*` section.
            if !self.filter_groups_pc.has_value() && Instruction::is_filter(*inst) {
                // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
                self.m().filter_groups_pc = optional_2::from_value_2(i);
            }
            if matches!(inst.opcode, InstructionOpcode::SET_QUANTIFIER_TO_CLOCK) {
                // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
                self.m().quantifier_count = self.quantifier_count.max((*inst.payload.quantifier_id()).wrapping_add(1));
            }
            i = i.wrapping_add(1);
        }
        // Iniitializes the lookaround truth table and required allocators.
        if self.only_captureless_lookbehinds {
            self.lookbehind_table.emplace(Ptr::to(&mut self.lookarounds.length()), self.zone.p());
            self.lookbehind_table.arrow_mut_2().add_block(false, self.lookarounds.length(), self.zone);
        } else {
            // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
            self.lookaround_clock_array_allocator.emplace::<Ptr<Ptr<Zone>>, _>(self.zone.p());
            self.lookaround_match_index_array_allocator.emplace::<Ptr<Ptr<Zone>>, _>(self.zone.p());
            self.lookaround_table.emplace_with_arg_2::<Ptr<Ptr<Zone>>, Ptr<Zone>>(self.zone.p());
            let mut i = self.lookarounds.length().wrapping_sub(1);
            while i >= 0 {
                self.lookaround_table
                    .arrow_mut_2()
                    .emplace_back_bool(Ptr::to(&mut self.input.length().wrapping_add(1)), self.zone.p());
                i -= 1;
            }
        }
        // Precomputes the memory consumption of a single thread, to be used by
        // `check_memory_consumption()`.
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() {
            self.quantifier_array_allocator.emplace::<Ptr<Ptr<Zone>>, _>(self.zone.p());
            self.capture_clock_array_allocator.emplace::<Ptr<Ptr<Zone>>, _>(self.zone.p());
            // register_array
            // QuantifierClockArray
            // CaptureClockArray
            // LookaroundClockArray
            // LookaroundMatchIndexArray
            self.m().memory_consumption_per_thread = (self.register_count_per_match as usize)
                .wrapping_mul(size_of::<i32>())
                .wrapping_add((self.quantifier_count as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add((self.register_count_per_match as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add((self.lookarounds.length() as usize).wrapping_mul(size_of::<usize>()))
                .wrapping_add((self.lookarounds.length() as usize).wrapping_mul(size_of::<i32>()))
                .wrapping_add(size_of::<InterpreterThread<Character>>());
        }
        fill(
            self.pc_last_input_index.begin(),
            self.pc_last_input_index.end(),
            Ptr::to(&mut LastInputIndex::<Character>::new()),
        );
    }

    /// Finds matches and writes their concatenated capture registers to
    /// `output_registers`.  `output_registers[i]` has to be valid for all i <
    /// output_register_count.  The search continues until all remaining matches
    /// have been found or there is no space left in `output_registers`.  Returns
    /// the number of matches found.
    #[inline]
    pub unsafe fn find_matches(&self, mut output_registers: Ptr<i32>, output_register_count: i32) -> i32
    where
        Self: RunActiveThreadsToEnd,
    {
        let max_match_num: i32 = rt::div(output_register_count, self.register_count_per_match);
        if !self.only_captureless_lookbehinds {
            let mut err_code = self.fill_lookaround_table();
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
        }
        let mut match_num: i32 = 0;
        while match_num != max_match_num {
            let mut err_code = self.find_next_match();
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
            if !self.found_match() {
                break;
            }
            let mut registers = Vector::<i32>::new();
            err_code = self.get_filtered_registers(*self.best_match_thread.deref_mut(), registers.p());
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
            output_registers = copy::<_, _, i32>(registers.begin(), registers.end(), output_registers);
            match_num = match_num.wrapping_add(1);
            let match_begin = *registers.index(0);
            let match_end = *registers.index(1);
            // DCHECK_LE(match_begin, match_end);
            let match_length = match_end.wrapping_sub(match_begin);
            if match_length != 0 {
                self.set_input_index(match_end);
            } else if match_end == self.input.length() {
                // Zero-length match, input exhausted.
                self.set_input_index(match_end);
                break;
            } else {
                // Zero-length match, more input.  We don't want to report more matches
                // here endlessly, so we advance by 1.
                self.set_input_index(match_end.wrapping_add(1));
                // TODO(mbid,v8:10765): If we're in unicode mode, we have to advance to
                // the next codepoint, not to the next code unit. See also
                // `Utils::advance_string_index`.
            }
        }
        match_num
    }

    #[inline]
    pub unsafe fn fill_lookaround_table(&self) -> i32
    where
        Self: RunActiveThreadsToEnd,
    {
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        // DCHECK(!only_captureless_lookbehinds);
        if self.lookarounds.is_empty() {
            return RegExp::INTERNAL_REGEXP_SUCCESS;
        }
        fill(
            self.pc_last_input_index.begin(),
            self.pc_last_input_index.end(),
            Ptr::to(&mut LastInputIndex::<Character>::new()),
        );
        let old_input_index = self.input_index;
        let mut i = self.lookarounds.length().wrapping_sub(1);
        while i >= 0 {
            // Clean up left-over data from last iteration.
            for t in rt::values(self.blocked_threads.begin_mut(), self.blocked_threads.end_mut()) {
                self.destroy_thread(t);
            }
            self.blocked_threads.rewind(0);
            for t in rt::values(self.active_threads.begin_mut(), self.active_threads.end_mut()) {
                self.destroy_thread(t);
            }
            self.active_threads.rewind(0);
            self.m().current_lookaround = i;
            self.m().reverse = matches!(self.lookarounds.at(i).type_, LookaroundType::LOOKAHEAD);
            self.m().input_index = if self.reverse { self.input.length() } else { 0 };
            self.active_threads.add_interpreter_thread(
                Ptr::to(&mut self.new_empty_thread(self.lookarounds.at(i).match_pc)),
                self.zone,
            );
            let err_code = <Self as RunActiveThreadsToEnd>::run_active_threads_to_end(self);
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
            i -= 1;
        }
        self.m().reverse = false;
        self.m().current_lookaround = -1;
        self.m().input_index = old_input_index;
        RegExp::INTERNAL_REGEXP_SUCCESS
    }

    /// Update the capture groups for matched lookarounds.
    #[inline]
    pub unsafe fn fill_lookaround_captures(&self, main_thread: Ptr<InterpreterThread<Character>>) -> i32
    where
        Self: RunActiveThreadsToEnd,
    {
        // DCHECK(best_match_thread.has_value());
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        // DCHECK(!only_captureless_lookbehinds);
        if self.lookarounds.is_empty() {
            return RegExp::INTERNAL_REGEXP_SUCCESS;
        }
        // We need to capture the lookarounds from parents to childrens, since we
        // need the index on which the lookaround was matched, and those indexes are
        // computed when the parent expression is captured.
        let mut i: i32 = 0;
        while i < self.lookarounds.length() {
            'next: {
                if *self.get_lookaround_match_index_array(*main_thread).index(i as usize) == UNDEFINED_MATCH_INDEX_VALUE
                {
                    break 'next;
                }
                let lookaround = self.lookarounds.index(i);
                fill(
                    self.pc_last_input_index.begin(),
                    self.pc_last_input_index.end(),
                    Ptr::to(&mut LastInputIndex::<Character>::new()),
                );
                // Clean up left-over data from last iteration.
                for t in rt::values(self.blocked_threads.begin_mut(), self.blocked_threads.end_mut()) {
                    self.destroy_thread(t);
                }
                self.blocked_threads.rewind(0);
                for t in rt::values(self.active_threads.begin_mut(), self.active_threads.end_mut()) {
                    self.destroy_thread(t);
                }
                self.active_threads.rewind(0);
                self.best_match_thread.assign(NULLOPT);
                self.m().reverse = matches!(lookaround.type_, LookaroundType::LOOKBEHIND);
                self.m().input_index = *self.get_lookaround_match_index_array(*main_thread).index(i as usize);
                // We reuse the same thread as initial thread, to avoid having to merge
                // the new `best_match_thread` with the previous results.
                main_thread.m().pc = lookaround.capture_pc;
                main_thread.m().consumed_since_last_quantifier = ConsumedCharacter::DidConsume;
                self.active_threads.add_interpreter_thread(main_thread, self.zone);
                let err_code = <Self as RunActiveThreadsToEnd>::run_active_threads_to_end(self);
                if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                    return err_code;
                }
                // The lookaround has already been matched once on this position during
                // the match research.
                // DCHECK(best_match_thread.has_value());
                main_thread.assign(self.best_match_thread.deref_mut());
            }
            i += 1;
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }

    /// Handles pending interrupts if there are any.  Returns
    /// RegExp::INTERNAL_REGEXP_SUCCESS if execution can continue, and an error
    /// code otherwise.
    #[inline]
    pub unsafe fn handle_interrupts(&self) -> i32
    where
        Tagged<String>: ToCharacterVector<Character>,
    {
        let check = StackLimitCheck::new(self.isolate);
        if matches!(self.call_origin, RegExpCallOrigin::FromJs) {
            // Direct calls from JavaScript can be interrupted in two ways:
            // 1. A real stack overflow, in which case we let the caller throw the
            //    exception.
            // 2. The stack guard was used to interrupt execution for another purpose,
            //    forcing the call through the runtime system.
            if check.js_has_overflowed(0) {
                return RegExp::INTERNAL_REGEXP_EXCEPTION;
            } else if check.interrupt_requested(InterruptLevel::AnyEffect) {
                return RegExp::INTERNAL_REGEXP_RETRY;
            }
        } else {
            // DCHECK(call_origin == RegExp::CallOrigin::FromRuntime);
            let _handles = rt::scoped(HandleScope::new(self.isolate));
            let bytecode_handle = <DirectHandle<TrustedByteArray>>::with_object(self.bytecode_object, self.isolate);
            let input_handle = <DirectHandle<String>>::with_object(self.input_object, self.isolate);
            if check.js_has_overflowed(0) {
                // We abort the interpreter now anyway, so gc can't invalidate any
                // pointers.
                self.isolate.stack_overflow();
                return RegExp::INTERNAL_REGEXP_EXCEPTION;
            } else if check.interrupt_requested(InterruptLevel::AnyEffect) {
                // TODO(mbid): Is this really equivalent to whether the string is
                // one-byte or two-byte? A comment at the declaration of
                // is_one_byte_representation_underneath says that this might fail for
                // external strings.
                let was_one_byte = String::is_one_byte_representation_underneath(self.input_object);
                let result = self.isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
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
                self.m().bytecode_object = bytecode_handle.deref();
                self.m().bytecode = to_instruction_vector(self.bytecode_object, self.no_gc).to_vector();
                self.m().input_object = input_handle.deref();
                self.m().input = <Tagged<String> as ToCharacterVector<Character>>::to_character_vector(
                    self.input_object,
                    self.no_gc.p(),
                );
            }
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }

    /// Change the current input index for future calls to `find_next_match`.
    #[inline]
    pub unsafe fn set_input_index(&self, new_input_index: i32) {
        // DCHECK_GE(new_input_index, 0);
        // DCHECK_LE(new_input_index, input.length());
        self.m().input_index = new_input_index;
    }

    /// Find the next match and return the corresponding capture registers and
    /// write its capture registers to `best_match_thread`.  The search starts
    /// at the current `input_index`.  Returns RegExp::INTERNAL_REGEXP_SUCCESS if
    /// execution could finish regularly (with or without a match) and an error
    /// code due to interrupt otherwise.
    #[inline]
    pub unsafe fn find_next_match(&self) -> i32
    where
        Self: RunActiveThreadsToEnd,
    {
        // DCHECK(active_threads.is_empty());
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
        fill(
            self.pc_last_input_index.begin(),
            self.pc_last_input_index.end(),
            Ptr::to(&mut LastInputIndex::<Character>::new()),
        );
        // Clean up left-over data from a previous call to find_next_match.
        for t in rt::values(self.blocked_threads.begin_mut(), self.blocked_threads.end_mut()) {
            self.destroy_thread(t);
        }
        self.blocked_threads.rewind(0);
        for t in rt::values(self.active_threads.begin_mut(), self.active_threads.end_mut()) {
            self.destroy_thread(t);
        }
        self.active_threads.rewind(0);
        if self.best_match_thread.base.has_value_2() {
            self.destroy_thread(*self.best_match_thread.deref_mut());
            self.best_match_thread.assign(NULLOPT);
        }
        self.active_threads.add_interpreter_thread(Ptr::to(&mut self.new_empty_thread(0)), self.zone);
        if self.only_captureless_lookbehinds {
            let mut i: i32 = 0;
            while i < self.lookarounds.length() {
                self.active_threads.add_interpreter_thread(
                    Ptr::to(&mut self.new_empty_thread(self.lookarounds.at(i).match_pc)),
                    self.zone,
                );
                i += 1;
            }
        }
        let err_code = <Self as RunActiveThreadsToEnd>::run_active_threads_to_end(self);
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
    pub unsafe fn run_active_thread(&self, mut t: InterpreterThread<Character>) -> i32
    where
        AssertionType: SatisfiesAssertion<Character>,
    {
        loop {
            sbxcheck_ge!(t.pc, 0, c"t.pc >= 0");
            let _cmp = cmp_lt_impl_i32_usize(t.pc, self.bytecode.size());
            rt::check!(_cmp, v8_fatal, c"t.pc < bytecode_.size()");
            self.m().clock = self.clock.wrapping_add(1);
            // Since the clock is a `uint64_t`, it is almost guaranteed
            // not to overflow. An `uint64_t` being at least 64 bits, it
            // would take at least a hundred years to overflow if the clock was
            // incremented at each cycle of a 3 GHz processor.
            // DCHECK_GT(clock, 0);
            if self.is_pc_processed(t.pc, t.consumed_since_last_quantifier) {
                self.destroy_thread(t);
                return RegExp::INTERNAL_REGEXP_SUCCESS;
            }
            self.mark_pc_processed(t.pc, t.consumed_since_last_quantifier);
            let inst = *self.bytecode.index(t.pc as usize);
            match inst.opcode {
                InstructionOpcode::CONSUME_RANGE | InstructionOpcode::RANGE_COUNT => {
                    self.blocked_threads.add_interpreter_thread(t.p(), self.zone);
                    return RegExp::INTERNAL_REGEXP_SUCCESS;
                }
                InstructionOpcode::ASSERTION => {
                    if !<AssertionType as SatisfiesAssertion<Character>>::satisfies_assertion(
                        *inst.payload.assertion_type(),
                        self.input,
                        self.input_index,
                    ) {
                        self.destroy_thread(t);
                        return RegExp::INTERNAL_REGEXP_SUCCESS;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::FORK => {
                    let mut fork = self.new_uninitialized_thread(*inst.payload.pc());
                    fork.consumed_since_last_quantifier = t.consumed_since_last_quantifier;
                    let fork_registers = self.get_register_array(fork);
                    let t_registers = self.get_register_array(t);
                    // DCHECK_EQ(fork_registers.length(), t_registers.length());
                    copy::<_, _, i32>(t_registers.begin(), t_registers.end(), fork_registers.begin());
                    if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() {
                        let fork_quantifier_clocks = self.get_quantifier_clock_array(fork);
                        let t_fork_quantifier_clocks = self.get_quantifier_clock_array(t);
                        // DCHECK_EQ(fork_quantifier_clocks.length(), t_fork_quantifier_clocks.length());
                        copy::<_, _, usize>(
                            t_fork_quantifier_clocks.begin(),
                            t_fork_quantifier_clocks.end(),
                            fork_quantifier_clocks.begin(),
                        );
                        let fork_capture_clocks = self.get_capture_clock_array(fork);
                        let t_fork_capture_clocks = self.get_capture_clock_array(t);
                        // DCHECK_EQ(fork_capture_clocks.length(), t_fork_capture_clocks.length());
                        copy::<_, _, usize>(
                            t_fork_capture_clocks.begin(),
                            t_fork_capture_clocks.end(),
                            fork_capture_clocks.begin(),
                        );
                        if !self.only_captureless_lookbehinds {
                            let fork_lookaround_match_index = self.get_lookaround_match_index_array(fork);
                            let t_fork_lookaround_match_index = self.get_lookaround_match_index_array(t);
                            // DCHECK_EQ(fork_lookaround_match_index.length(), t_fork_lookaround_match_index.length());
                            copy::<_, _, i32>(
                                t_fork_lookaround_match_index.begin(),
                                t_fork_lookaround_match_index.end(),
                                fork_lookaround_match_index.begin(),
                            );
                            let fork_lookaround_clocks = self.get_lookaround_clock_array(fork);
                            let t_fork_lookaround_clocks = self.get_lookaround_clock_array(t);
                            // DCHECK_EQ(fork_lookaround_clocks.length(), t_fork_lookaround_clocks.length());
                            copy::<_, _, usize>(
                                t_fork_lookaround_clocks.begin(),
                                t_fork_lookaround_clocks.end(),
                                fork_lookaround_clocks.begin(),
                            );
                        }
                    }
                    self.active_threads.add_interpreter_thread(fork.p(), self.zone);
                    if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() {
                        let err_code = self.check_memory_consumption();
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
                    if self.best_match_thread.base.has_value_2() {
                        self.destroy_thread(*self.best_match_thread.deref_mut());
                    }
                    self.best_match_thread.assign_value_interpreter_thread(t.p());
                    for s in rt::values(self.active_threads.begin_mut(), self.active_threads.end_mut()) {
                        self.destroy_thread(s);
                    }
                    self.active_threads.rewind(0);
                    return RegExp::INTERNAL_REGEXP_SUCCESS;
                }
                InstructionOpcode::SET_QUANTIFIER_TO_CLOCK => {
                    *self.get_quantifier_clock_array(t).index(*inst.payload.quantifier_id() as usize).m() = self.clock;
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::CLEAR_REGISTER => {
                    sbxcheck_bounds!(*inst.payload.register_index() as u32, self.register_count_per_match as u32, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *self.get_register_array(t).index(*inst.payload.register_index() as usize).m() =
                        UNDEFINED_REGISTER_VALUE;
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::SET_REGISTER_TO_CP => {
                    sbxcheck_bounds!(*inst.payload.register_index() as u32, self.register_count_per_match as u32, c"static_cast<std::make_unsigned_t<decltype(inst.payload.register_index)>>(inst.payload.register_index) < static_cast<std::make_unsigned_t<decltype(register_count_per_match_)>>(register_count_per_match_)");
                    *self.get_register_array(t).index(*inst.payload.register_index() as usize).m() = self.input_index;
                    if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() {
                        *self.get_capture_clock_array(t).index(*inst.payload.register_index() as usize).m() =
                            self.clock;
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
                        self.destroy_thread(t);
                        return RegExp::INTERNAL_REGEXP_SUCCESS;
                    }
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::START_LOOKAROUND => {
                    t.pc = t.pc.wrapping_add(1);
                }
                InstructionOpcode::END_LOOKAROUND => {
                    if self.best_match_thread.base.has_value_2() {
                        self.destroy_thread(*self.best_match_thread.deref_mut());
                    }
                    self.best_match_thread.assign_value_interpreter_thread(t.p());
                    for s in rt::values(self.active_threads.begin_mut(), self.active_threads.end_mut()) {
                        self.destroy_thread(s);
                    }
                    self.active_threads.rewind(0);
                    return RegExp::INTERNAL_REGEXP_SUCCESS;
                }
                InstructionOpcode::WRITE_LOOKAROUND_TABLE => {
                    // Reaching this instruction means that the current lookaround thread
                    // has found a match and needs to be destroyed. Since the lookaround
                    // is verified at this position, we update the `lookaround_table`.

                    if !self.only_captureless_lookbehinds {
                        let _cmp =
                            (self.current_lookaround as u32 as usize) < self.lookaround_table.arrow_mut_2().size();
                        rt::check!(_cmp, v8_fatal, c"static_cast<std::make_unsigned_t<decltype(current_lookaround_)>>(current_lookaround_) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        *self
                            .lookaround_table
                            .deref_mut()
                            .index_mut(self.current_lookaround as usize)
                            .index_mut(self.input_index as usize)
                            .m() = true;
                    } else {
                        sbxcheck_bounds!(*inst.payload.lookaround_id() as u32, self.lookbehind_table.arrow_mut_2().length() as u32, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround_id)>>(inst.payload.lookaround_id) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        self.lookbehind_table.arrow_mut_2().set(*inst.payload.lookaround_id(), true);
                    }
                    self.destroy_thread(t);
                    return RegExp::INTERNAL_REGEXP_SUCCESS;
                }
                InstructionOpcode::READ_LOOKAROUND_TABLE => {
                    // Destroy the thread if the corresponding lookaround did or did not
                    // complete a match at the current position (depending on whether or
                    // not the lookaround is positive). The lookaround priority list
                    // ensures that all the relevant lookarounds has already been run.

                    if !self.only_captureless_lookbehinds {
                        let _cmp =
                            (inst.payload.lookaround().index() as usize) < self.lookaround_table.arrow_mut_2().size();
                        rt::check!(_cmp, v8_fatal, c"static_cast<std::make_unsigned_t<decltype(inst.payload.lookaround.index())>>(inst.payload.lookaround.index()) < static_cast<std::make_unsigned_t<decltype(lookaround_table_->size())>>(lookaround_table_->size())");
                        if *self
                            .lookaround_table
                            .deref_mut()
                            .index_mut(inst.payload.lookaround().index() as usize)
                            .index_mut(self.input_index as usize)
                            != inst.payload.lookaround().is_positive()
                        {
                            self.destroy_thread(t);
                            return RegExp::INTERNAL_REGEXP_SUCCESS;
                        }
                        // Store the match informations for positive lookarounds.
                        if inst.payload.lookaround().is_positive() && !self.only_captureless_lookbehinds {
                            *self.get_lookaround_clock_array(t).index(inst.payload.lookaround().index() as usize).m() =
                                self.clock;
                            *self
                                .get_lookaround_match_index_array(t)
                                .index(inst.payload.lookaround().index() as usize)
                                .m() = self.input_index;
                        }
                        t.pc = t.pc.wrapping_add(1);
                    } else {
                        let lookbehind_index = inst.payload.lookaround().index() as i32;
                        sbxcheck_bounds!(lookbehind_index as u32, self.lookbehind_table.arrow_mut_2().length() as u32, c"static_cast<std::make_unsigned_t<decltype(lookbehind_index)>>(lookbehind_index) < static_cast<std::make_unsigned_t<decltype(lookbehind_table_->length())>>(lookbehind_table_->length())");
                        if *self.lookbehind_table.arrow_mut_2().at(lookbehind_index)
                            != inst.payload.lookaround().is_positive()
                        {
                            self.destroy_thread(t);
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
    pub unsafe fn run_active_threads(&self) -> i32
    where
        AssertionType: SatisfiesAssertion<Character>,
    {
        while !self.active_threads.is_empty() {
            let err_code = self.run_active_thread(self.active_threads.remove_last());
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
    pub unsafe fn flush_blocked_threads(&self, input_char: u16) {
        // The threads in blocked_threads are sorted from high to low priority,
        // but active_threads needs to be sorted from low to high priority, so we
        // need to activate blocked threads in reverse order.
        let mut i = self.blocked_threads.length().wrapping_sub(1);
        while i >= 0 {
            let mut t = *self.blocked_threads.index(i);
            // Number of ranges to check.
            let mut ranges: i32 = 1;
            // Consume success.
            let mut has_matched = false;
            if matches!(self.bytecode.index(t.pc as usize).opcode, InstructionOpcode::RANGE_COUNT) {
                ranges = self.bytecode.index(t.pc as usize).payload.num_ranges;
                t.pc = t.pc.wrapping_add(1);
            }
            // pc of the instruction after all ranges.
            let next_pc = t.pc.wrapping_add(ranges);
            // Checking all ranges.
            for pc in t.pc..next_pc {
                let inst = *self.bytecode.index(pc as usize);
                // DCHECK_EQ(inst.opcode, Instruction::CONSUME_RANGE);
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
                self.active_threads.add_interpreter_thread(t.p(), self.zone);
            } else {
                self.destroy_thread(t);
            }
            i -= 1;
        }
        self.blocked_threads.rewind(0);
    }

    #[inline]
    pub unsafe fn found_match(&self) -> bool { self.best_match_thread.base.has_value_2() }

    /// Checks that the approximative memory usage does not go past a fixed
    /// threshold. Returns the appropriate error code.
    #[inline]
    pub unsafe fn check_memory_consumption(&self) -> i32 {
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        // Computes an approximation of the total current memory usage of the
        // interpreter. It is based only on the threads' consumption, since the rest
        // is negligible in comparison.
        let approx = (self.blocked_threads.length().wrapping_add(self.active_threads.length()) as usize)
            .wrapping_mul(self.memory_consumption_per_thread);
        let enough_memory = approx
            < V8_FLAGS
                .experimental_regexp_engine_capture_group_opt_max_memory_usage
                .to_value()
                .wrapping_mul(MB as usize);
        if enough_memory {
            return RegExp::INTERNAL_REGEXP_SUCCESS;
        }
        // For Call From JS the exception is thrown in the Builtin
        // (regexp_exec_internal)
        if matches!(self.call_origin, RegExpCallOrigin::FromRuntime) {
            // Allow allocation for exception.
            self.isolate.stack_overflow();
        }
        RegExp::INTERNAL_REGEXP_EXCEPTION
    }

    #[inline]
    pub unsafe fn get_register_array(&self, t: InterpreterThread<Character>) -> Vector<i32> {
        Vector::with_data(t.register_array_begin, self.register_count_per_match as usize)
    }

    #[inline]
    // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
    // DCHECK_NOT_NULL(t.lookaround_match_index_array_begin);
    pub unsafe fn get_lookaround_match_index_array(&self, t: InterpreterThread<Character>) -> Vector<i32> {
        Vector::with_data(t.lookaround_match_index_array_begin, self.lookaround_table.arrow_mut_2().size())
    }

    #[inline]
    // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
    // DCHECK_NOT_NULL(t.captures_clock_array_begin);
    pub unsafe fn get_quantifier_clock_array(&self, t: InterpreterThread<Character>) -> Vector<usize> {
        Vector::with_data(t.quantifier_clock_array_begin, self.quantifier_count as usize)
    }

    #[inline]
    // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
    // DCHECK_NOT_NULL(t.captures_clock_array_begin);
    pub unsafe fn get_capture_clock_array(&self, t: InterpreterThread<Character>) -> Vector<usize> {
        Vector::with_data(t.captures_clock_array_begin, self.register_count_per_match as usize)
    }

    #[inline]
    // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
    // DCHECK_NOT_NULL(t.lookaround_clock_array_begin);
    pub unsafe fn get_lookaround_clock_array(&self, t: InterpreterThread<Character>) -> Vector<usize> {
        Vector::with_data(t.lookaround_clock_array_begin, self.lookaround_table.arrow_mut_2().size())
    }

    #[inline]
    pub unsafe fn new_register_array_uninitialized(&self) -> Ptr<i32> {
        self.register_array_allocator.allocate(self.register_count_per_match as usize)
    }

    #[inline]
    pub unsafe fn new_register_array(&self, fill_value: i32) -> Ptr<i32> {
        let array_begin = self.new_register_array_uninitialized();
        let array_end = array_begin.offset(self.register_count_per_match as isize);
        fill(array_begin, array_end, fill_value.p());
        array_begin
    }

    #[inline]
    pub unsafe fn free_register_array(&self, register_array_begin: Ptr<i32>) {
        self.register_array_allocator.deallocate(register_array_begin, self.register_count_per_match as usize);
    }

    #[inline]
    // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
    pub unsafe fn new_lookaround_match_index_array_uninitialized(&self) -> Ptr<i32> {
        self.lookaround_match_index_array_allocator.arrow_mut_2().allocate(self.lookaround_table.arrow_mut_2().size())
    }

    #[inline]
    pub unsafe fn new_lookaround_match_index_array(&self, fill_value: i32) -> Ptr<i32> {
        let array_begin = self.new_lookaround_match_index_array_uninitialized();
        let array_end = array_begin.add(self.lookaround_table.arrow_mut_2().size());
        fill(array_begin, array_end, fill_value.p());
        array_begin
    }

    #[inline]
    pub unsafe fn free_lookaround_match_index_array(&self, lookaround_match_index_array_begin: Ptr<i32>) {
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        self.lookaround_match_index_array_allocator
            .arrow_mut_2()
            .deallocate(lookaround_match_index_array_begin, self.lookaround_table.arrow_mut_2().size());
    }

    #[inline]
    // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
    pub unsafe fn new_quantifier_clock_array_uninitialized(&self) -> Ptr<usize> {
        self.quantifier_array_allocator.arrow_mut_2().allocate(self.quantifier_count as usize)
    }

    #[inline]
    pub unsafe fn new_quantifier_clock_array(&self, fill_value: usize) -> Ptr<usize> {
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        let array_begin = self.new_quantifier_clock_array_uninitialized();
        let array_end = array_begin.offset(self.quantifier_count as isize);
        fill(array_begin, array_end, fill_value.p());
        array_begin
    }

    #[inline]
    pub unsafe fn free_quantifier_clock_array(&self, quantifier_clock_array_begin: Ptr<usize>) {
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        self.quantifier_array_allocator
            .arrow_mut_2()
            .deallocate(quantifier_clock_array_begin, self.quantifier_count as usize);
    }

    #[inline]
    // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
    pub unsafe fn new_capture_clock_array_uninitialized(&self) -> Ptr<usize> {
        self.capture_clock_array_allocator.arrow_mut_2().allocate(self.register_count_per_match as usize)
    }

    #[inline]
    pub unsafe fn new_capture_clock_array(&self, fill_value: usize) -> Ptr<usize> {
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        let array_begin = self.new_capture_clock_array_uninitialized();
        let array_end = array_begin.offset(self.register_count_per_match as isize);
        fill(array_begin, array_end, fill_value.p());
        array_begin
    }

    #[inline]
    pub unsafe fn free_capture_clock_array(&self, capture_clock_array_begin: Ptr<usize>) {
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        self.capture_clock_array_allocator
            .arrow_mut_2()
            .deallocate(capture_clock_array_begin, self.register_count_per_match as usize);
    }

    #[inline]
    // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
    pub unsafe fn new_lookaround_clock_array_uninitialized(&self) -> Ptr<usize> {
        self.lookaround_clock_array_allocator.arrow_mut_2().allocate(self.lookaround_table.arrow_mut_2().size())
    }

    #[inline]
    pub unsafe fn new_lookaround_clock_array(&self, fill_value: usize) -> Ptr<usize> {
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        let array_begin = self.new_lookaround_clock_array_uninitialized();
        let array_end = array_begin.add(self.lookaround_table.arrow_mut_2().size());
        fill(array_begin, array_end, fill_value.p());
        array_begin
    }

    #[inline]
    pub unsafe fn free_lookaround_clock_array(&self, lookaround_clock_array_begin: Ptr<usize>) {
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        self.lookaround_clock_array_allocator
            .arrow_mut_2()
            .deallocate(lookaround_clock_array_begin, self.lookaround_table.arrow_mut_2().size());
    }

    /// Creates an `InterpreterThread` at the given pc and allocates its arrays.
    /// The register array is initialized to `UNDEFINED_REGISTER_VALUE`. The clocks'
    /// arrays are set to `nullptr` if irrelevant, or initialized to 0.
    #[inline]
    pub unsafe fn new_empty_thread(&self, pc: i32) -> InterpreterThread<Character> {
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() {
            InterpreterThread::<Character>::new(
                pc,
                self.new_register_array(UNDEFINED_REGISTER_VALUE),
                if self.only_captureless_lookbehinds {
                    Ptr::null()
                } else {
                    self.new_lookaround_match_index_array(UNDEFINED_MATCH_INDEX_VALUE)
                },
                self.new_quantifier_clock_array(0),
                self.new_capture_clock_array(0),
                if self.only_captureless_lookbehinds { Ptr::null() } else { self.new_lookaround_clock_array(0) },
                ConsumedCharacter::DidConsume,
            )
        } else {
            InterpreterThread::<Character>::new(
                pc,
                self.new_register_array(UNDEFINED_REGISTER_VALUE),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                ConsumedCharacter::DidConsume,
            )
        }
    }

    /// Creates an `InterpreterThread` at the given pc and allocates its arrays.
    /// The clocks' arrays are set to `nullptr` if irrelevant. All arrays are left
    /// uninitialized.
    #[inline]
    pub unsafe fn new_uninitialized_thread(&self, pc: i32) -> InterpreterThread<Character> {
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() {
            InterpreterThread::<Character>::new(
                pc,
                self.new_register_array_uninitialized(),
                if self.only_captureless_lookbehinds {
                    Ptr::null()
                } else {
                    self.new_lookaround_match_index_array_uninitialized()
                },
                self.new_quantifier_clock_array_uninitialized(),
                self.new_capture_clock_array_uninitialized(),
                if self.only_captureless_lookbehinds {
                    Ptr::null()
                } else {
                    self.new_lookaround_clock_array_uninitialized()
                },
                ConsumedCharacter::DidConsume,
            )
        } else {
            InterpreterThread::<Character>::new(
                pc,
                self.new_register_array_uninitialized(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                ConsumedCharacter::DidConsume,
            )
        }
    }

    #[inline]
    pub unsafe fn get_filtered_registers(
        &self,
        mut main_thread: InterpreterThread<Character>,
        filtered_registers: Ptr<Vector<i32>>,
    ) -> i32
    where
        Self: RunActiveThreadsToEnd,
    {
        if !self.only_captureless_lookbehinds {
            let err_code = self.fill_lookaround_captures(main_thread.p());
            if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return err_code;
            }
        }
        let registers = self.get_register_array(main_thread);
        if self.filter_groups_pc.has_value() {
            *filtered_registers.m() = Vector::with_data(
                self.new_register_array(UNDEFINED_REGISTER_VALUE),
                self.register_count_per_match as usize,
            );
            *filtered_registers.index(0).m() = *registers.index(0);
            *filtered_registers.index(1).m() = *registers.index(1);
            *filtered_registers.m() = FilterGroups::filter(
                *self.filter_groups_pc.deref_mut(),
                self.get_register_array(main_thread),
                self.get_quantifier_clock_array(main_thread),
                self.get_capture_clock_array(main_thread),
                if self.only_captureless_lookbehinds {
                    optional_3::<Vector<usize>>::from_nullopt_t(NULLOPT)
                } else {
                    optional_3::from_value(self.get_lookaround_clock_array(main_thread))
                },
                *filtered_registers,
                self.bytecode,
                self.zone,
            );
        } else {
            *filtered_registers.m() = registers;
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }

    #[inline]
    pub unsafe fn destroy_thread(&self, t: InterpreterThread<Character>) {
        self.free_register_array(t.register_array_begin);
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() {
            self.free_quantifier_clock_array(t.quantifier_clock_array_begin);
            self.free_capture_clock_array(t.captures_clock_array_begin);
            if !self.only_captureless_lookbehinds {
                self.free_lookaround_clock_array(t.lookaround_clock_array_begin);
                self.free_lookaround_match_index_array(t.lookaround_match_index_array_begin);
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
    pub unsafe fn is_pc_processed(&self, pc: i32, consumed_since_last_quantifier: ConsumedCharacter) -> bool {
        match consumed_since_last_quantifier {
            ConsumedCharacter::DidConsume => {
                self.pc_last_input_index.index(pc as usize).having_consumed_character == self.input_index
            }
            ConsumedCharacter::DidNotConsume => {
                self.pc_last_input_index.index(pc as usize).not_having_consumed_character == self.input_index
            }
        }
    }

    /// Mark a pc as having been processed since the last increment of
    /// `input_index`.
    #[inline]
    pub unsafe fn mark_pc_processed(&self, pc: i32, consumed_since_last_quantifier: ConsumedCharacter) {
        match consumed_since_last_quantifier {
            ConsumedCharacter::DidConsume => {
                self.pc_last_input_index.index(pc as usize).m().having_consumed_character = self.input_index;
            }
            ConsumedCharacter::DidNotConsume => {
                self.pc_last_input_index.index(pc as usize).m().not_having_consumed_character = self.input_index;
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
    pub register_array_begin: Ptr<i32>,
    /// Pointer to an array containing the input index when the thread did match
    /// a lookaround. Should be deallocated with
    /// `lookaround_match_index_array_allocator`.
    pub lookaround_match_index_array_begin: Ptr<i32>,
    /// Pointer to an array containing the clock when the
    /// register/quantifier/lookaround was last saved.  Should be deallocated
    /// with, respectively, `quantifier_array_allocator`,
    /// `capture_clock_array_allocator` and `lookaround_clock_array_allocator`.
    pub quantifier_clock_array_begin: Ptr<usize>,
    pub captures_clock_array_begin: Ptr<usize>,
    pub lookaround_clock_array_begin: Ptr<usize>,
    /// Describe whether the thread consumed a character since it last entered a
    /// quantifier. Since quantifier iterations that match the empty string are
    /// not allowed, we need to distinguish threads that are allowed to exit a
    /// quantifier iteration from those that are not.
    pub consumed_since_last_quantifier: ConsumedCharacter,
    pub _of: PhantomData<Character>,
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
        register_array_begin: Ptr<i32>,
        lookaround_match_index_array_begin: Ptr<i32>,
        quantifier_clock_array_begin: Ptr<usize>,
        capture_clock_array_begin: Ptr<usize>,
        lookaround_clock_array_begin: Ptr<usize>,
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
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().pc = other.pc;
        self.m().register_array_begin = other.register_array_begin;
        self.m().lookaround_match_index_array_begin = other.lookaround_match_index_array_begin;
        self.m().quantifier_clock_array_begin = other.quantifier_clock_array_begin;
        self.m().captures_clock_array_begin = other.captures_clock_array_begin;
        self.m().lookaround_clock_array_begin = other.lookaround_clock_array_begin;
        self.m().consumed_since_last_quantifier = other.consumed_since_last_quantifier;
        self.p()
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
    pub _of: PhantomData<Character>,
}

impl<Character: Copy> LastInputIndex<Character> {
    #[inline]
    pub unsafe fn new() -> Self { Self::with_having_consumed_character(-1, -1) }

    #[inline]
    pub unsafe fn with_having_consumed_character(
        having_consumed_character: i32,
        not_having_consumed_character: i32,
    ) -> Self {
        Self { having_consumed_character, not_having_consumed_character, _of: PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookaroundInfo<Character> {
    pub match_pc: i32,
    pub capture_pc: i32,
    pub type_: LookaroundType,
    pub _of: PhantomData<Character>,
}

impl NfaInterpreter<u8> {
    #[inline]
    pub unsafe fn run_active_threads_to_end(&self) -> i32 {
        // Run the initial thread, potentially forking new threads, until every
        // thread is blocked without further input.
        let error_code = self.run_active_threads();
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
        while if self.reverse {
            0 < self.input_index && self.input_index <= self.input.length()
        } else {
            0 <= self.input_index && self.input_index < self.input.length()
        } && !(self.found_match() && self.blocked_threads.is_empty())
        {
            // DCHECK(active_threads.is_empty());
            if OptionalStorageBaseBoolZoneList::has_value_2(&self.lookbehind_table.base) {
                fill(
                    self.lookbehind_table.arrow_mut_2().begin_mut(),
                    self.lookbehind_table.arrow_mut_2().end_mut(),
                    Ptr::to(&mut false),
                );
            }
            if self.reverse {
                self.m().input_index = self.input_index.wrapping_sub(1);
            }
            let input_char = *self.input.index(self.input_index as usize) as u16;
            if !self.reverse {
                self.m().input_index = self.input_index.wrapping_add(1);
            }
            if self.input_index % TICKS_BETWEEN_INTERRUPT_HANDLING == 0 {
                let err_code = self.handle_interrupts();
                if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                    return err_code;
                }
            }
            // We unblock all blocked_threads by feeding them the input char.
            self.flush_blocked_threads(input_char);
            // Run all threads until they block or accept.
            let error_code = self.run_active_threads();
            if error_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                return error_code;
            }
        }
        RegExp::INTERNAL_REGEXP_SUCCESS
    }
}

impl NfaInterpreter<u16> {
    #[inline]
    pub unsafe fn run_active_threads_to_end(&self) -> i32 {
        // Run the initial thread, potentially forking new threads, until every
        // thread is blocked without further input.
        let error_code = self.run_active_threads();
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
        while if self.reverse {
            0 < self.input_index && self.input_index <= self.input.length()
        } else {
            0 <= self.input_index && self.input_index < self.input.length()
        } && !(self.found_match() && self.blocked_threads.is_empty())
        {
            // DCHECK(active_threads.is_empty());
            if OptionalStorageBaseBoolZoneList::has_value_2(&self.lookbehind_table.base) {
                fill(
                    self.lookbehind_table.arrow_mut_2().begin_mut(),
                    self.lookbehind_table.arrow_mut_2().end_mut(),
                    Ptr::to(&mut false),
                );
            }
            if self.reverse {
                self.m().input_index = self.input_index.wrapping_sub(1);
            }
            let input_char = *self.input.index(self.input_index as usize);
            if !self.reverse {
                self.m().input_index = self.input_index.wrapping_add(1);
            }
            if self.input_index % TICKS_BETWEEN_INTERRUPT_HANDLING == 0 {
                let err_code = self.handle_interrupts();
                if err_code != RegExp::INTERNAL_REGEXP_SUCCESS {
                    return err_code;
                }
            }
            // We unblock all blocked_threads by feeding them the input char.
            self.flush_blocked_threads(input_char);
            // Run all threads until they block or accept.
            let error_code = self.run_active_threads();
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
    unsafe fn destroy(this: *mut NfaInterpreter<Character>) { NfaInterpreter::<Character>::destroy(&*this) }
}

pub trait ToCharacterVector<Character>: Sized {
    unsafe fn to_character_vector(str_: Tagged<String>, no_gc: Ptr<DisallowGarbageCollection>) -> Vector<Character>;
}

pub trait RunActiveThreadsToEnd: Sized {
    unsafe fn run_active_threads_to_end(&self) -> i32;
}

rt::forward!(NfaInterpreter<u8> as RunActiveThreadsToEnd: run_active_threads_to_end(&self) -> i32 = Self::run_active_threads_to_end);
rt::forward!(NfaInterpreter<u16> as RunActiveThreadsToEnd: run_active_threads_to_end(&self) -> i32 = Self::run_active_threads_to_end);

pub trait SatisfiesAssertion<Character>: Sized {
    unsafe fn satisfies_assertion(type_: AssertionType, context: Vector<Character>, position: i32) -> bool;
}

impl ExperimentalRegExpInterpreter {
    /// Executes a bytecode program in breadth-first NFA mode, without
    /// backtracking, to find matching substrings.  Tries to find up to
    /// `max_match_num` matches in `input`, starting at `start_index`.  Returns
    /// the actual number of matches found.  The boundaries of matching subranges
    /// are written to `matches_out`.  Provided in variants for one-byte and
    /// two-byte strings.
    pub unsafe fn find_matches(
        isolate: Ptr<Isolate>,
        call_origin: RegExpCallOrigin,
        bytecode: Tagged<TrustedByteArray>,
        register_count_per_match: i32,
        input: Tagged<String>,
        start_index: i32,
        output_registers: Ptr<i32>,
        output_register_count: i32,
        zone: Ptr<Zone>,
    ) -> i32 {
        // DCHECK(input->is_flat());
        let no_gc = DisallowGarbageCollection::new();
        if {
            rt::local!(FlatContent, mut t = input.get_flat_content(no_gc.p()));
            t.is_one_byte()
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
            interpreter.find_matches(output_registers, output_register_count)
        } else {
            // DCHECK(input->get_flat_content(no_gc).is_two_byte());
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
            interpreter.find_matches(output_registers, output_register_count)
        }
    }
}
