// Copyright 2008 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/dfa.cc

use std::marker::PhantomData;
use crate::imports::{construct_with_file_and_severity, lock, lock_shared, stderr, unlock, unlock_shared};
use crate::lib::absl::base::call_once::call_once;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate655355_1048584, FormatSpecTemplate655355_1179647,
    FormatSpecTemplate655355_655355,
};
use crate::lib::absl::strings::str_format::{
    format_conversion_char_set, fprintf_with_2_args, fprintf_with_5_args, fprintf_with_arg, str_format,
    str_format_with_arg,
};
use crate::lib::absl::synchronization::mutex::{Mutex, MutexLock};
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::sort_2;
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE};
use crate::lib::deque::deque;
use crate::lib::functional::{__policy_storage, function_5};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::swap_mut;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::absl::base::call_once::{call_once_prog, call_once_prog_2};
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{fprintf_io_file, str_format_format_spec_template};
use crate::test_::unittests::copies::lib::absl::types::span;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapI32DFAState, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetDFAState, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorDFAStateFlatHashMapPolicy, eq_2, ne_4, raw_hash_set_2, raw_hash_set_2_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{AbslHashValue, HashImpl, HashStateBase, MixingHashState};
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{
    EMPTY_BEGIN_LINE, EMPTY_BEGIN_TEXT, EMPTY_END_LINE, EMPTY_END_TEXT, EMPTY_NON_WORD_BOUNDARY, EMPTY_WORD_BOUNDARY,
    InstOp, Prog, ProgAnchor, ProgMatchKind, begin_ptr, end_ptr,
};
use crate::third_party::re2::src::re2::re2::{
    DFASearchFailure, DFAStateCacheReset, get_dfa_search_failure_hook, get_dfa_state_cache_reset_hook,
};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;
use crate::third_party::re2::src::util::strutil::prefix_successor;
use rt::{Place as _, Ptr, Text as _};

// A DFA (deterministic finite automaton)-based regular expression search.
//
// The DFA search has two main parts: the construction of the automaton,
// which is represented by a graph of State structures, and the execution
// of the automaton over a given input string.
//
// The basic idea is that the State graph is constructed so that the
// execution can simply start with a state s, and then for each byte c in
// the input string, execute "s = s->next[c]", checking at each point whether
// the current s represents a matching state.
//
// The simple explanation just given does convey the essence of this code,
// but it omits the details of how the State graph gets constructed as well
// as some performance-driven optimizations to the execution of the automaton.
// All these details are explained in the comments for the code following
// the definition of class DFA.
//
// See http://swtch.com/~rsc/regexp/ for a very bare-bones equivalent.

// Silence "zero-sized array in struct/union" warning for DFA::State::next.

/// Controls whether the DFA should bail out early if the NFA would be faster.
pub static DFA_SHOULD_BAIL_WHEN_SLOW: rt::Global<bool> = rt::Global::new(true);

impl Prog {
    /// Controls whether the DFA should bail out early if the NFA would be faster.
    /// FOR TESTING ONLY.
    pub unsafe fn testing_only_set_dfa_should_bail_when_slow(b: bool) { *DFA_SHOULD_BAIL_WHEN_SLOW.p().m() = b; }
}

/// Changing this to true compiles in prints that trace execution of the DFA.
/// Generates a lot of output -- only useful for debugging.
pub const EXTRA_DEBUG: bool = false;

/// A DFA implementation of a regular expression program.
/// Since this is entirely a forward declaration mandated by C++,
/// some of the comments here are better understood after reading
/// the comments in the sections that follow the DFA definition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFA {
    /// Constant after initialization.
    /// The regular expression program to run.
    pub prog: Ptr<Prog>,
    /// The kind of DFA.
    pub kind: ProgMatchKind,
    /// initialization failed (out of memory)
    pub init_failed: bool,
    /// mutex >= cache_mutex.r
    pub mutex: Mutex,
    /// Scratch areas, protected by mutex.
    /// Two pre-allocated work queues.
    pub q0: Ptr<DFAWorkq>,
    pub q1: Ptr<DFAWorkq>,
    /// Pre-allocated stack for add_to_queue
    pub stack: PODArray<i32>,
    /// State* cache.  Many threads use and add to the cache simultaneously,
    /// holding cache_mutex for reading and mutex (above) when adding.
    /// If the cache fills and needs to be discarded, the discarding is done
    /// while holding cache_mutex for writing, to avoid interrupting other
    /// readers.  Any State* pointers are only valid while cache_mutex
    /// is held.
    pub cache_mutex: Mutex,
    /// Total memory budget for all States.
    pub mem_budget: isize,
    /// Amount of memory remaining for new States.
    pub state_budget: isize,
    /// All States computed so far.
    pub state_cache: FlatHashSetDFAState,
    pub start: [StartInfo; DFA::MAX_START as usize],
}

/// A single DFA state.  The DFA is represented as a graph of these
/// States, linked by the next pointers.  If in state s and reading
/// byte c, the next state should be s->next[c].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFAState {
    /// Instruction pointers in the state.
    pub inst: Ptr<i32>,
    /// # of inst pointers.
    pub ninst: i32,
    /// Empty string bitfield flags in effect on the way
    /// into this state, along with FLAG_MATCH if this
    /// is a matching state.
    pub flag: u32,
    /// Outgoing arrows from State,
    /// one per input byte class
    pub next: [AtomicPtr<Ptr<DFAState>>; 0],
}

impl DFAState {
    #[inline]
    pub unsafe fn is_match(&self) -> bool { (self.flag & DFA::FLAG_MATCH) != 0 }
}

#[inline]
pub unsafe fn absl_hash_value(h: MixingHashState, a: Ptr<DFAState>) -> MixingHashState {
    let ainst = Span::with_array(a.inst, a.ninst as usize);
    HashStateBase::combine_with_value_u32(h, a.flag.p(), ainst)
}

#[inline]
pub unsafe fn eq(a: Ptr<DFAState>, b: Ptr<DFAState>) -> bool {
    let ainst = Span::with_array(a.inst, a.ninst as usize);
    let binst = Span::with_array(b.inst, b.ninst as usize);
    a == b || (a.flag == b.flag && span::eq(ainst, binst))
}

pub type DFAEnum = u32;
impl DFA {
    /// imaginary byte at end of text
    pub const BYTE_END_TEXT: DFAEnum = 256;
    /// State.flag: bits holding kEmptyXXX flags
    pub const FLAG_EMPTY_MASK: DFAEnum = 0xFF;
    /// State.flag: this is a matching state
    pub const FLAG_MATCH: DFAEnum = 0x0100;
    /// State.flag: last byte was a word char
    pub const FLAG_LAST_WORD: DFAEnum = 0x0200;
    /// needed kEmpty bits are or'ed in shifted left
    pub const FLAG_NEED_SHIFT: DFAEnum = 16;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateHash {
    pub _empty: u8,
}

impl StateHash {
    #[inline]
    pub unsafe fn call(self, a: Ptr<DFAState>) -> usize { HashImpl::<DFAState> { _empty: 0, _of: PhantomData }.call(a) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateEqual {
    pub _empty: u8,
}

impl StateEqual {
    #[inline]
    pub unsafe fn call(self, a: Ptr<DFAState>, b: Ptr<DFAState>) -> bool { eq(a, b) }
}

pub type DFAEnum_2 = u32;
impl DFA {
    /// Indices into start for unanchored searches.
    /// Add START_ANCHORED for anchored searches.
    /// text at beginning of context
    pub const START_BEGIN_TEXT: DFAEnum_2 = 0;
    /// text at beginning of line
    pub const START_BEGIN_LINE: DFAEnum_2 = 2;
    /// text follows a word character
    pub const START_AFTER_WORD_CHAR: DFAEnum_2 = 4;
    /// text follows non-word character
    pub const START_AFTER_NON_WORD_CHAR: DFAEnum_2 = 6;
    pub const MAX_START: DFAEnum_2 = 8;
    pub const START_ANCHORED: DFAEnum_2 = 1;
}

/// Search parameters
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchParams {
    pub text: string_view,
    pub context: string_view,
    pub anchored: bool,
    pub can_prefix_accel: bool,
    pub want_earliest_match: bool,
    pub run_forward: bool,
    pub start: Ptr<DFAState>,
    pub cache_lock: Ptr<RWLocker>,
    /// "out" parameter: whether search gave up
    pub failed: bool,
    /// "out" parameter: end pointer for match
    pub ep: Ptr<i8>,
    pub matches: Ptr<SparseSet>,
}

impl SearchParams {
    #[inline]
    pub unsafe fn new(text: string_view, context: string_view, cache_lock: Ptr<RWLocker>) -> Self {
        Self {
            text,
            context,
            anchored: false,
            can_prefix_accel: false,
            want_earliest_match: false,
            run_forward: false,
            start: Ptr::null(),
            cache_lock,
            failed: false,
            ep: Ptr::null(),
            matches: Ptr::null(),
        }
    }
}

/// Before each search, the parameters to Search are analyzed by
/// analyze_search to determine the state in which to start.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartInfo {
    pub start: AtomicPtr<Ptr<DFAState>>,
}

impl StartInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: AtomicPtr::<Ptr<DFAState>>::from_value(Ptr::null()) } }
}

impl DFA {
    #[inline]
    pub unsafe fn ok(&self) -> bool { !self.init_failed }
}

impl DFAState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { inst: Ptr::null(), ninst: 0, flag: 0, next: rt::zeroed!([AtomicPtr<Ptr<Self>>; 0]) }
    }
}

impl DFA {
    pub unsafe fn search_fff_plain(p0: *mut Self, p1: *mut SearchParams) -> bool { (*p0).search_fff(Ptr::new(p1)) }

    pub unsafe fn search_fft_plain(p0: *mut Self, p1: *mut SearchParams) -> bool { (*p0).search_fft(Ptr::new(p1)) }

    pub unsafe fn search_ftf_plain(p0: *mut Self, p1: *mut SearchParams) -> bool { (*p0).search_ftf(Ptr::new(p1)) }

    pub unsafe fn search_ftt_plain(p0: *mut Self, p1: *mut SearchParams) -> bool { (*p0).search_ftt(Ptr::new(p1)) }

    pub unsafe fn search_tff_plain(p0: *mut Self, p1: *mut SearchParams) -> bool { (*p0).search_tff(Ptr::new(p1)) }

    pub unsafe fn search_tft_plain(p0: *mut Self, p1: *mut SearchParams) -> bool { (*p0).search_tft(Ptr::new(p1)) }

    pub unsafe fn search_ttf_plain(p0: *mut Self, p1: *mut SearchParams) -> bool { (*p0).search_ttf(Ptr::new(p1)) }

    pub unsafe fn search_ttt_plain(p0: *mut Self, p1: *mut SearchParams) -> bool { (*p0).search_ttt(Ptr::new(p1)) }

    /// Looks up bytes in bytemap but handles case c == BYTE_END_TEXT too.
    #[inline]
    pub unsafe fn byte_map(&self, c: i32) -> i32 {
        if c == Self::BYTE_END_TEXT as i32 {
            return self.prog.bytemap_range();
        }
        *self.prog.bytemap().offset(c as isize) as i32
    }
}

rt::forward!(MixingHashState as AbslHashValue<Ptr<DFAState>>: absl_hash_value(h: Self, a: Ptr<DFAState>) -> Self = absl_hash_value);

/// Shorthand for casting to uint8_t*.
#[inline]
pub unsafe fn byte_ptr(v: Ptr<rt::c_void>) -> Ptr<u8> { v.cast() }

// Work queues

// Marks separate thread groups of different priority
// in the work queue when in leftmost-longest matching mode.

// Separates the match IDs from the instructions in inst.
// Used only for "many match" DFA states.

/// Internally, the DFA uses a sparse array of
/// program instruction pointers as a work queue.
/// In leftmost longest mode, marks separate sections
/// of workq that started executing at different
/// locations in the string (earlier locations first).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFAWorkq {
    pub base: SparseSet,
    /// size excluding marks
    pub n: i32,
    /// maximum number of marks
    pub maxmark: i32,
    /// id of next mark
    pub nextmark: i32,
    /// last inserted was mark
    pub last_was_mark: bool,
}

rt::derives!(DFAWorkq, base: SparseSet);

impl DFAWorkq {
    #[inline]
    pub unsafe fn destroy(&self) { SparseSet::destroy(self); }

    /// Constructor: n is number of normal slots, maxmark number of mark slots.
    #[inline]
    pub unsafe fn new(n: i32, maxmark: i32) -> Self {
        Self { base: SparseSet::new(n.wrapping_add(maxmark)), n, maxmark, nextmark: n, last_was_mark: true }
    }

    #[inline]
    pub unsafe fn is_mark(&self, i: i32) -> bool { i >= self.n }

    #[inline]
    pub unsafe fn maxmark(&self) -> i32 { self.maxmark }

    #[inline]
    pub unsafe fn clear(&self) {
        SparseSet::clear(self);
        self.m().nextmark = self.n;
    }

    #[inline]
    pub unsafe fn mark(&self) {
        if self.last_was_mark {
            return;
        }
        self.m().last_was_mark = false;
        SparseSet::insert_new(self, {
            let v = self.nextmark;
            self.m().nextmark = v.wrapping_add(1);
            v
        });
    }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.n.wrapping_add(self.maxmark) }

    #[inline]
    pub unsafe fn insert_new(&self, id: i32) {
        self.m().last_was_mark = false;
        SparseSet::insert_new(self, id);
    }
}

impl DFA {
    pub unsafe fn construct(&self, prog: Ptr<Prog>, kind: ProgMatchKind, max_mem: isize) {
        self.m().prog = prog;
        self.m().kind = kind;
        self.m().init_failed = false;
        self.m().mutex = Mutex::new();
        self.m().q0 = Ptr::null();
        self.m().q1 = Ptr::null();
        self.m().stack = PODArray::<i32>::new();
        self.m().cache_mutex = Mutex::new();
        self.m().mem_budget = max_mem;
        self.m().state_cache = FlatHashSetDFAState::new();
        rt::construct_array(self.start.p().cast::<StartInfo>(), rt::len(self.start.p()), |e_1| {
            *e_1.m() = StartInfo::new()
        });
        if EXTRA_DEBUG {
            let a = *stderr.p();
            let mut t = FormatSpecTemplate2::<655355, 524292>::new(c"\nkind %d\n%s\n".p());
            let p = self.kind.p();
            rt::object!(string, t_2 = self.prog.dump_unanchored());
            fprintf_with_2_args(a, t.p(), *p, t_2);
        }
        let mut nmark: i32 = 0;
        if matches!(self.kind, ProgMatchKind::LongestMatch) {
            nmark = self.prog.size();
        }
        // See DFA::add_to_queue() for why this is so.
        let nstack = self
            .prog
            .inst_count(InstOp::InstCapture)
            .wrapping_add(self.prog.inst_count(InstOp::InstEmptyWidth))
            .wrapping_add(self.prog.inst_count(InstOp::InstNop))
            .wrapping_add(nmark)
            .wrapping_add(1); // + 1 for start inst
        // Account for space needed for DFA, q0, q1, stack.
        self.m().mem_budget = self.mem_budget.wrapping_sub(size_of::<Self>() as isize);
        self.m().mem_budget = (self.mem_budget as usize).wrapping_sub(
            (self.prog.size().wrapping_add(nmark) as usize)
                .wrapping_mul(size_of::<i32>() + size_of::<i32>())
                .wrapping_mul(2),
        ) as isize; // q0, q1
        self.m().mem_budget = self.mem_budget.wrapping_sub((nstack as isize).wrapping_mul(size_of::<i32>() as isize)); // stack
        if self.mem_budget < 0 {
            self.m().init_failed = true;
            return;
        }
        self.m().state_budget = self.mem_budget;
        // Make sure there is a reasonable amount of working room left.
        // At minimum, the search requires room for two states in order
        // to limp along, restarting frequently.  We'll get better performance
        // if there is room for a larger number of states, say 20.
        // Note that a state stores list heads only, so we use the program
        // list count for the upper bound, not the program size.
        let nnext = self.prog.bytemap_range().wrapping_add(1); // + 1 for BYTE_END_TEXT slot
        let one_state = size_of::<DFAState>()
            .wrapping_add((nnext as usize).wrapping_mul(size_of::<AtomicPtr<Ptr<DFAState>>>()))
            .wrapping_add((self.prog.list_count().wrapping_add(nmark) as usize).wrapping_mul(size_of::<i32>()))
            as isize;
        if self.state_budget < 20isize.wrapping_mul(one_state) {
            self.m().init_failed = true;
            return;
        }
        self.m().q0 = rt::new_at(
            rt::operator_new(size_of::<DFAWorkq>()).cast::<DFAWorkq>(),
            DFAWorkq::new(self.prog.size(), nmark),
        );
        self.m().q1 = rt::new_at(
            rt::operator_new(size_of::<DFAWorkq>()).cast::<DFAWorkq>(),
            DFAWorkq::new(self.prog.size(), nmark),
        );
        self.stack.assign_move(Ptr::to(&mut rt::scoped(PODArray::<i32>::with_len(nstack)).0));
    }

    pub unsafe fn destroy(&self) {
        if !self.q0.is_null() {
            self.q0.destroy();
            rt::operator_delete(self.q0.cast::<rt::c_void>());
        }
        if !self.q1.is_null() {
            self.q1.destroy();
            rt::operator_delete(self.q1.cast::<rt::c_void>());
        }
        self.clear_cache();
        self.state_cache.destroy();
        self.stack.destroy();
    }
}

// In the DFA state graph, s->next[c] == NULL means that the
// state has not yet been computed and needs to be.  We need
// a different special value to signal that s->next[c] is a
// state that can never lead to a match (and thus the search
// can be called off).  Hence DeadState.
macro_rules! deadstate {
    () => {
        Ptr::new(1usize as *mut crate::third_party::re2::src::re2::dfa::DFAState)
    };
}
pub(crate) use deadstate;

// Signals that the rest of the string matches no matter what it is.
macro_rules! fullmatchstate {
    () => {
        Ptr::new(2usize as *mut crate::third_party::re2::src::re2::dfa::DFAState)
    };
}
pub(crate) use fullmatchstate;

macro_rules! specialstatemax {
    () => {
        Ptr::new(2usize as *mut crate::third_party::re2::src::re2::dfa::DFAState)
    };
}
pub(crate) use specialstatemax;

impl DFA {
    // In the DFA state graph, s->next[c] == NULL means that the
    // state has not yet been computed and needs to be.  We need
    // a different special value to signal that s->next[c] is a
    // state that can never lead to a match (and thus the search
    // can be called off).  Hence DeadState.

    // Signals that the rest of the string matches no matter what it is.

    // Debugging printouts

    /// For debugging, returns a text representation of a Workq.
    /// For debugging, returns a string representation of the work queue.
    pub unsafe fn dump_workq(ret: Ptr<string>, q: Ptr<DFAWorkq>) {
        *ret.m() = string::new();
        let _s = rt::guard(ret);
        let mut sep = Ptr::new(rt::EMPTY.as_ptr());
        let mut it = q.begin();
        while it != q.end() {
            if q.is_mark(*it) {
                ret.add_assign_2(c"|".p());
                sep = Ptr::new(rt::EMPTY.as_ptr());
            } else {
                {
                    let mut t = FormatSpecTemplate2::<262148, 655355>::new(c"%s%d".p());
                    rt::object!(string, t_2 = str_format::<i32, 655355>(t.p(), sep, it));
                    ret.add_assign(t_2);
                }
                sep = c",".p();
            }
            it = it.add(1);
        }
        core::mem::forget(_s);
    }

    /// For debugging, returns a text representation of State.
    /// For debugging, returns a string representation of the state.
    pub unsafe fn dump_state(ret: Ptr<string>, state: Ptr<DFAState>) {
        if state.is_null() {
            *ret.m() = string::with_value(c"_".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        if state == deadstate!() {
            *ret.m() = string::with_value(c"X".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        if state == fullmatchstate!() {
            *ret.m() = string::with_value(c"*".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        *ret.m() = string::new();
        let _s = rt::guard(ret);
        let mut sep = Ptr::new(rt::EMPTY.as_ptr());
        {
            let mut t = FormatSpecTemplate::<{ format_conversion_char_set::P }>::new(c"(%p)".p());
            rt::object!(string, t_2 = str_format_format_spec_template(t.p(), state));
            ret.add_assign(t_2);
        }
        let mut i: i32 = 0;
        while i < state.ninst {
            if *state.inst.offset(i as isize) == -1 {
                ret.add_assign_2(c"|".p());
                sep = Ptr::new(rt::EMPTY.as_ptr());
            } else if *state.inst.offset(i as isize) == -2 {
                ret.add_assign_2(c"||".p());
                sep = Ptr::new(rt::EMPTY.as_ptr());
            } else {
                {
                    let mut t = FormatSpecTemplate2::<262148, 655355>::new(c"%s%d".p());
                    rt::object!(string, t_2 = str_format::<i32, 655355>(t.p(), sep, state.inst.offset(i as isize)));
                    ret.add_assign(t_2);
                }
                sep = c",".p();
            }
            i += 1;
        }
        {
            let mut t = FormatSpecTemplate::<655355>::new(c" flag=%#x".p());
            rt::object!(string, t_2 = str_format_with_arg::<u32, 655355>(t.p(), state.flag.p()));
            ret.add_assign(t_2);
        }
        core::mem::forget(_s);
    }

    //
    //
    // DFA state graph construction.
    //
    // The DFA state graph is a heavily-linked collection of State* structures.
    // The state_cache is a set of all the State structures ever allocated,
    // so that if the same state is reached by two different paths,
    // the same State structure can be used.  This reduces allocation
    // requirements and also avoids duplication of effort across the two
    // identical states.
    //
    // A State is defined by an ordered list of instruction ids and a flag word.
    //
    // The choice of an ordered list of instructions differs from a typical
    // textbook DFA implementation, which would use an unordered set.
    // Textbook descriptions, however, only care about whether
    // the DFA matches, not where it matches in the text.  To decide where the
    // DFA matches, we need to mimic the behavior of the dominant backtracking
    // implementations like PCRE, which try one possible regular expression
    // execution, then another, then another, stopping when one of them succeeds.
    // The DFA execution tries these many executions in parallel, representing
    // each by an instruction id.  These pointers are ordered in the State.inst
    // list in the same order that the executions would happen in a backtracking
    // search: if a match is found during execution of inst[2], inst[i] for i>=3
    // can be discarded.
    //
    // Textbooks also typically do not consider context-aware empty string operators
    // like ^ or $.  These are handled by the flag word, which specifies the set
    // of empty-string operators that should be matched when executing at the
    // current text position.  These flag bits are defined in prog.h.
    // The flag word also contains two DFA-specific bits: FLAG_MATCH if the state
    // is a matching state (one that reached a InstMatch in the program)
    // and FLAG_LAST_WORD if the last processed byte was a word character, for the
    // implementation of \B and \b.
    //
    // The flag word also contains, shifted up 16 bits, the bits looked for by
    // any InstEmptyWidth instructions in the state.  These provide a useful
    // summary indicating when new flags might be useful.
    //
    // The permanent representation of a State's instruction ids is just an array,
    // but while a state is being analyzed, these instruction ids are represented
    // as a Workq, which is an array that allows iteration in insertion order.

    // NOTE(rsc): The choice of State construction determines whether the DFA
    // mimics backtracking implementations (so-called leftmost first matching) or
    // traditional DFA implementations (so-called leftmost longest matching as
    // prescribed by POSIX).  This implementation chooses to mimic the
    // backtracking implementations, because we want to replace PCRE.  To get
    // POSIX behavior, the states would need to be considered not as a simple
    // ordered list of instruction ids, but as a list of unordered sets of instruction
    // ids.  A match by a state in one set would inhibit the running of sets
    // farther down the list but not other instruction ids in the same set.  Each
    // set would correspond to matches beginning at a given point in the string.
    // This is implemented by separating different sets with Mark pointers.

    /// Looks up and returns the State corresponding to a Workq.
    /// L >= mutex
    /// Looks in the State cache for a State matching q, flag.
    /// If one is found, returns it.  If one is not found, allocates one,
    /// inserts it in the cache, and returns it.
    /// If mq is not null, MatchSep and the match IDs in mq will be appended
    /// to the State.
    pub unsafe fn workq_to_cached_state(&self, q: Ptr<DFAWorkq>, mq: Ptr<DFAWorkq>, mut flag: u32) -> Ptr<DFAState> {
        // mutex.assert_held();

        // Construct array of instruction ids for the new state.
        // In some cases, InstAltMatch may trigger an upgrade to FullMatchState.
        // Otherwise, "compress" q down to list heads for storage; state_to_workq()
        // will "decompress" it for computation by exploring from each list head.
        //
        // Historically, only InstByteRange, InstEmptyWidth and InstMatch were
        // useful to keep, but it turned out that InstAlt was necessary to keep:
        //
        // > [*] InstAlt would seem useless to record in a state, since
        // > we've already followed both its arrows and saved all the
        // > interesting states we can reach from there.  The problem
        // > is that one of the empty-width instructions might lead
        // > back to the same InstAlt (if an empty-width operator is starred),
        // > producing a different evaluation order depending on whether
        // > we keep the InstAlt to begin with.  Sigh.
        // > A specific case that this affects is /(^|a)+/ matching "a".
        // > If we don't save the InstAlt, we will match the whole "a" (0,1)
        // > but in fact the correct leftmost-first match is the leading "" (0,0).
        //
        // Recall that flattening transformed the Prog from "tree" form to "list"
        // form: in the former, InstAlt existed explicitly... and abundantly; in
        // the latter, it's implied between the instructions that compose a list.
        // Thus, because the information wasn't lost, the bug doesn't remanifest.
        rt::scoped!(PODArray<i32>, inst = PODArray::<i32>::with_len(q.size()));
        let mut n: i32 = 0;
        let mut needflags: u32 = 0; // flags needed by InstEmptyWidth instructions
        let mut sawmatch = false; // whether queue contains guaranteed InstMatch
        let mut sawmark = false; // whether queue contains a Mark
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_2_args::<_, _, _, _, Ptr<string>>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate2::<524292, 655355>::new(c"WorkqToCachedState %s [%#x]".p())),
                {
                    Self::dump_workq(t.p(), q);
                    t.live()
                },
                flag.p(),
            );
        }
        let mut it = q.begin();
        'outer: while it != q.end() {
            'next: {
                let id = *it;
                if sawmatch && (matches!(self.kind, ProgMatchKind::FirstMatch) || q.is_mark(id)) {
                    break 'outer;
                }
                if q.is_mark(id) {
                    if n > 0 && *inst.index(n - 1) != -1 {
                        sawmark = true;
                        *inst
                            .index({
                                let v = n;
                                n = v.wrapping_add(1);
                                v
                            })
                            .m() = -1;
                    }
                    break 'next;
                }
                let mut ip = self.prog.inst(id);
                if ip.opcode() == InstOp::InstAltMatch {
                    // This state will continue to a match no matter what
                    // the rest of the input is.  If it is the highest priority match
                    // being considered, return the special FullMatchState
                    // to indicate that it's all matches from here out.
                    if !matches!(self.kind, ProgMatchKind::ManyMatch)
                        && (!matches!(self.kind, ProgMatchKind::FirstMatch)
                            || (it == q.begin() && ip.greedy(self.prog)))
                        && (!matches!(self.kind, ProgMatchKind::LongestMatch) || !sawmark)
                        && (flag & Self::FLAG_MATCH) != 0
                    {
                        if EXTRA_DEBUG {
                            fprintf_io_file(
                                *stderr.p(),
                                Ptr::to(&mut FormatSpecTemplate0::new(c" -> FullMatchState\n".p())),
                            );
                        }
                        return fullmatchstate!();
                    }
                }
                // Record iff id is the head of its list, which must
                // be the case if id-1 is the last of *its* list. :)
                if self.prog.inst(id.wrapping_sub(1)).last() != 0 {
                    *inst
                        .index({
                            let v = n;
                            n = v.wrapping_add(1);
                            v
                        })
                        .m() = *it;
                }
                if matches!(ip.opcode(), InstOp::InstEmptyWidth) {
                    needflags |= ip.empty();
                }
                if matches!(ip.opcode(), InstOp::InstMatch) && !self.prog.anchor_end() {
                    sawmatch = true;
                }
            }
            it = it.add(1);
        }
        if n > 0 && *inst.index(n - 1) == -1 {
            n -= 1;
        }
        // If there are no empty-width instructions waiting to execute,
        // then the extra flag bits will not be used, so there is no
        // point in saving them.  (Discarding them reduces the number
        // of distinct states.)
        if needflags == 0 {
            flag &= Self::FLAG_MATCH;
        }
        // NOTE(rsc): The code above cannot do flag &= needflags,
        // because if the right flags were present to pass the current
        // InstEmptyWidth instructions, new InstEmptyWidth instructions
        // might be reached that in turn need different flags.
        // The only sure thing is that if there are no InstEmptyWidth
        // instructions at all, no flags will be needed.
        // We could do the extra work to figure out the full set of
        // possibly needed flags by exploring past the InstEmptyWidth
        // instructions, but the check above -- are any flags needed
        // at all? -- handles the most common case.  More fine-grained
        // analysis can only be justified by measurements showing that
        // too many redundant states are being allocated.

        // If there are no Insts in the list, it's a dead state,
        // which is useful to signal with a special pointer so that
        // the execution loop can stop early.  This is only okay
        // if the state is *not* a matching state.
        if n == 0 && flag == 0 {
            if EXTRA_DEBUG {
                fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c" -> DeadState\n".p())));
            }
            return deadstate!();
        }
        // If we're in longest match mode, the state is a sequence of
        // unordered state sets separated by Marks.  Sort each set
        // to canonicalize, to reduce the number of distinct sets stored.
        if matches!(self.kind, ProgMatchKind::LongestMatch) {
            let mut ip = inst.data();
            let ep = ip.offset(n as isize);
            while ip < ep {
                let mut markp = ip;
                while markp < ep && *markp != -1 {
                    markp = markp.add(1);
                }
                sort_2(ip, markp);
                if markp < ep {
                    markp = markp.add(1);
                }
                ip = markp;
            }
        }
        // If we're in many match mode, canonicalize for similar reasons:
        // we have an unordered set of states (i.e. we don't have Marks)
        // and sorting will reduce the number of distinct sets stored.
        if matches!(self.kind, ProgMatchKind::ManyMatch) {
            let mut ip = inst.data();
            let ep = ip.offset(n as isize);
            sort_2(ip, ep);
        }
        // Append MatchSep and the match IDs in mq if necessary.
        if !mq.is_null() {
            *inst
                .index({
                    let v = n;
                    n = v.wrapping_add(1);
                    v
                })
                .m() = -2;
            let mut i = mq.begin();
            while i != mq.end() {
                let id = *i;
                let mut ip = self.prog.inst(id);
                if matches!(ip.opcode(), InstOp::InstMatch) {
                    *inst
                        .index({
                            let v = n;
                            n = v.wrapping_add(1);
                            v
                        })
                        .m() = ip.match_id();
                }
                i = i.add(1);
            }
        }
        // Save the needed empty-width flags in the top bits for use later.
        flag |= needflags << Self::FLAG_NEED_SHIFT;
        let state = self.cached_state(inst.data(), n, flag);
        state
    }

    /// Looks up and returns a State matching the inst, ninst, and flag.
    /// L >= mutex
    /// Looks in the State cache for a State matching inst, ninst, flag.
    /// If one is found, returns it.  If one is not found, allocates one,
    /// inserts it in the cache, and returns it.
    pub unsafe fn cached_state(&self, inst: Ptr<i32>, ninst: i32, flag: u32) -> Ptr<DFAState> {
        // mutex.assert_held();

        // Look in the cache for a pre-existing state.
        // We have to initialise the struct like this because otherwise
        // MSVC will complain about the flexible array member. :(
        let mut state = DFAState::new();
        state.inst = inst;
        state.ninst = ninst;
        state.flag = flag;
        let it = raw_hash_set_2_2::<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual>::find::<
            Ptr<DFAState>,
            Ptr<DFAState>,
            Ptr<DFAState>,
        >(&self.state_cache, Ptr::to(&mut state.p()));
        if ne_4(
            it.p(),
            Ptr::to(&mut raw_hash_set_2_2::<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual>::end_mut::<
                Ptr<DFAState>,
            >(&self.state_cache)),
        ) {
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c" -cached-> %s\n".p())),
                    {
                        Self::dump_state(t.p(), *it.deref::<Ptr<DFAState>>());
                        t.live()
                    },
                );
            }
            return *it.deref::<Ptr<DFAState>>();
        }
        // Must have enough memory for new state.
        // In addition to what we're going to allocate,
        // the state cache hash table seems to incur about 18 bytes per
        // State*. Worst case for non-small sets is it being half full, where each
        // value present takes up 1 byte hash sample plus the pointer itself.
        let state_cache_overhead: i32 = 18;
        let nnext = self.prog.bytemap_range().wrapping_add(1); // + 1 for BYTE_END_TEXT slot
        let mem = size_of::<DFAState>()
            .wrapping_add((nnext as usize).wrapping_mul(size_of::<AtomicPtr<Ptr<DFAState>>>()))
            as i32;
        let instmem = ninst.wrapping_mul(size_of::<i32>() as i32);
        if self.mem_budget < mem.wrapping_add(instmem).wrapping_add(state_cache_overhead) as isize {
            self.m().mem_budget = -1;
            return Ptr::null();
        }
        self.m().mem_budget =
            self.mem_budget.wrapping_sub(mem.wrapping_add(instmem).wrapping_add(state_cache_overhead) as isize);
        // Allocate new state along with room for next and inst.
        // inst is stored separately since it's colder; this also
        // means that the States for a given DFA are the same size
        // class, so the allocator can hopefully pack them better.
        let space = Ptr::to(&mut rt::zeroed!(allocator<i8>)).allocate(mem as usize);
        let s = rt::new_at(space.cast::<DFAState>(), DFAState::new());
        rt::construct_array(s.next.p().cast::<AtomicPtr<Ptr<DFAState>>>(), nnext as usize, |e_4| {
            *e_4.m() = AtomicPtr::<Ptr<DFAState>>::new()
        });
        // Work around a unfortunate bug in older versions of libstdc++.
        // (https://gcc.gnu.org/bugzilla/show_bug.cgi?id=64658)
        for i in 0..nnext {
            rt::new_at(
                s.next.p().cast::<AtomicPtr<Ptr<DFAState>>>().offset(i as isize),
                AtomicPtr::<Ptr<DFAState>>::from_value(Ptr::null()),
            );
        }
        s.m().inst = Ptr::to(&mut rt::zeroed!(allocator<i32>)).allocate(ninst as usize);
        s.inst;
        rt::memmove(s.inst.cast::<rt::c_void>(), inst.cast::<rt::c_void>(), instmem as usize);
        s.m().ninst = ninst;
        s.m().flag = flag;
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c" -> %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        // Put state in cache and return it.
        raw_hash_set_2_2::<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual>::insert_value(&self.state_cache, s);
        s
    }

    /// Clear the cache entirely.
    /// Must hold cache_mutex.w or be in destructor.
    /// Clear the cache.  Must hold cache_mutex.w or be in destructor.
    pub unsafe fn clear_cache(&self) {
        let begin =
            raw_hash_set_2_2::<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual>::begin(&self.state_cache);
        let end = raw_hash_set_2_2::<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual>::end_mut::<Ptr<DFAState>>(
            &self.state_cache,
        );
        while ne_4(begin.p(), end.p()) {
            let tmp = begin;
            begin.inc();
            // Deallocate the instruction array, which is stored separately as above.
            Ptr::to(&mut rt::zeroed!(allocator<i32>))
                .deallocate((*tmp.deref::<Ptr<DFAState>>()).inst, (*tmp.deref::<Ptr<DFAState>>()).ninst as usize);
            // Deallocate the blob of memory that we allocated in DFA::cached_state().
            // We recompute mem in order to benefit from sized delete where possible.
            let nnext = self.prog.bytemap_range().wrapping_add(1); // + 1 for BYTE_END_TEXT slot
            let mem = size_of::<DFAState>()
                .wrapping_add((nnext as usize).wrapping_mul(size_of::<AtomicPtr<Ptr<DFAState>>>()))
                as i32;
            Ptr::to(&mut rt::zeroed!(allocator<i8>)).deallocate((*tmp.deref::<Ptr<DFAState>>()).cast(), mem as usize);
        }
        raw_hash_set_2_2::<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual>::clear::<true, 8>(
            &self.state_cache,
        );
    }

    /// Converts a State into a Workq: the opposite of workq_to_cached_state.
    /// L >= mutex
    /// Copies insts in state s to the work queue q.
    pub unsafe fn state_to_workq(&self, s: Ptr<DFAState>, q: Ptr<DFAWorkq>) {
        q.clear();
        let mut i: i32 = 0;
        while i < s.ninst {
            if *s.inst.offset(i as isize) == -1 {
                q.mark();
            } else if *s.inst.offset(i as isize) == -2 {
                // Nothing after this is an instruction!
                break;
            } else {
                // Explore from the head of the list.
                self.add_to_queue(q, *s.inst.offset(i as isize), s.flag & Self::FLAG_EMPTY_MASK);
            }
            i += 1;
        }
    }

    /// Adds the instruction id to the Workq, following empty arrows
    /// according to flag.
    /// L >= mutex
    /// Adds ip to the work queue, following empty arrows according to flag.
    pub unsafe fn add_to_queue(&self, q: Ptr<DFAWorkq>, mut id: i32, flag: u32) {
        // Use stack to hold our stack of instructions yet to process.
        // It was preallocated as follows:
        //   one entry per Capture;
        //   one entry per empty_width; and
        //   one entry per Nop.
        // This reflects the maximum number of stack pushes that each can
        // perform. (Each instruction can be processed at most once.)
        // When using marks, we also added nmark == prog->size().
        // (Otherwise, nmark == 0.)
        let stk = self.stack.data();
        let mut nstk: i32 = 0;
        let v = nstk;
        nstk = v.wrapping_add(1);
        *stk.offset(v as isize).m() = id;
        'outer: while nstk > 0 {
            nstk = nstk.wrapping_sub(1);
            id = *stk.offset(nstk as isize);
            'loop_: loop {
                if id == -1 {
                    q.mark();
                    continue 'outer;
                }
                if id == 0 {
                    continue 'outer;
                }
                // If ip is already on the queue, nothing to do.
                // Otherwise add it.  We don't actually keep all the
                // ones that get added, but adding all of them here
                // increases the likelihood of q->contains(id),
                // reducing the amount of duplicated work.
                if q.contains(id) {
                    continue 'outer;
                }
                q.insert_new(id);
                // Process instruction.
                let ip = self.prog.inst(id);
                match ip.opcode() {
                    // just save these on the queue
                    InstOp::InstByteRange | InstOp::InstMatch => 'switch: {
                        if ip.last() != 0 {
                            break 'switch;
                        }
                        id = id.wrapping_add(1);
                        continue 'loop_;
                    }
                    // DFA treats captures as no-ops.
                    InstOp::InstCapture | InstOp::InstNop => {
                        if ip.last() == 0 {
                            let v_2 = nstk;
                            nstk = v_2.wrapping_add(1);
                            *stk.offset(v_2 as isize).m() = id.wrapping_add(1);
                        }
                        // If this instruction is the [00-FF]* loop at the beginning of
                        // a leftmost-longest unanchored search, separate with a Mark so
                        // that future threads (which will start farther to the right in
                        // the input string) are lower priority than current threads.
                        if matches!(ip.opcode(), InstOp::InstNop)
                            && q.maxmark() > 0
                            && id == self.prog.start_unanchored()
                            && id != self.prog.start()
                        {
                            let v_2 = nstk;
                            nstk = v_2.wrapping_add(1);
                            *stk.offset(v_2 as isize).m() = -1;
                        }
                        id = ip.out();
                        continue;
                    }
                    InstOp::InstAltMatch => {
                        id = id.wrapping_add(1);
                        continue;
                    }
                    InstOp::InstEmptyWidth => 'switch: {
                        if ip.last() == 0 {
                            let v_2 = nstk;
                            nstk = v_2.wrapping_add(1);
                            *stk.offset(v_2 as isize).m() = id.wrapping_add(1);
                        }
                        // Continue on if we have all the right flag bits.
                        if (ip.empty() & !flag) != 0 {
                            break 'switch;
                        }
                        id = ip.out();
                        continue 'loop_;
                    }
                    _ => {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            878,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<19>(Ptr::new(rt::literal(b"unhandled opcode: \0")))
                                .shl_value_inst_op(Ptr::to(&mut ip.opcode())),
                        );
                    }
                }
                break;
            }
        }
    }

    // Running of work queues.  In the work queue, order matters:
    // the queue is sorted in priority order.  If instruction i comes before j,
    // then the instructions that i produces during the run must come before
    // the ones that j produces.  In order to keep this invariant, all the
    // work queue runners have to take an old queue to process and then
    // also a new queue to fill in.  It's not acceptable to add to the end of
    // an existing queue, because new instructions will not end up in the
    // correct position.

    /// Runs a Workq on a set of empty-string flags, producing a new Workq in nq.
    /// L >= mutex
    /// Runs the work queue, processing the empty strings indicated by flag.
    /// For example, flag == EMPTY_BEGIN_LINE|EMPTY_END_LINE means to match
    /// both ^ and $.  It is important that callers pass all flags at once:
    /// processing both ^ and $ is not the same as first processing only ^
    /// and then processing only $.  Doing the two-step sequence won't match
    /// ^$^$^$ but processing ^ and $ simultaneously will (and is the behavior
    /// exhibited by existing implementations).
    pub unsafe fn run_workq_on_empty_string(&self, oldq: Ptr<DFAWorkq>, newq: Ptr<DFAWorkq>, flag: u32) {
        newq.clear();
        let mut i = oldq.begin();
        while i != oldq.end() {
            if oldq.is_mark(*i) {
                self.add_to_queue(newq, -1, flag);
            } else {
                self.add_to_queue(newq, *i, flag);
            }
            i = i.add(1);
        }
    }

    /// Runs a Workq on a given byte followed by a set of empty-string flags,
    /// producing a new Workq in nq.  If a match instruction is encountered,
    /// sets *ismatch to true.
    /// L >= mutex
    /// Runs the work queue, processing the single byte c followed by any empty
    /// strings indicated by flag.  For example, c == 'a' and flag == EMPTY_END_LINE,
    /// means to match c$.  Sets the bool *ismatch to true if the end of the
    /// regular expression program has been reached (the regexp has matched).
    pub unsafe fn run_workq_on_byte(
        &self,
        oldq: Ptr<DFAWorkq>,
        newq: Ptr<DFAWorkq>,
        c: i32,
        flag: u32,
        ismatch: Ptr<bool>,
    ) {
        // mutex.assert_held();

        newq.clear();
        let mut i = oldq.begin();
        while i != oldq.end() {
            'next: {
                if oldq.is_mark(*i) {
                    if *ismatch {
                        return;
                    }
                    newq.mark();
                    break 'next;
                }
                let id = *i;
                let mut ip = self.prog.inst(id);
                match ip.opcode() {
                    // never succeeds
                    // already followed
                    // already followed
                    // already followed
                    // already followed
                    InstOp::InstFail
                    | InstOp::InstCapture
                    | InstOp::InstNop
                    | InstOp::InstAltMatch
                    | InstOp::InstEmptyWidth => {}
                    // can follow if c is in range
                    InstOp::InstByteRange => 'switch: {
                        if !ip.matches(c) {
                            break 'switch;
                        }
                        self.add_to_queue(newq, ip.out(), flag);
                        if ip.hint() != 0 {
                            // We have a hint, but we must cancel out the
                            // increment that will occur after the break.
                            i = i.offset(ip.hint().wrapping_sub(1) as isize);
                        } else {
                            // We have no hint, so we must find the end
                            // of the current list and then skip to it.
                            let ip0 = ip;
                            while ip.last() == 0 {
                                ip = ip.add(1);
                            }
                            i = i.offset(rt::ptr_diff(ip, ip0));
                        }
                    }
                    InstOp::InstMatch => 'switch: {
                        if self.prog.anchor_end()
                            && c != Self::BYTE_END_TEXT as i32
                            && !matches!(self.kind, ProgMatchKind::ManyMatch)
                        {
                            break 'switch;
                        }
                        *ismatch.m() = true;
                        if matches!(self.kind, ProgMatchKind::FirstMatch) {
                            // Can stop processing work queue since we found a match.
                            return;
                        }
                    }
                    _ => {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            967,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<19>(Ptr::new(rt::literal(b"unhandled opcode: \0")))
                                .shl_value_inst_op(Ptr::to(&mut ip.opcode())),
                        );
                    }
                }
            }
            i = i.add(1);
        }
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            fprintf_with_5_args::<string, _, _, string, _, _, _, _, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate655355_1048584::new(c"%s on %d[%#x] -> %s [%d]\n".p())),
                {
                    Self::dump_workq(t.p(), oldq);
                    t.live()
                },
                c.p(),
                flag.p(),
                {
                    Self::dump_workq(t_2.p(), newq);
                    t_2.live()
                },
                ismatch,
            );
        }
    }

    /// Runs a State on a given byte, returning the next state.
    /// cache_mutex.r <= L < mutex
    /// Processes input byte c in state, returning new state.
    /// Caller does not hold mutex.
    pub unsafe fn run_state_on_byte_unlocked(&self, state: Ptr<DFAState>, c: i32) -> Ptr<DFAState> {
        // Keep only one run_state_on_byte going
        // even if the DFA is being run by multiple threads.
        rt::object!(l = MutexLock::construct(self.mutex.p()));
        self.run_state_on_byte(state, c)
    }

    /// L >= mutex
    /// Processes input byte c in state, returning new state.
    pub unsafe fn run_state_on_byte(&self, state: Ptr<DFAState>, c: i32) -> Ptr<DFAState> {
        // mutex.assert_held();

        if state <= specialstatemax!() {
            if state == fullmatchstate!() {
                // It is convenient for routines like possible_match_range
                // if we implement run_state_on_byte for FullMatchState:
                // once you get into this state you never get out,
                // so it's pretty easy.
                return fullmatchstate!();
            }
            if state == deadstate!() {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                        1035,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<28>(Ptr::new(rt::literal(b"DeadState in RunStateOnByte\0"))),
                    );
                }
                return Ptr::null();
            }
            if state.is_null() {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                        1039,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<29>(Ptr::new(rt::literal(b"NULL state in RunStateOnByte\0"))),
                    );
                }
                return Ptr::null();
            }
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                    1042,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<43>(Ptr::new(rt::literal(b"Unexpected special state in RunStateOnByte\0"))),
                );
            }
            return Ptr::null();
        }
        // If someone else already computed this, return it.
        let mut ns = state
            .next
            .p()
            .cast::<AtomicPtr<Ptr<DFAState>>>()
            .offset(self.byte_map(c) as isize)
            .load(MEMORY_ORDER_RELAXED);
        if !ns.is_null() {
            return ns;
        }
        // Convert state into Workq.
        self.state_to_workq(state, self.q0);
        // Flags marking the kinds of empty-width things (^ $ etc)
        // around this byte.  Before the byte we have the flags recorded
        // in the State structure itself.  After the byte we have
        // nothing yet (but that will change: read on).
        let needflag = state.flag >> Self::FLAG_NEED_SHIFT;
        let mut beforeflag = state.flag & Self::FLAG_EMPTY_MASK;
        let oldbeforeflag = beforeflag;
        let mut afterflag: u32 = 0;
        if c == b'\n' as i32 {
            // Insert implicit $ and ^ around \n
            beforeflag |= EMPTY_END_LINE;
            afterflag |= EMPTY_BEGIN_LINE;
        }
        if c == Self::BYTE_END_TEXT as i32 {
            // Insert implicit $ and \z before the fake "end text" byte.
            beforeflag |= EMPTY_END_LINE | EMPTY_END_TEXT;
        }
        // The state flag FLAG_LAST_WORD says whether the last
        // byte processed was a word character.  Use that info to
        // insert empty-width (non-)word boundaries.
        let islastword = (state.flag & Self::FLAG_LAST_WORD) != 0;
        let isword = c != Self::BYTE_END_TEXT as i32 && Prog::is_word_char(c as u8);
        if isword == islastword {
            beforeflag |= EMPTY_NON_WORD_BOUNDARY;
        } else {
            beforeflag |= EMPTY_WORD_BOUNDARY;
        }
        // Okay, finally ready to run.
        // Only useful to rerun on empty string if there are new, useful flags.
        if (beforeflag & !oldbeforeflag & needflag) != 0 {
            self.run_workq_on_empty_string(self.q0, self.q1, beforeflag);
            swap_mut(self.q0.p(), self.q1.p());
        }
        let mut ismatch = false;
        self.run_workq_on_byte(self.q0, self.q1, c, afterflag, ismatch.p());
        swap_mut(self.q0.p(), self.q1.p());
        // Save afterflag along with ismatch and isword in new state.
        let mut flag = afterflag;
        if ismatch {
            flag |= Self::FLAG_MATCH;
        }
        if isword {
            flag |= Self::FLAG_LAST_WORD;
        }
        if ismatch && matches!(self.kind, ProgMatchKind::ManyMatch) {
            ns = self.workq_to_cached_state(self.q0, self.q1, flag);
        } else {
            ns = self.workq_to_cached_state(self.q0, Ptr::null(), flag);
        }
        // Flush ns before linking to it.
        // Write barrier before updating state->next so that the
        // main search loop can proceed without any locking, for speed.
        // (Otherwise it would need one mutex operation per input byte.)
        state
            .next
            .p()
            .cast::<AtomicPtr<Ptr<DFAState>>>()
            .offset(self.byte_map(c) as isize)
            .store(ns, MEMORY_ORDER_RELEASE);
        ns
    }
}

//
// DFA cache reset.

// Reader-writer lock helper.
//
// The DFA uses a reader-writer mutex to protect the state graph itself.
// Traversing the state graph requires holding the mutex for reading,
// and discarding the state graph and starting over requires holding the
// lock for writing.  If a search needs to expand the graph but is out
// of memory, it will need to drop its read lock and then acquire the
// write lock.  Since it cannot then atomically downgrade from write lock
// to read lock, it runs the rest of the search holding the write lock.
// (This probably helps avoid repeated contention, but really the decision
// is forced by the Mutex interface.)  It's a bit complicated to keep
// track of whether the lock is held for reading or writing and thread
// that through the search, so instead we encapsulate it in the RWLocker
// and pass that around.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RWLocker {
    pub mu: Ptr<Mutex>,
    pub writing: bool,
}

impl rt::Destroy for RWLocker {
    #[inline(always)]
    unsafe fn destroy(this: *mut RWLocker) { RWLocker::destroy(&*this) }
}

impl RWLocker {
    pub unsafe fn construct(&self, mu: Ptr<Mutex>) {
        self.m().mu = mu;
        self.m().writing = false;
        lock_shared(self.mu.raw());
    }

    /// If the lock is only held for reading right now,
    /// drop the read lock and re-acquire for writing.
    /// Subsequent calls to lock_for_writing are no-ops.
    /// Notice that the lock is *released* temporarily.
    /// This function is marked as ABSL_NO_THREAD_SAFETY_ANALYSIS because
    /// the annotations don't support lock upgrade.
    pub unsafe fn lock_for_writing(&self) {
        if !self.writing {
            unlock_shared(self.mu.raw());
            lock(self.mu.raw());
            self.m().writing = true;
        }
    }

    pub unsafe fn destroy(&self) {
        if !self.writing {
            unlock_shared(self.mu.raw());
        } else {
            unlock(self.mu.raw());
        }
    }
}

impl DFA {
    // When the DFA's State cache fills, we discard all the states in the
    // cache and start over.  Many threads can be using and adding to the
    // cache at the same time, so we synchronize using the cache_mutex
    // to keep from stepping on other threads.  Specifically, all the
    // threads using the current cache hold cache_mutex for reading.
    // When a thread decides to flush the cache, it drops cache_mutex
    // and then re-acquires it for writing.  That ensures there are no
    // other threads accessing the cache anymore.  The rest of the search
    // runs holding cache_mutex for writing, avoiding any contention
    // with or cache pollution caused by other threads.

    /// Resets the DFA State cache, flushing all saved State* information.
    /// Releases and reacquires cache_mutex via cache_lock, so any
    /// State* existing before the call are not valid after the call.
    /// Use a StateSaver to preserve important states across the call.
    /// cache_mutex.r <= L < mutex
    /// After: cache_mutex.w <= L < mutex
    pub unsafe fn reset_cache(&self, cache_lock: Ptr<RWLocker>) {
        // Re-acquire the cache_mutex for writing (exclusive use).
        cache_lock.lock_for_writing();
        rt::known(get_dfa_state_cache_reset_hook())(
            Ptr::to(&mut DFAStateCacheReset {
                state_budget: self.state_budget,
                state_cache_size: raw_hash_set_2_2::<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual>::size(
                    &self.state_cache,
                ),
            })
            .raw(),
        );
        // Clear the cache, reset the memory budget.
        for i in 0..Self::MAX_START as i32 {
            self.start.p().cast::<StartInfo>().offset(i as isize).start.store(Ptr::null(), MEMORY_ORDER_RELAXED);
        }
        self.clear_cache();
        self.m().mem_budget = self.state_budget;
    }
}

// Typically, a couple States do need to be preserved across a cache
// reset, like the State at the current point in the search.
// The StateSaver class helps keep States across cache resets.
// It makes a copy of the state's guts outside the cache (before the reset)
// and then can be asked, after the reset, to recreate the State
// in the new cache.  For example, in a DFA method ("this" is a DFA):
//
//   StateSaver saver(this, s);
//   reset_cache(cache_lock);
//   s = saver.restore();
//
// The saver should always have room in the cache to re-create the state,
// because resetting the cache locks out all other threads, and the cache
// is known to have room for at least a couple states (otherwise the DFA
// constructor fails).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateSaver {
    /// the DFA to use
    pub dfa: Ptr<DFA>,
    /// saved info from State
    pub inst: Ptr<i32>,
    pub ninst: i32,
    pub flag: u32,
    /// whether original state was special
    pub is_special: bool,
    /// if is_special, the original state
    pub special: Ptr<DFAState>,
}

impl rt::Destroy for StateSaver {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateSaver) { StateSaver::destroy(&*this) }
}

impl StateSaver {
    pub unsafe fn construct(&self, dfa: Ptr<DFA>, state: Ptr<DFAState>) {
        self.m().dfa = dfa;
        if state <= specialstatemax!() {
            self.m().inst = Ptr::null();
            self.m().ninst = 0;
            self.m().flag = 0;
            self.m().is_special = true;
            self.m().special = state;
            return;
        }
        self.m().is_special = false;
        self.m().special = Ptr::null();
        self.m().flag = state.flag;
        self.m().ninst = state.ninst;
        self.m().inst = rt::operator_new_array(rt::array_size::<i32>(self.ninst as usize, 0)).cast();
        rt::memmove(
            self.inst.cast::<rt::c_void>(),
            state.inst.cast::<rt::c_void>(),
            (self.ninst as usize).wrapping_mul(size_of::<i32>()),
        );
    }

    pub unsafe fn destroy(&self) {
        if !self.is_special {
            if !self.inst.is_null() {
                rt::operator_delete_array(self.inst.cast::<rt::c_void>());
            }
        }
    }

    /// Recreates and returns a state equivalent to the
    /// original state passed to the constructor.
    /// Returns NULL if the cache has filled, but
    /// since the DFA guarantees to have room in the cache
    /// for a couple states, should never return NULL
    /// if used right after reset_cache.
    pub unsafe fn restore(&self) -> Ptr<DFAState> {
        if self.is_special {
            return self.special;
        }
        rt::object!(l = MutexLock::construct(self.dfa.mutex.p()));
        let s = self.dfa.cached_state(self.inst, self.ninst, self.flag);
        if s.is_null() {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                1273,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<36>(Ptr::new(rt::literal(b"StateSaver failed to restore state.\0"))),
            );
        }
        s
    }
}

impl DFA {
    //
    //
    // DFA execution.
    //
    // The basic search loop is easy: start in a state s and then for each
    // byte c in the input, s = s->next[c].
    //
    // This simple description omits a few efficiency-driven complications.
    //
    // First, the State graph is constructed incrementally: it is possible
    // that s->next[c] is null, indicating that that state has not been
    // fully explored.  In this case, run_state_on_byte must be invoked to
    // determine the next state, which is cached in s->next[c] to save
    // future effort.  An alternative reason for s->next[c] to be null is
    // that the DFA has reached a so-called "dead state", in which any match
    // is no longer possible.  In this case run_state_on_byte will return NULL
    // and the processing of the string can stop early.
    //
    // Second, a 256-element pointer array for s->next makes each State
    // quite large (2kB on 64-bit machines).  Instead, dfa->bytemap[]
    // maps from bytes to "byte classes" and then next only needs to have
    // as many pointers as there are byte classes.  A byte class is simply a
    // range of bytes that the regexp never distinguishes between.
    // A regexp looking for a[abc] would have four byte ranges -- 0 to 'a'-1,
    // 'a', 'b' to 'c', and 'c' to 0xFF.  The bytemap slows us a little bit
    // but in exchange we typically cut the size of a State (and thus our
    // memory footprint) by about 5-10x.  The comments still refer to
    // s->next[c] for simplicity, but code should refer to s->next[bytemap[c]].
    //
    // Third, it is common for a DFA for an unanchored match to begin in a
    // state in which only one particular byte value can take the DFA to a
    // different state.  That is, s->next[c] != s for only one c.  In this
    // situation, the DFA can do better than executing the simple loop.
    // Instead, it can call memchr to search very quickly for the byte c.
    // Whether the start state has this property is determined during a
    // pre-compilation pass and the "can_prefix_accel" argument is set.
    //
    // Fourth, the desired behavior is to search for the leftmost-best match
    // (approximately, the same one that Perl would find), which is not
    // necessarily the match ending earliest in the string.  Each time a
    // match is found, it must be noted, but the DFA must continue on in
    // hope of finding a higher-priority match.  In some cases, the caller only
    // cares whether there is any match at all, not which one is found.
    // The "want_earliest_match" flag causes the search to stop at the first
    // match found.
    //
    // Fifth, one algorithm that uses the DFA needs it to run over the
    // input string backward, beginning at the end and ending at the beginning.
    // Passing false for the "run_forward" flag causes the DFA to run backward.
    //
    // The checks for these last three cases, which in a naive implementation
    // would be performed once per input byte, slow the general loop enough
    // to merit specialized versions of the search loop for each of the
    // eight possible settings of the three booleans.  Rather than write
    // eight different functions, we write one general implementation and then
    // inline it to create the specialized ones.
    //
    // Note that matches are delayed by one byte, to make it easier to
    // accomodate match conditions depending on the next input byte (like $ and \b).
    // When s->next[c]->IsMatch(), it means that there is a match ending just
    // *before* byte c.

    /// The generic search loop, inlined to create specialized versions.
    /// cache_mutex.r <= L < mutex
    /// Might unlock and relock cache_mutex via params->cache_lock.
    /// The generic search loop.  Searches text for a match, returning
    /// the pointer to the end of the chosen match, or NULL if no match.
    /// The bools are equal to the same-named variables in params, but
    /// making them function arguments lets the inliner specialize
    /// this function to each combination (see two paragraphs above).
    #[inline]
    pub unsafe fn inlined_search_loop_no_can_prefix_accel_no_want_earliest_match_no_run_forward(
        &self,
        params: Ptr<SearchParams>,
    ) -> bool {
        let mut start = params.start;
        let bp = byte_ptr(params.text.data().cast()); // start of text
        let mut p = bp; // text scanning point
        let mut ep = byte_ptr(params.text.data().add(params.text.size()).cast()); // end of text
        let mut resetp: Ptr<u8> = Ptr::null(); // p at last cache reset
        swap_mut(p.p(), ep.p());
        let bytemap = self.prog.bytemap();
        let mut lastmatch: Ptr<u8> = Ptr::null(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@stx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @stx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        while p != ep {
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"@%d: %s\n".p())),
                    Ptr::to(&mut rt::ptr_diff(p, bp)),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            p = p.sub(1);
            let c = *p as i32;
            // Note that multiple threads might be consulting
            // s->next[bytemap[c]] simultaneously.
            // run_state_on_byte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call run_state_on_byte_unlocked).
            // run_state_on_byte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not byte_map() here, because
            // c is known to be an actual byte and not BYTE_END_TEXT.

            let mut ns = s
                .next
                .p()
                .cast::<AtomicPtr<Ptr<DFAState>>>()
                .offset(*bytemap.offset(c as isize) as isize)
                .load(MEMORY_ORDER_ACQUIRE);
            if ns.is_null() {
                ns = self.run_state_on_byte_unlocked(s, c);
                if ns.is_null() {
                    // After we reset the cache, we hold cache_mutex exclusively,
                    // so if resetp != NULL, it means we filled the DFA state
                    // cache with this search alone (without any other threads).
                    // Benchmarks show that doing a state computation on every
                    // byte runs at about 0.2 MB/s, while the NFA (nfa.cc) can do the
                    // same at about 2 MB/s.  Unless we're processing an average
                    // of 10 bytes per state computation, fail so that RE2 can
                    // fall back to the NFA.  However, RE2::Set cannot fall back,
                    // so we just have to keep on keeping on in that case.
                    if *DFA_SHOULD_BAIL_WHEN_SLOW.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_2_2::<
                                FlatHashSetPolicy<Ptr<DFAState>>,
                                StateHash,
                                StateEqual,
                            >::size(&self.state_cache))
                        && !matches!(self.kind, ProgMatchKind::ManyMatch)
                    {
                        params.m().failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::object!(save_start = StateSaver::construct(self.p(), start));
                    rt::object!(save_s = StateSaver::construct(self.p(), s));
                    // Discard all the States in the cache.
                    self.reset_cache(params.cache_lock);
                    // Restore start and s so we can continue.
                    start = save_start.restore();
                    if start.is_null()
                        || ({
                            s = save_s.restore();
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        params.m().failed = true;
                        return false;
                    }
                    ns = self.run_state_on_byte_unlocked(s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<47>(Ptr::new(rt::literal(
                                b"RunStateOnByteUnlocked failed after ResetCache\0",
                            ))));
                        }
                        params.m().failed = true;
                        return false;
                    }
                }
            }
            if ns <= specialstatemax!() {
                if ns == deadstate!() {
                    params.m().ep = lastmatch.cast();
                    return matched;
                }
                // FullMatchState
                params.m().ep = ep.cast();
                return true;
            }
            s = ns;
            if s.is_match() {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.add(1);
                if EXTRA_DEBUG {
                    rt::temp!(t, string);
                    fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                        *stderr.p(),
                        Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"match @%d! [%s]\n".p())),
                        Ptr::to(&mut rt::ptr_diff(lastmatch, bp)),
                        {
                            Self::dump_state(t.p(), s);
                            t.live()
                        },
                    );
                }
                if !params.matches.is_null() {
                    let mut i = s.ninst.wrapping_sub(1);
                    while i >= 0 {
                        let id = *s.inst.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        params.matches.insert(id);
                        i -= 1;
                    }
                }
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@etx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        let lastbyte: i32 = if begin_ptr(params.text) == begin_ptr(params.context) {
            Self::BYTE_END_TEXT as i32
        } else {
            *begin_ptr(params.text).offset(-1) as i32 & 0xFF
        };
        let mut ns = s
            .next
            .p()
            .cast::<AtomicPtr<Ptr<DFAState>>>()
            .offset(self.byte_map(lastbyte) as isize)
            .load(MEMORY_ORDER_ACQUIRE);
        if ns.is_null() {
            ns = self.run_state_on_byte_unlocked(s, lastbyte);
            if ns.is_null() {
                rt::object!(save_s = StateSaver::construct(self.p(), s));
                self.reset_cache(params.cache_lock);
                s = save_s.restore();
                if s.is_null() {
                    params.m().failed = true;
                    return false;
                }
                ns = self.run_state_on_byte_unlocked(s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<42>(Ptr::new(rt::literal(b"RunStateOnByteUnlocked failed after Reset\0"))),
                        );
                    }
                    params.m().failed = true;
                    return false;
                }
            }
        }
        if ns <= specialstatemax!() {
            if ns == deadstate!() {
                params.m().ep = lastmatch.cast();
                return matched;
            }
            // FullMatchState
            params.m().ep = ep.cast();
            return true;
        }
        s = ns;
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @etx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        params.m().ep = lastmatch.cast();
        matched
    }

    #[inline]
    pub unsafe fn inlined_search_loop_no_can_prefix_accel_no_want_earliest_match_run_forward(
        &self,
        params: Ptr<SearchParams>,
    ) -> bool {
        let mut start = params.start;
        let bp = byte_ptr(params.text.data().cast()); // start of text
        let mut p = bp; // text scanning point
        let ep = byte_ptr(params.text.data().add(params.text.size()).cast()); // end of text
        let mut resetp: Ptr<u8> = Ptr::null(); // p at last cache reset
        let bytemap = self.prog.bytemap();
        let mut lastmatch: Ptr<u8> = Ptr::null(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@stx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @stx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        while p != ep {
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"@%d: %s\n".p())),
                    Ptr::to(&mut rt::ptr_diff(p, bp)),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            let v = p;
            p = v.add(1);
            let c = *v as i32;
            // Note that multiple threads might be consulting
            // s->next[bytemap[c]] simultaneously.
            // run_state_on_byte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call run_state_on_byte_unlocked).
            // run_state_on_byte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not byte_map() here, because
            // c is known to be an actual byte and not BYTE_END_TEXT.

            let mut ns = s
                .next
                .p()
                .cast::<AtomicPtr<Ptr<DFAState>>>()
                .offset(*bytemap.offset(c as isize) as isize)
                .load(MEMORY_ORDER_ACQUIRE);
            if ns.is_null() {
                ns = self.run_state_on_byte_unlocked(s, c);
                if ns.is_null() {
                    // After we reset the cache, we hold cache_mutex exclusively,
                    // so if resetp != NULL, it means we filled the DFA state
                    // cache with this search alone (without any other threads).
                    // Benchmarks show that doing a state computation on every
                    // byte runs at about 0.2 MB/s, while the NFA (nfa.cc) can do the
                    // same at about 2 MB/s.  Unless we're processing an average
                    // of 10 bytes per state computation, fail so that RE2 can
                    // fall back to the NFA.  However, RE2::Set cannot fall back,
                    // so we just have to keep on keeping on in that case.
                    if *DFA_SHOULD_BAIL_WHEN_SLOW.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_2_2::<
                                FlatHashSetPolicy<Ptr<DFAState>>,
                                StateHash,
                                StateEqual,
                            >::size(&self.state_cache))
                        && !matches!(self.kind, ProgMatchKind::ManyMatch)
                    {
                        params.m().failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::object!(save_start = StateSaver::construct(self.p(), start));
                    rt::object!(save_s = StateSaver::construct(self.p(), s));
                    // Discard all the States in the cache.
                    self.reset_cache(params.cache_lock);
                    // Restore start and s so we can continue.
                    start = save_start.restore();
                    if start.is_null()
                        || ({
                            s = save_s.restore();
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        params.m().failed = true;
                        return false;
                    }
                    ns = self.run_state_on_byte_unlocked(s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<47>(Ptr::new(rt::literal(
                                b"RunStateOnByteUnlocked failed after ResetCache\0",
                            ))));
                        }
                        params.m().failed = true;
                        return false;
                    }
                }
            }
            if ns <= specialstatemax!() {
                if ns == deadstate!() {
                    params.m().ep = lastmatch.cast();
                    return matched;
                }
                // FullMatchState
                params.m().ep = ep.cast();
                return true;
            }
            s = ns;
            if s.is_match() {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.sub(1);
                if EXTRA_DEBUG {
                    rt::temp!(t, string);
                    fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                        *stderr.p(),
                        Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"match @%d! [%s]\n".p())),
                        Ptr::to(&mut rt::ptr_diff(lastmatch, bp)),
                        {
                            Self::dump_state(t.p(), s);
                            t.live()
                        },
                    );
                }
                if !params.matches.is_null() {
                    let mut i = s.ninst.wrapping_sub(1);
                    while i >= 0 {
                        let id = *s.inst.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        params.matches.insert(id);
                        i -= 1;
                    }
                }
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@etx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        let lastbyte: i32 = if end_ptr(params.text) == end_ptr(params.context) {
            Self::BYTE_END_TEXT as i32
        } else {
            *end_ptr(params.text).add(0) as i32 & 0xFF
        };
        let mut ns = s
            .next
            .p()
            .cast::<AtomicPtr<Ptr<DFAState>>>()
            .offset(self.byte_map(lastbyte) as isize)
            .load(MEMORY_ORDER_ACQUIRE);
        if ns.is_null() {
            ns = self.run_state_on_byte_unlocked(s, lastbyte);
            if ns.is_null() {
                rt::object!(save_s = StateSaver::construct(self.p(), s));
                self.reset_cache(params.cache_lock);
                s = save_s.restore();
                if s.is_null() {
                    params.m().failed = true;
                    return false;
                }
                ns = self.run_state_on_byte_unlocked(s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<42>(Ptr::new(rt::literal(b"RunStateOnByteUnlocked failed after Reset\0"))),
                        );
                    }
                    params.m().failed = true;
                    return false;
                }
            }
        }
        if ns <= specialstatemax!() {
            if ns == deadstate!() {
                params.m().ep = lastmatch.cast();
                return matched;
            }
            // FullMatchState
            params.m().ep = ep.cast();
            return true;
        }
        s = ns;
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @etx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        params.m().ep = lastmatch.cast();
        matched
    }

    #[inline]
    pub unsafe fn inlined_search_loop_no_can_prefix_accel_want_earliest_match_no_run_forward(
        &self,
        params: Ptr<SearchParams>,
    ) -> bool {
        let mut start = params.start;
        let bp = byte_ptr(params.text.data().cast()); // start of text
        let mut p = bp; // text scanning point
        let mut ep = byte_ptr(params.text.data().add(params.text.size()).cast()); // end of text
        let mut resetp: Ptr<u8> = Ptr::null(); // p at last cache reset
        swap_mut(p.p(), ep.p());
        let bytemap = self.prog.bytemap();
        let mut lastmatch: Ptr<u8> = Ptr::null(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@stx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @stx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
            params.m().ep = lastmatch.cast();
            return true;
        }
        while p != ep {
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"@%d: %s\n".p())),
                    Ptr::to(&mut rt::ptr_diff(p, bp)),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            p = p.sub(1);
            let c = *p as i32;
            // Note that multiple threads might be consulting
            // s->next[bytemap[c]] simultaneously.
            // run_state_on_byte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call run_state_on_byte_unlocked).
            // run_state_on_byte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not byte_map() here, because
            // c is known to be an actual byte and not BYTE_END_TEXT.

            let mut ns = s
                .next
                .p()
                .cast::<AtomicPtr<Ptr<DFAState>>>()
                .offset(*bytemap.offset(c as isize) as isize)
                .load(MEMORY_ORDER_ACQUIRE);
            if ns.is_null() {
                ns = self.run_state_on_byte_unlocked(s, c);
                if ns.is_null() {
                    // After we reset the cache, we hold cache_mutex exclusively,
                    // so if resetp != NULL, it means we filled the DFA state
                    // cache with this search alone (without any other threads).
                    // Benchmarks show that doing a state computation on every
                    // byte runs at about 0.2 MB/s, while the NFA (nfa.cc) can do the
                    // same at about 2 MB/s.  Unless we're processing an average
                    // of 10 bytes per state computation, fail so that RE2 can
                    // fall back to the NFA.  However, RE2::Set cannot fall back,
                    // so we just have to keep on keeping on in that case.
                    if *DFA_SHOULD_BAIL_WHEN_SLOW.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_2_2::<
                                FlatHashSetPolicy<Ptr<DFAState>>,
                                StateHash,
                                StateEqual,
                            >::size(&self.state_cache))
                        && !matches!(self.kind, ProgMatchKind::ManyMatch)
                    {
                        params.m().failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::object!(save_start = StateSaver::construct(self.p(), start));
                    rt::object!(save_s = StateSaver::construct(self.p(), s));
                    // Discard all the States in the cache.
                    self.reset_cache(params.cache_lock);
                    // Restore start and s so we can continue.
                    start = save_start.restore();
                    if start.is_null()
                        || ({
                            s = save_s.restore();
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        params.m().failed = true;
                        return false;
                    }
                    ns = self.run_state_on_byte_unlocked(s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<47>(Ptr::new(rt::literal(
                                b"RunStateOnByteUnlocked failed after ResetCache\0",
                            ))));
                        }
                        params.m().failed = true;
                        return false;
                    }
                }
            }
            if ns <= specialstatemax!() {
                if ns == deadstate!() {
                    params.m().ep = lastmatch.cast();
                    return matched;
                }
                // FullMatchState
                params.m().ep = ep.cast();
                return true;
            }
            s = ns;
            if s.is_match() {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.add(1);
                if EXTRA_DEBUG {
                    rt::temp!(t, string);
                    fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                        *stderr.p(),
                        Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"match @%d! [%s]\n".p())),
                        Ptr::to(&mut rt::ptr_diff(lastmatch, bp)),
                        {
                            Self::dump_state(t.p(), s);
                            t.live()
                        },
                    );
                }
                if !params.matches.is_null() {
                    let mut i = s.ninst.wrapping_sub(1);
                    while i >= 0 {
                        let id = *s.inst.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        params.matches.insert(id);
                        i -= 1;
                    }
                }
                params.m().ep = lastmatch.cast();
                return true;
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@etx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        let lastbyte: i32 = if begin_ptr(params.text) == begin_ptr(params.context) {
            Self::BYTE_END_TEXT as i32
        } else {
            *begin_ptr(params.text).offset(-1) as i32 & 0xFF
        };
        let mut ns = s
            .next
            .p()
            .cast::<AtomicPtr<Ptr<DFAState>>>()
            .offset(self.byte_map(lastbyte) as isize)
            .load(MEMORY_ORDER_ACQUIRE);
        if ns.is_null() {
            ns = self.run_state_on_byte_unlocked(s, lastbyte);
            if ns.is_null() {
                rt::object!(save_s = StateSaver::construct(self.p(), s));
                self.reset_cache(params.cache_lock);
                s = save_s.restore();
                if s.is_null() {
                    params.m().failed = true;
                    return false;
                }
                ns = self.run_state_on_byte_unlocked(s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<42>(Ptr::new(rt::literal(b"RunStateOnByteUnlocked failed after Reset\0"))),
                        );
                    }
                    params.m().failed = true;
                    return false;
                }
            }
        }
        if ns <= specialstatemax!() {
            if ns == deadstate!() {
                params.m().ep = lastmatch.cast();
                return matched;
            }
            // FullMatchState
            params.m().ep = ep.cast();
            return true;
        }
        s = ns;
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @etx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        params.m().ep = lastmatch.cast();
        matched
    }

    #[inline]
    pub unsafe fn inlined_search_loop_no_can_prefix_accel_want_earliest_match_run_forward(
        &self,
        params: Ptr<SearchParams>,
    ) -> bool {
        let mut start = params.start;
        let bp = byte_ptr(params.text.data().cast()); // start of text
        let mut p = bp; // text scanning point
        let ep = byte_ptr(params.text.data().add(params.text.size()).cast()); // end of text
        let mut resetp: Ptr<u8> = Ptr::null(); // p at last cache reset
        let bytemap = self.prog.bytemap();
        let mut lastmatch: Ptr<u8> = Ptr::null(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@stx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @stx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
            params.m().ep = lastmatch.cast();
            return true;
        }
        while p != ep {
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"@%d: %s\n".p())),
                    Ptr::to(&mut rt::ptr_diff(p, bp)),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            let v = p;
            p = v.add(1);
            let c = *v as i32;
            // Note that multiple threads might be consulting
            // s->next[bytemap[c]] simultaneously.
            // run_state_on_byte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call run_state_on_byte_unlocked).
            // run_state_on_byte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not byte_map() here, because
            // c is known to be an actual byte and not BYTE_END_TEXT.

            let mut ns = s
                .next
                .p()
                .cast::<AtomicPtr<Ptr<DFAState>>>()
                .offset(*bytemap.offset(c as isize) as isize)
                .load(MEMORY_ORDER_ACQUIRE);
            if ns.is_null() {
                ns = self.run_state_on_byte_unlocked(s, c);
                if ns.is_null() {
                    // After we reset the cache, we hold cache_mutex exclusively,
                    // so if resetp != NULL, it means we filled the DFA state
                    // cache with this search alone (without any other threads).
                    // Benchmarks show that doing a state computation on every
                    // byte runs at about 0.2 MB/s, while the NFA (nfa.cc) can do the
                    // same at about 2 MB/s.  Unless we're processing an average
                    // of 10 bytes per state computation, fail so that RE2 can
                    // fall back to the NFA.  However, RE2::Set cannot fall back,
                    // so we just have to keep on keeping on in that case.
                    if *DFA_SHOULD_BAIL_WHEN_SLOW.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_2_2::<
                                FlatHashSetPolicy<Ptr<DFAState>>,
                                StateHash,
                                StateEqual,
                            >::size(&self.state_cache))
                        && !matches!(self.kind, ProgMatchKind::ManyMatch)
                    {
                        params.m().failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::object!(save_start = StateSaver::construct(self.p(), start));
                    rt::object!(save_s = StateSaver::construct(self.p(), s));
                    // Discard all the States in the cache.
                    self.reset_cache(params.cache_lock);
                    // Restore start and s so we can continue.
                    start = save_start.restore();
                    if start.is_null()
                        || ({
                            s = save_s.restore();
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        params.m().failed = true;
                        return false;
                    }
                    ns = self.run_state_on_byte_unlocked(s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<47>(Ptr::new(rt::literal(
                                b"RunStateOnByteUnlocked failed after ResetCache\0",
                            ))));
                        }
                        params.m().failed = true;
                        return false;
                    }
                }
            }
            if ns <= specialstatemax!() {
                if ns == deadstate!() {
                    params.m().ep = lastmatch.cast();
                    return matched;
                }
                // FullMatchState
                params.m().ep = ep.cast();
                return true;
            }
            s = ns;
            if s.is_match() {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.sub(1);
                if EXTRA_DEBUG {
                    rt::temp!(t, string);
                    fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                        *stderr.p(),
                        Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"match @%d! [%s]\n".p())),
                        Ptr::to(&mut rt::ptr_diff(lastmatch, bp)),
                        {
                            Self::dump_state(t.p(), s);
                            t.live()
                        },
                    );
                }
                if !params.matches.is_null() {
                    let mut i = s.ninst.wrapping_sub(1);
                    while i >= 0 {
                        let id = *s.inst.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        params.matches.insert(id);
                        i -= 1;
                    }
                }
                params.m().ep = lastmatch.cast();
                return true;
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@etx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        let lastbyte: i32 = if end_ptr(params.text) == end_ptr(params.context) {
            Self::BYTE_END_TEXT as i32
        } else {
            *end_ptr(params.text).add(0) as i32 & 0xFF
        };
        let mut ns = s
            .next
            .p()
            .cast::<AtomicPtr<Ptr<DFAState>>>()
            .offset(self.byte_map(lastbyte) as isize)
            .load(MEMORY_ORDER_ACQUIRE);
        if ns.is_null() {
            ns = self.run_state_on_byte_unlocked(s, lastbyte);
            if ns.is_null() {
                rt::object!(save_s = StateSaver::construct(self.p(), s));
                self.reset_cache(params.cache_lock);
                s = save_s.restore();
                if s.is_null() {
                    params.m().failed = true;
                    return false;
                }
                ns = self.run_state_on_byte_unlocked(s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<42>(Ptr::new(rt::literal(b"RunStateOnByteUnlocked failed after Reset\0"))),
                        );
                    }
                    params.m().failed = true;
                    return false;
                }
            }
        }
        if ns <= specialstatemax!() {
            if ns == deadstate!() {
                params.m().ep = lastmatch.cast();
                return matched;
            }
            // FullMatchState
            params.m().ep = ep.cast();
            return true;
        }
        s = ns;
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @etx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        params.m().ep = lastmatch.cast();
        matched
    }

    #[inline]
    pub unsafe fn inlined_search_loop_can_prefix_accel_no_want_earliest_match_no_run_forward(
        &self,
        params: Ptr<SearchParams>,
    ) -> bool {
        let mut start = params.start;
        let bp = byte_ptr(params.text.data().cast()); // start of text
        let mut p = bp; // text scanning point
        let mut ep = byte_ptr(params.text.data().add(params.text.size()).cast()); // end of text
        let mut resetp: Ptr<u8> = Ptr::null(); // p at last cache reset
        swap_mut(p.p(), ep.p());
        let bytemap = self.prog.bytemap();
        let mut lastmatch: Ptr<u8> = Ptr::null(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@stx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @stx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        while p != ep {
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"@%d: %s\n".p())),
                    Ptr::to(&mut rt::ptr_diff(p, bp)),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if s == start {
                // In start state, only way out is to find the prefix,
                // so we use prefix accel (e.g. memchr) to skip ahead.
                // If not found, we can skip to the end of the string.
                p = byte_ptr(self.prog.prefix_accel(p.cast(), rt::ptr_diff(ep, p) as usize));
                if p.is_null() {
                    p = ep;
                    break;
                }
            }
            p = p.sub(1);
            let c = *p as i32;
            // Note that multiple threads might be consulting
            // s->next[bytemap[c]] simultaneously.
            // run_state_on_byte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call run_state_on_byte_unlocked).
            // run_state_on_byte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not byte_map() here, because
            // c is known to be an actual byte and not BYTE_END_TEXT.

            let mut ns = s
                .next
                .p()
                .cast::<AtomicPtr<Ptr<DFAState>>>()
                .offset(*bytemap.offset(c as isize) as isize)
                .load(MEMORY_ORDER_ACQUIRE);
            if ns.is_null() {
                ns = self.run_state_on_byte_unlocked(s, c);
                if ns.is_null() {
                    // After we reset the cache, we hold cache_mutex exclusively,
                    // so if resetp != NULL, it means we filled the DFA state
                    // cache with this search alone (without any other threads).
                    // Benchmarks show that doing a state computation on every
                    // byte runs at about 0.2 MB/s, while the NFA (nfa.cc) can do the
                    // same at about 2 MB/s.  Unless we're processing an average
                    // of 10 bytes per state computation, fail so that RE2 can
                    // fall back to the NFA.  However, RE2::Set cannot fall back,
                    // so we just have to keep on keeping on in that case.
                    if *DFA_SHOULD_BAIL_WHEN_SLOW.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_2_2::<
                                FlatHashSetPolicy<Ptr<DFAState>>,
                                StateHash,
                                StateEqual,
                            >::size(&self.state_cache))
                        && !matches!(self.kind, ProgMatchKind::ManyMatch)
                    {
                        params.m().failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::object!(save_start = StateSaver::construct(self.p(), start));
                    rt::object!(save_s = StateSaver::construct(self.p(), s));
                    // Discard all the States in the cache.
                    self.reset_cache(params.cache_lock);
                    // Restore start and s so we can continue.
                    start = save_start.restore();
                    if start.is_null()
                        || ({
                            s = save_s.restore();
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        params.m().failed = true;
                        return false;
                    }
                    ns = self.run_state_on_byte_unlocked(s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<47>(Ptr::new(rt::literal(
                                b"RunStateOnByteUnlocked failed after ResetCache\0",
                            ))));
                        }
                        params.m().failed = true;
                        return false;
                    }
                }
            }
            if ns <= specialstatemax!() {
                if ns == deadstate!() {
                    params.m().ep = lastmatch.cast();
                    return matched;
                }
                // FullMatchState
                params.m().ep = ep.cast();
                return true;
            }
            s = ns;
            if s.is_match() {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.add(1);
                if EXTRA_DEBUG {
                    rt::temp!(t, string);
                    fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                        *stderr.p(),
                        Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"match @%d! [%s]\n".p())),
                        Ptr::to(&mut rt::ptr_diff(lastmatch, bp)),
                        {
                            Self::dump_state(t.p(), s);
                            t.live()
                        },
                    );
                }
                if !params.matches.is_null() {
                    let mut i = s.ninst.wrapping_sub(1);
                    while i >= 0 {
                        let id = *s.inst.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        params.matches.insert(id);
                        i -= 1;
                    }
                }
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@etx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        let lastbyte: i32 = if begin_ptr(params.text) == begin_ptr(params.context) {
            Self::BYTE_END_TEXT as i32
        } else {
            *begin_ptr(params.text).offset(-1) as i32 & 0xFF
        };
        let mut ns = s
            .next
            .p()
            .cast::<AtomicPtr<Ptr<DFAState>>>()
            .offset(self.byte_map(lastbyte) as isize)
            .load(MEMORY_ORDER_ACQUIRE);
        if ns.is_null() {
            ns = self.run_state_on_byte_unlocked(s, lastbyte);
            if ns.is_null() {
                rt::object!(save_s = StateSaver::construct(self.p(), s));
                self.reset_cache(params.cache_lock);
                s = save_s.restore();
                if s.is_null() {
                    params.m().failed = true;
                    return false;
                }
                ns = self.run_state_on_byte_unlocked(s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<42>(Ptr::new(rt::literal(b"RunStateOnByteUnlocked failed after Reset\0"))),
                        );
                    }
                    params.m().failed = true;
                    return false;
                }
            }
        }
        if ns <= specialstatemax!() {
            if ns == deadstate!() {
                params.m().ep = lastmatch.cast();
                return matched;
            }
            // FullMatchState
            params.m().ep = ep.cast();
            return true;
        }
        s = ns;
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @etx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        params.m().ep = lastmatch.cast();
        matched
    }

    #[inline]
    pub unsafe fn inlined_search_loop_can_prefix_accel_no_want_earliest_match_run_forward(
        &self,
        params: Ptr<SearchParams>,
    ) -> bool {
        let mut start = params.start;
        let bp = byte_ptr(params.text.data().cast()); // start of text
        let mut p = bp; // text scanning point
        let ep = byte_ptr(params.text.data().add(params.text.size()).cast()); // end of text
        let mut resetp: Ptr<u8> = Ptr::null(); // p at last cache reset
        let bytemap = self.prog.bytemap();
        let mut lastmatch: Ptr<u8> = Ptr::null(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@stx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @stx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        while p != ep {
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"@%d: %s\n".p())),
                    Ptr::to(&mut rt::ptr_diff(p, bp)),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if s == start {
                // In start state, only way out is to find the prefix,
                // so we use prefix accel (e.g. memchr) to skip ahead.
                // If not found, we can skip to the end of the string.
                p = byte_ptr(self.prog.prefix_accel(p.cast(), rt::ptr_diff(ep, p) as usize));
                if p.is_null() {
                    p = ep;
                    break;
                }
            }
            let v = p;
            p = v.add(1);
            let c = *v as i32;
            // Note that multiple threads might be consulting
            // s->next[bytemap[c]] simultaneously.
            // run_state_on_byte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call run_state_on_byte_unlocked).
            // run_state_on_byte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not byte_map() here, because
            // c is known to be an actual byte and not BYTE_END_TEXT.

            let mut ns = s
                .next
                .p()
                .cast::<AtomicPtr<Ptr<DFAState>>>()
                .offset(*bytemap.offset(c as isize) as isize)
                .load(MEMORY_ORDER_ACQUIRE);
            if ns.is_null() {
                ns = self.run_state_on_byte_unlocked(s, c);
                if ns.is_null() {
                    // After we reset the cache, we hold cache_mutex exclusively,
                    // so if resetp != NULL, it means we filled the DFA state
                    // cache with this search alone (without any other threads).
                    // Benchmarks show that doing a state computation on every
                    // byte runs at about 0.2 MB/s, while the NFA (nfa.cc) can do the
                    // same at about 2 MB/s.  Unless we're processing an average
                    // of 10 bytes per state computation, fail so that RE2 can
                    // fall back to the NFA.  However, RE2::Set cannot fall back,
                    // so we just have to keep on keeping on in that case.
                    if *DFA_SHOULD_BAIL_WHEN_SLOW.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_2_2::<
                                FlatHashSetPolicy<Ptr<DFAState>>,
                                StateHash,
                                StateEqual,
                            >::size(&self.state_cache))
                        && !matches!(self.kind, ProgMatchKind::ManyMatch)
                    {
                        params.m().failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::object!(save_start = StateSaver::construct(self.p(), start));
                    rt::object!(save_s = StateSaver::construct(self.p(), s));
                    // Discard all the States in the cache.
                    self.reset_cache(params.cache_lock);
                    // Restore start and s so we can continue.
                    start = save_start.restore();
                    if start.is_null()
                        || ({
                            s = save_s.restore();
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        params.m().failed = true;
                        return false;
                    }
                    ns = self.run_state_on_byte_unlocked(s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<47>(Ptr::new(rt::literal(
                                b"RunStateOnByteUnlocked failed after ResetCache\0",
                            ))));
                        }
                        params.m().failed = true;
                        return false;
                    }
                }
            }
            if ns <= specialstatemax!() {
                if ns == deadstate!() {
                    params.m().ep = lastmatch.cast();
                    return matched;
                }
                // FullMatchState
                params.m().ep = ep.cast();
                return true;
            }
            s = ns;
            if s.is_match() {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.sub(1);
                if EXTRA_DEBUG {
                    rt::temp!(t, string);
                    fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                        *stderr.p(),
                        Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"match @%d! [%s]\n".p())),
                        Ptr::to(&mut rt::ptr_diff(lastmatch, bp)),
                        {
                            Self::dump_state(t.p(), s);
                            t.live()
                        },
                    );
                }
                if !params.matches.is_null() {
                    let mut i = s.ninst.wrapping_sub(1);
                    while i >= 0 {
                        let id = *s.inst.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        params.matches.insert(id);
                        i -= 1;
                    }
                }
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@etx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        let lastbyte: i32 = if end_ptr(params.text) == end_ptr(params.context) {
            Self::BYTE_END_TEXT as i32
        } else {
            *end_ptr(params.text).add(0) as i32 & 0xFF
        };
        let mut ns = s
            .next
            .p()
            .cast::<AtomicPtr<Ptr<DFAState>>>()
            .offset(self.byte_map(lastbyte) as isize)
            .load(MEMORY_ORDER_ACQUIRE);
        if ns.is_null() {
            ns = self.run_state_on_byte_unlocked(s, lastbyte);
            if ns.is_null() {
                rt::object!(save_s = StateSaver::construct(self.p(), s));
                self.reset_cache(params.cache_lock);
                s = save_s.restore();
                if s.is_null() {
                    params.m().failed = true;
                    return false;
                }
                ns = self.run_state_on_byte_unlocked(s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<42>(Ptr::new(rt::literal(b"RunStateOnByteUnlocked failed after Reset\0"))),
                        );
                    }
                    params.m().failed = true;
                    return false;
                }
            }
        }
        if ns <= specialstatemax!() {
            if ns == deadstate!() {
                params.m().ep = lastmatch.cast();
                return matched;
            }
            // FullMatchState
            params.m().ep = ep.cast();
            return true;
        }
        s = ns;
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @etx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        params.m().ep = lastmatch.cast();
        matched
    }

    #[inline]
    pub unsafe fn inlined_search_loop_can_prefix_accel_want_earliest_match_no_run_forward(
        &self,
        params: Ptr<SearchParams>,
    ) -> bool {
        let mut start = params.start;
        let bp = byte_ptr(params.text.data().cast()); // start of text
        let mut p = bp; // text scanning point
        let mut ep = byte_ptr(params.text.data().add(params.text.size()).cast()); // end of text
        let mut resetp: Ptr<u8> = Ptr::null(); // p at last cache reset
        swap_mut(p.p(), ep.p());
        let bytemap = self.prog.bytemap();
        let mut lastmatch: Ptr<u8> = Ptr::null(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@stx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @stx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
            params.m().ep = lastmatch.cast();
            return true;
        }
        while p != ep {
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"@%d: %s\n".p())),
                    Ptr::to(&mut rt::ptr_diff(p, bp)),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if s == start {
                // In start state, only way out is to find the prefix,
                // so we use prefix accel (e.g. memchr) to skip ahead.
                // If not found, we can skip to the end of the string.
                p = byte_ptr(self.prog.prefix_accel(p.cast(), rt::ptr_diff(ep, p) as usize));
                if p.is_null() {
                    p = ep;
                    break;
                }
            }
            p = p.sub(1);
            let c = *p as i32;
            // Note that multiple threads might be consulting
            // s->next[bytemap[c]] simultaneously.
            // run_state_on_byte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call run_state_on_byte_unlocked).
            // run_state_on_byte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not byte_map() here, because
            // c is known to be an actual byte and not BYTE_END_TEXT.

            let mut ns = s
                .next
                .p()
                .cast::<AtomicPtr<Ptr<DFAState>>>()
                .offset(*bytemap.offset(c as isize) as isize)
                .load(MEMORY_ORDER_ACQUIRE);
            if ns.is_null() {
                ns = self.run_state_on_byte_unlocked(s, c);
                if ns.is_null() {
                    // After we reset the cache, we hold cache_mutex exclusively,
                    // so if resetp != NULL, it means we filled the DFA state
                    // cache with this search alone (without any other threads).
                    // Benchmarks show that doing a state computation on every
                    // byte runs at about 0.2 MB/s, while the NFA (nfa.cc) can do the
                    // same at about 2 MB/s.  Unless we're processing an average
                    // of 10 bytes per state computation, fail so that RE2 can
                    // fall back to the NFA.  However, RE2::Set cannot fall back,
                    // so we just have to keep on keeping on in that case.
                    if *DFA_SHOULD_BAIL_WHEN_SLOW.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_2_2::<
                                FlatHashSetPolicy<Ptr<DFAState>>,
                                StateHash,
                                StateEqual,
                            >::size(&self.state_cache))
                        && !matches!(self.kind, ProgMatchKind::ManyMatch)
                    {
                        params.m().failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::object!(save_start = StateSaver::construct(self.p(), start));
                    rt::object!(save_s = StateSaver::construct(self.p(), s));
                    // Discard all the States in the cache.
                    self.reset_cache(params.cache_lock);
                    // Restore start and s so we can continue.
                    start = save_start.restore();
                    if start.is_null()
                        || ({
                            s = save_s.restore();
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        params.m().failed = true;
                        return false;
                    }
                    ns = self.run_state_on_byte_unlocked(s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<47>(Ptr::new(rt::literal(
                                b"RunStateOnByteUnlocked failed after ResetCache\0",
                            ))));
                        }
                        params.m().failed = true;
                        return false;
                    }
                }
            }
            if ns <= specialstatemax!() {
                if ns == deadstate!() {
                    params.m().ep = lastmatch.cast();
                    return matched;
                }
                // FullMatchState
                params.m().ep = ep.cast();
                return true;
            }
            s = ns;
            if s.is_match() {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.add(1);
                if EXTRA_DEBUG {
                    rt::temp!(t, string);
                    fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                        *stderr.p(),
                        Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"match @%d! [%s]\n".p())),
                        Ptr::to(&mut rt::ptr_diff(lastmatch, bp)),
                        {
                            Self::dump_state(t.p(), s);
                            t.live()
                        },
                    );
                }
                if !params.matches.is_null() {
                    let mut i = s.ninst.wrapping_sub(1);
                    while i >= 0 {
                        let id = *s.inst.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        params.matches.insert(id);
                        i -= 1;
                    }
                }
                params.m().ep = lastmatch.cast();
                return true;
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@etx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        let lastbyte: i32 = if begin_ptr(params.text) == begin_ptr(params.context) {
            Self::BYTE_END_TEXT as i32
        } else {
            *begin_ptr(params.text).offset(-1) as i32 & 0xFF
        };
        let mut ns = s
            .next
            .p()
            .cast::<AtomicPtr<Ptr<DFAState>>>()
            .offset(self.byte_map(lastbyte) as isize)
            .load(MEMORY_ORDER_ACQUIRE);
        if ns.is_null() {
            ns = self.run_state_on_byte_unlocked(s, lastbyte);
            if ns.is_null() {
                rt::object!(save_s = StateSaver::construct(self.p(), s));
                self.reset_cache(params.cache_lock);
                s = save_s.restore();
                if s.is_null() {
                    params.m().failed = true;
                    return false;
                }
                ns = self.run_state_on_byte_unlocked(s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<42>(Ptr::new(rt::literal(b"RunStateOnByteUnlocked failed after Reset\0"))),
                        );
                    }
                    params.m().failed = true;
                    return false;
                }
            }
        }
        if ns <= specialstatemax!() {
            if ns == deadstate!() {
                params.m().ep = lastmatch.cast();
                return matched;
            }
            // FullMatchState
            params.m().ep = ep.cast();
            return true;
        }
        s = ns;
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @etx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        params.m().ep = lastmatch.cast();
        matched
    }

    #[inline]
    pub unsafe fn inlined_search_loop_can_prefix_accel_want_earliest_match_run_forward(
        &self,
        params: Ptr<SearchParams>,
    ) -> bool {
        let mut start = params.start;
        let bp = byte_ptr(params.text.data().cast()); // start of text
        let mut p = bp; // text scanning point
        let ep = byte_ptr(params.text.data().add(params.text.size()).cast()); // end of text
        let mut resetp: Ptr<u8> = Ptr::null(); // p at last cache reset
        let bytemap = self.prog.bytemap();
        let mut lastmatch: Ptr<u8> = Ptr::null(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@stx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @stx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
            params.m().ep = lastmatch.cast();
            return true;
        }
        while p != ep {
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"@%d: %s\n".p())),
                    Ptr::to(&mut rt::ptr_diff(p, bp)),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if s == start {
                // In start state, only way out is to find the prefix,
                // so we use prefix accel (e.g. memchr) to skip ahead.
                // If not found, we can skip to the end of the string.
                p = byte_ptr(self.prog.prefix_accel(p.cast(), rt::ptr_diff(ep, p) as usize));
                if p.is_null() {
                    p = ep;
                    break;
                }
            }
            let v = p;
            p = v.add(1);
            let c = *v as i32;
            // Note that multiple threads might be consulting
            // s->next[bytemap[c]] simultaneously.
            // run_state_on_byte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call run_state_on_byte_unlocked).
            // run_state_on_byte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not byte_map() here, because
            // c is known to be an actual byte and not BYTE_END_TEXT.

            let mut ns = s
                .next
                .p()
                .cast::<AtomicPtr<Ptr<DFAState>>>()
                .offset(*bytemap.offset(c as isize) as isize)
                .load(MEMORY_ORDER_ACQUIRE);
            if ns.is_null() {
                ns = self.run_state_on_byte_unlocked(s, c);
                if ns.is_null() {
                    // After we reset the cache, we hold cache_mutex exclusively,
                    // so if resetp != NULL, it means we filled the DFA state
                    // cache with this search alone (without any other threads).
                    // Benchmarks show that doing a state computation on every
                    // byte runs at about 0.2 MB/s, while the NFA (nfa.cc) can do the
                    // same at about 2 MB/s.  Unless we're processing an average
                    // of 10 bytes per state computation, fail so that RE2 can
                    // fall back to the NFA.  However, RE2::Set cannot fall back,
                    // so we just have to keep on keeping on in that case.
                    if *DFA_SHOULD_BAIL_WHEN_SLOW.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_2_2::<
                                FlatHashSetPolicy<Ptr<DFAState>>,
                                StateHash,
                                StateEqual,
                            >::size(&self.state_cache))
                        && !matches!(self.kind, ProgMatchKind::ManyMatch)
                    {
                        params.m().failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::object!(save_start = StateSaver::construct(self.p(), start));
                    rt::object!(save_s = StateSaver::construct(self.p(), s));
                    // Discard all the States in the cache.
                    self.reset_cache(params.cache_lock);
                    // Restore start and s so we can continue.
                    start = save_start.restore();
                    if start.is_null()
                        || ({
                            s = save_s.restore();
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        params.m().failed = true;
                        return false;
                    }
                    ns = self.run_state_on_byte_unlocked(s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<47>(Ptr::new(rt::literal(
                                b"RunStateOnByteUnlocked failed after ResetCache\0",
                            ))));
                        }
                        params.m().failed = true;
                        return false;
                    }
                }
            }
            if ns <= specialstatemax!() {
                if ns == deadstate!() {
                    params.m().ep = lastmatch.cast();
                    return matched;
                }
                // FullMatchState
                params.m().ep = ep.cast();
                return true;
            }
            s = ns;
            if s.is_match() {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.sub(1);
                if EXTRA_DEBUG {
                    rt::temp!(t, string);
                    fprintf_with_2_args::<_, string, _, _, Ptr<isize>>(
                        *stderr.p(),
                        Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"match @%d! [%s]\n".p())),
                        Ptr::to(&mut rt::ptr_diff(lastmatch, bp)),
                        {
                            Self::dump_state(t.p(), s);
                            t.live()
                        },
                    );
                }
                if !params.matches.is_null() {
                    let mut i = s.ninst.wrapping_sub(1);
                    while i >= 0 {
                        let id = *s.inst.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        params.matches.insert(id);
                        i -= 1;
                    }
                }
                params.m().ep = lastmatch.cast();
                return true;
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"@etx: %s\n".p())),
                {
                    Self::dump_state(t.p(), s);
                    t.live()
                },
            );
        }
        let lastbyte: i32 = if end_ptr(params.text) == end_ptr(params.context) {
            Self::BYTE_END_TEXT as i32
        } else {
            *end_ptr(params.text).add(0) as i32 & 0xFF
        };
        let mut ns = s
            .next
            .p()
            .cast::<AtomicPtr<Ptr<DFAState>>>()
            .offset(self.byte_map(lastbyte) as isize)
            .load(MEMORY_ORDER_ACQUIRE);
        if ns.is_null() {
            ns = self.run_state_on_byte_unlocked(s, lastbyte);
            if ns.is_null() {
                rt::object!(save_s = StateSaver::construct(self.p(), s));
                self.reset_cache(params.cache_lock);
                s = save_s.restore();
                if s.is_null() {
                    params.m().failed = true;
                    return false;
                }
                ns = self.run_state_on_byte_unlocked(s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<42>(Ptr::new(rt::literal(b"RunStateOnByteUnlocked failed after Reset\0"))),
                        );
                    }
                    params.m().failed = true;
                    return false;
                }
            }
        }
        if ns <= specialstatemax!() {
            if ns == deadstate!() {
                params.m().ep = lastmatch.cast();
                return matched;
            }
            // FullMatchState
            params.m().ep = ep.cast();
            return true;
        }
        s = ns;
        if s.is_match() {
            matched = true;
            lastmatch = p;
            if EXTRA_DEBUG {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"match @etx! [%s]\n".p())),
                    {
                        Self::dump_state(t.p(), s);
                        t.live()
                    },
                );
            }
            if !params.matches.is_null() {
                let mut i = s.ninst.wrapping_sub(1);
                while i >= 0 {
                    let id = *s.inst.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    params.matches.insert(id);
                    i -= 1;
                }
            }
        }
        params.m().ep = lastmatch.cast();
        matched
    }

    /// The specialized versions of inlined_search_loop.  The three letters
    /// at the ends of the name denote the true/false values used as the
    /// last three parameters of inlined_search_loop.
    /// cache_mutex.r <= L < mutex
    /// Might unlock and relock cache_mutex via params->cache_lock.
    /// Inline specializations of the general loop.
    pub unsafe fn search_fff(&self, params: Ptr<SearchParams>) -> bool {
        self.inlined_search_loop_no_can_prefix_accel_no_want_earliest_match_no_run_forward(params)
    }

    pub unsafe fn search_fft(&self, params: Ptr<SearchParams>) -> bool {
        self.inlined_search_loop_no_can_prefix_accel_no_want_earliest_match_run_forward(params)
    }

    pub unsafe fn search_ftf(&self, params: Ptr<SearchParams>) -> bool {
        self.inlined_search_loop_no_can_prefix_accel_want_earliest_match_no_run_forward(params)
    }

    pub unsafe fn search_ftt(&self, params: Ptr<SearchParams>) -> bool {
        self.inlined_search_loop_no_can_prefix_accel_want_earliest_match_run_forward(params)
    }

    pub unsafe fn search_tff(&self, params: Ptr<SearchParams>) -> bool {
        self.inlined_search_loop_can_prefix_accel_no_want_earliest_match_no_run_forward(params)
    }

    pub unsafe fn search_tft(&self, params: Ptr<SearchParams>) -> bool {
        self.inlined_search_loop_can_prefix_accel_no_want_earliest_match_run_forward(params)
    }

    pub unsafe fn search_ttf(&self, params: Ptr<SearchParams>) -> bool {
        self.inlined_search_loop_can_prefix_accel_want_earliest_match_no_run_forward(params)
    }

    pub unsafe fn search_ttt(&self, params: Ptr<SearchParams>) -> bool {
        self.inlined_search_loop_can_prefix_accel_want_earliest_match_run_forward(params)
    }

    /// The main search loop: calls an appropriate specialized version of
    /// inlined_search_loop.
    /// cache_mutex.r <= L < mutex
    /// Might unlock and relock cache_mutex via params->cache_lock.
    /// For performance, calls the appropriate specialized version
    /// of inlined_search_loop.
    pub unsafe fn fast_search_loop(&self, params: Ptr<SearchParams>) -> bool {
        // Because the methods are private, the Searches array
        // cannot be declared at top level.
        let index: i32 =
            4 * params.can_prefix_accel as i32 + 2 * params.want_earliest_match as i32 + 1 * params.run_forward as i32;
        let f = *FAST_SEARCH_LOOP_SEARCHES.p().cast::<rt::MemberFn>().offset(index as isize);
        f.get::<unsafe fn(*mut Self, *mut SearchParams) -> bool, _>(self.p())(f.adjust(self.p()).raw(), params.raw())
    }
}

/// Because the methods are private, the Searches array
/// cannot be declared at top level.
pub static FAST_SEARCH_LOOP_SEARCHES: rt::Global<[rt::MemberFn; 8]> = rt::Global::new([
    rt::MemberFn::new(DFA::search_fff_plain as unsafe fn(*mut DFA, *mut SearchParams) -> bool),
    rt::MemberFn::new(DFA::search_fft_plain as unsafe fn(*mut DFA, *mut SearchParams) -> bool),
    rt::MemberFn::new(DFA::search_ftf_plain as unsafe fn(*mut DFA, *mut SearchParams) -> bool),
    rt::MemberFn::new(DFA::search_ftt_plain as unsafe fn(*mut DFA, *mut SearchParams) -> bool),
    rt::MemberFn::new(DFA::search_tff_plain as unsafe fn(*mut DFA, *mut SearchParams) -> bool),
    rt::MemberFn::new(DFA::search_tft_plain as unsafe fn(*mut DFA, *mut SearchParams) -> bool),
    rt::MemberFn::new(DFA::search_ttf_plain as unsafe fn(*mut DFA, *mut SearchParams) -> bool),
    rt::MemberFn::new(DFA::search_ttt_plain as unsafe fn(*mut DFA, *mut SearchParams) -> bool),
]);

impl DFA {
    // The discussion of DFA execution above ignored the question of how
    // to determine the initial state for the search loop.  There are two
    // factors that influence the choice of start state.
    //
    // The first factor is whether the search is anchored or not.
    // The regexp program (Prog*) itself has
    // two different entry points: one for anchored searches and one for
    // unanchored searches.  (The unanchored version starts with a leading ".*?"
    // and then jumps to the anchored one.)
    //
    // The second factor is where text appears in the larger context, which
    // determines which empty-string operators can be matched at the beginning
    // of execution.  If text is at the very beginning of context, \A and ^ match.
    // Otherwise if text is at the beginning of a line, then ^ matches.
    // Otherwise it matters whether the character before text is a word character
    // or a non-word character.
    //
    // The two cases (unanchored vs not) and four cases (empty-string flags)
    // combine to make the eight cases recorded in the DFA's begin_text[2],
    // begin_line[2], after_wordchar[2], and after_nonwordchar[2] cached
    // StartInfos.  The start state for each is filled in the first time it
    // is used for an actual search.

    /// Fills in params->start and params->can_prefix_accel using
    /// the other search parameters.  Returns true on success,
    /// false on failure.
    /// cache_mutex.r <= L < mutex
    /// Examines text, context, and anchored to determine the right start
    /// state for the DFA search loop.  Fills in params and returns true on success.
    /// Returns false on failure.
    pub unsafe fn analyze_search(&self, params: Ptr<SearchParams>) -> bool {
        let text = params.text;
        let context = params.context;
        // Sanity check: make sure that text lies within context.
        if begin_ptr(text) < begin_ptr(context) || end_ptr(text) > end_ptr(context) {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                    1652,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live().internal_stream().shl_i8::<30>(Ptr::new(rt::literal(b"context does not contain text\0"))),
                );
            }
            params.m().start = deadstate!();
            return true;
        }
        // Determine correct search type.
        let mut start: i32;
        let flags: u32;
        if params.run_forward {
            if begin_ptr(text) == begin_ptr(context) {
                start = Self::START_BEGIN_TEXT as i32;
                flags = EMPTY_BEGIN_TEXT | EMPTY_BEGIN_LINE;
            } else if *begin_ptr(text).offset(-1) as u8 == b'\n' {
                start = Self::START_BEGIN_LINE as i32;
                flags = EMPTY_BEGIN_LINE;
            } else if Prog::is_word_char(*begin_ptr(text).offset(-1) as u8 & 0xFF) {
                start = Self::START_AFTER_WORD_CHAR as i32;
                flags = Self::FLAG_LAST_WORD;
            } else {
                start = Self::START_AFTER_NON_WORD_CHAR as i32;
                flags = 0;
            }
        } else if end_ptr(text) == end_ptr(context) {
            start = Self::START_BEGIN_TEXT as i32;
            flags = EMPTY_BEGIN_TEXT | EMPTY_BEGIN_LINE;
        } else if *end_ptr(text).add(0) as u8 == b'\n' {
            start = Self::START_BEGIN_LINE as i32;
            flags = EMPTY_BEGIN_LINE;
        } else if Prog::is_word_char(*end_ptr(text).add(0) as u8 & 0xFF) {
            start = Self::START_AFTER_WORD_CHAR as i32;
            flags = Self::FLAG_LAST_WORD;
        } else {
            start = Self::START_AFTER_NON_WORD_CHAR as i32;
            flags = 0;
        }
        if params.anchored {
            start |= Self::START_ANCHORED as i32;
        }
        let info = self.start.p().cast::<StartInfo>().offset(start as isize);
        // Try once without cache_lock for writing.
        // Try again after resetting the cache
        // (reset_cache will relock cache_lock for writing).
        if !self.analyze_search_helper(params, info, flags) {
            self.reset_cache(params.cache_lock);
            if !self.analyze_search_helper(params, info, flags) {
                params.m().failed = true;
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                        1700,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<31>(Ptr::new(rt::literal(b"Failed to analyze start state.\0"))),
                    );
                }
                return false;
            }
        }
        params.m().start = info.start.load(MEMORY_ORDER_ACQUIRE);
        // Even if we could prefix accel, we cannot do so when anchored and,
        // less obviously, we cannot do so when we are going to need flags.
        // This trick works only when there is a single byte that leads to a
        // different state!
        if self.prog.can_prefix_accel()
            && !params.anchored
            && params.start > specialstatemax!()
            && params.start.flag >> Self::FLAG_NEED_SHIFT == 0
        {
            params.m().can_prefix_accel = true;
        }
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_5_args::<_, _, _, string, _, _, _, _, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate655355_655355::new(
                    c"anchored=%d fwd=%d flags=%#x state=%s can_prefix_accel=%d\n".p(),
                )),
                params.anchored.p(),
                params.run_forward.p(),
                flags.p(),
                {
                    Self::dump_state(t.p(), params.start);
                    t.live()
                },
                params.can_prefix_accel.p(),
            );
        }
        true
    }

    /// Fills in info if needed.  Returns true on success, false on failure.
    pub unsafe fn analyze_search_helper(&self, params: Ptr<SearchParams>, info: Ptr<StartInfo>, flags: u32) -> bool {
        // Quick check.
        let mut start = info.start.load(MEMORY_ORDER_ACQUIRE);
        if !start.is_null() {
            return true;
        }
        rt::object!(l = MutexLock::construct(self.mutex.p()));
        start = info.start.load(MEMORY_ORDER_RELAXED);
        if !start.is_null() {
            return true;
        }
        self.q0.clear();
        self.add_to_queue(
            self.q0,
            if params.anchored { self.prog.start() } else { self.prog.start_unanchored() },
            flags,
        );
        start = self.workq_to_cached_state(self.q0, Ptr::null(), flags);
        if start.is_null() {
            return false;
        }
        // Synchronize with "quick check" above.
        info.start.store(start, MEMORY_ORDER_RELEASE);
        true
    }

    /// Searches for the regular expression in text, which is considered
    /// as a subsection of context for the purposes of interpreting flags
    /// like ^ and $ and \A and \z.
    /// Returns whether a match was found.
    /// If a match is found, sets *ep to the end point of the best match in text.
    /// If "anchored", the match must begin at the start of text.
    /// If "want_earliest_match", the match that ends first is used, not
    ///   necessarily the best one.
    /// If "run_forward" is true, the DFA runs from text.begin() to text.end().
    ///   If it is false, the DFA runs from text.end() to text.begin(),
    ///   returning the leftmost end of the match instead of the rightmost one.
    /// If the DFA cannot complete the search (for example, if it is out of
    ///   memory), it sets *failed and returns false.
    /// The actual DFA search: calls analyze_search and then fast_search_loop.
    pub unsafe fn search(
        &self,
        text: string_view,
        context: string_view,
        anchored: bool,
        want_earliest_match: bool,
        run_forward: bool,
        failed: Ptr<bool>,
        epp: Ptr<Ptr<i8>>,
        matches: Ptr<SparseSet>,
    ) -> bool {
        *epp.m() = Ptr::null();
        if !self.ok() {
            *failed.m() = true;
            return false;
        }
        *failed.m() = false;
        if EXTRA_DEBUG {
            {
                rt::temp!(t, string);
                fprintf_with_arg::<string, _>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"\nprogram:\n%s\n".p())),
                    {
                        self.prog.dump_unanchored(t.p());
                        t.live()
                    },
                );
            }
            fprintf_with_5_args(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate655355_1179647::new(
                    c"text %s anchored=%d earliest=%d fwd=%d kind %d\n".p(),
                )),
                text.p(),
                anchored.p(),
                want_earliest_match.p(),
                run_forward.p(),
                self.kind,
            );
        }
        rt::object!(l = RWLocker::construct(self.cache_mutex.p()));
        let mut params = SearchParams::new(text, context, l);
        params.anchored = anchored;
        params.want_earliest_match = want_earliest_match;
        params.run_forward = run_forward;
        // matches should be null except when using RE2::Set.
        params.matches = matches;
        if !self.analyze_search(params.p()) {
            *failed.m() = true;
            return false;
        }
        if params.start == deadstate!() {
            return false;
        }
        if params.start == fullmatchstate!() {
            if run_forward == want_earliest_match {
                *epp.m() = text.data();
            } else {
                *epp.m() = text.data().add(text.size());
            }
            return true;
        }
        if EXTRA_DEBUG {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"start %s\n".p())),
                {
                    Self::dump_state(t.p(), params.start);
                    t.live()
                },
            );
        }
        let ret_ = self.fast_search_loop(params.p());
        if params.failed {
            *failed.m() = true;
            return false;
        }
        *epp.m() = params.ep;
        ret_
    }
}

impl Prog {
    pub unsafe fn get_dfa(&self, kind: ProgMatchKind) -> Ptr<DFA> {
        // For a forward DFA, half the memory goes to each DFA.
        // However, if it is a "many match" DFA, then there is
        // no counterpart with which the memory must be shared.
        //
        // For a reverse DFA, all the memory goes to the
        // "longest match" DFA, because RE2 never does reverse
        // "first match" searches.
        if matches!(kind, ProgMatchKind::FirstMatch) {
            call_once::<Self>(
                self.dfa_first_once.p(),
                |prog: Ptr<Self>| {
                    let p = rt::operator_new(size_of::<DFA>()).cast::<DFA>();
                    p.construct(prog, ProgMatchKind::FirstMatch, prog.dfa_mem / 2);
                    prog.m().dfa_first = p;
                },
                Ptr::to(&mut { self.p() }),
            );
            self.dfa_first
        } else if matches!(kind, ProgMatchKind::ManyMatch) {
            call_once_prog(
                self.dfa_first_once.p(),
                |prog: Ptr<Self>| {
                    let p = rt::operator_new(size_of::<DFA>()).cast::<DFA>();
                    p.construct(prog, ProgMatchKind::ManyMatch, prog.dfa_mem);
                    prog.m().dfa_first = p;
                },
                Ptr::to(&mut { self.p() }),
            );
            self.dfa_first
        } else {
            call_once_prog_2(
                self.dfa_longest_once.p(),
                |prog: Ptr<Self>| {
                    if !prog.reversed {
                        let p = rt::operator_new(size_of::<DFA>()).cast::<DFA>();
                        p.construct(prog, ProgMatchKind::LongestMatch, prog.dfa_mem / 2);
                        prog.m().dfa_longest = p;
                    } else {
                        let p = rt::operator_new(size_of::<DFA>()).cast::<DFA>();
                        p.construct(prog, ProgMatchKind::LongestMatch, prog.dfa_mem);
                        prog.m().dfa_longest = p;
                    }
                },
                Ptr::to(&mut { self.p() }),
            );
            self.dfa_longest
        }
    }

    pub unsafe fn delete_dfa(&self, dfa: Ptr<DFA>) {
        if !dfa.is_null() {
            dfa.destroy();
            rt::operator_delete(dfa.cast::<rt::c_void>());
        }
    }

    /// Search using DFA: much faster than NFA but only finds
    /// end of match and can use a lot more memory.
    /// Returns whether a match was found.
    /// If the DFA runs out of memory, sets *failed to true and returns false.
    /// If matches != NULL and kind == ManyMatch and there is a match,
    /// search_dfa fills matches with the match IDs of the final matching state.
    /// Executes the regexp program to search in text,
    /// which itself is inside the larger context.  (As a convenience,
    /// passing a NULL context is equivalent to passing text.)
    /// Returns true if a match is found, false if not.
    /// If a match is found, fills in match0->end() to point at the end of the match
    /// and sets match0->begin() to text.begin(), since the DFA can't track
    /// where the match actually began.
    ///
    /// This is the only external interface (class DFA only exists in this file).
    pub unsafe fn search_dfa(
        &self,
        text: string_view,
        mut context: string_view,
        anchor: ProgAnchor,
        mut kind: ProgMatchKind,
        match0: Ptr<string_view>,
        failed: Ptr<bool>,
        matches: Ptr<SparseSet>,
    ) -> bool {
        *failed.m() = false;
        if context.data().is_null() {
            context = text;
        }
        let mut caret = self.anchor_start();
        let mut dollar = self.anchor_end();
        if self.reversed {
            swap_mut(caret.p(), dollar.p());
        }
        if caret && begin_ptr(context) != begin_ptr(text) {
            return false;
        }
        if dollar && end_ptr(context) != end_ptr(text) {
            return false;
        }
        // Handle full match by running an anchored longest match
        // and then checking if it covers all of text.
        let anchored =
            matches!(anchor, ProgAnchor::Anchored) || self.anchor_start() || matches!(kind, ProgMatchKind::FullMatch);
        let mut endmatch = false;
        if matches!(kind, ProgMatchKind::ManyMatch) {
            // This is split out in order to avoid clobbering kind.
        } else if matches!(kind, ProgMatchKind::FullMatch) || self.anchor_end() {
            endmatch = true;
            kind = ProgMatchKind::LongestMatch;
        }
        // If the caller doesn't care where the match is (just whether one exists),
        // then we can stop at the very first match we find, the so-called
        // "earliest match".
        let mut want_earliest_match = false;
        if matches!(kind, ProgMatchKind::ManyMatch) {
            // This is split out in order to avoid clobbering kind.
            if matches.is_null() {
                want_earliest_match = true;
            }
        } else if match0.is_null() && !endmatch {
            want_earliest_match = true;
            kind = ProgMatchKind::LongestMatch;
        }
        let dfa = self.get_dfa(kind);
        let mut ep = Ptr::<i8>::null();
        let matched = dfa.search(text, context, anchored, want_earliest_match, !self.reversed, failed, ep.p(), matches);
        if *failed {
            // Nothing yet...
            rt::known(get_dfa_search_failure_hook())(Ptr::to(&mut DFASearchFailure { _empty: 0 }).raw());
            return false;
        }
        if !matched {
            return false;
        }
        if endmatch && ep != if self.reversed { text.data() } else { text.data().add(text.size()) } {
            return false;
        }
        // If caller cares, record the boundary of the match.
        // We only know where it ends, so use the boundary of text
        // as the beginning.
        if !match0.is_null() {
            if self.reversed {
                *match0.m() = string_view::with_value(ep, rt::ptr_diff(text.data().add(text.size()), ep) as usize);
            } else {
                *match0.m() = string_view::with_value(text.data(), rt::ptr_diff(ep, text.data()) as usize);
            }
        }
        true
    }
}

impl DFA {
    /// Builds out all states for the entire DFA.
    /// If cb is not empty, it receives one callback per state built.
    /// Returns the number of states built.
    /// FOR TESTING OR EXPERIMENTAL PURPOSES ONLY.
    /// Build out all states in DFA.  Returns number of states.
    pub unsafe fn build_all_states(&self, cb: Ptr<function_5<*const __policy_storage, *const i32, bool>>) -> i32 {
        if !self.ok() {
            return 0;
        }
        // Pick out start state for unanchored search
        // at beginning of text.
        rt::object!(l = RWLocker::construct(self.cache_mutex.p()));
        let mut params = SearchParams::new(string_view::new(), string_view::new(), l);
        params.anchored = false;
        if !self.analyze_search(params.p()) || params.start.is_null() || params.start == deadstate!() {
            return 0;
        }
        // Add start state to work queue.
        // Note that any State* that we handle here must point into the cache,
        // so we can simply depend on pointer-as-a-number hashing and equality.
        rt::scoped!(FlatHashMapI32DFAState, m = FlatHashMapI32DFAState::new());
        rt::scoped!(deque<Ptr<DFAState>>, q = deque::<Ptr<DFAState>>::new());
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<DFAState>, i32>>::emplace::<
            Ptr<Ptr<DFAState>>,
            i32,
            i32,
            HashEqHash<Ptr<DFAState>>,
        >(
            &m,
            params.start.p(),
            Ptr::to(&mut (raw_hash_set_2::<FlatHashMapPolicy<Ptr<DFAState>, i32>>::size(&m) as i32)),
        );
        q.push_back_copy::<64>(params.start.p());
        // Compute the input bytes needed to cover all of the next pointers.
        let nnext = self.prog.bytemap_range().wrapping_add(1); // + 1 for BYTE_END_TEXT slot
        rt::scoped!(vector<i32, allocator<i32>>, input = vector::<i32, allocator<i32>>::with_n(nnext as usize));
        let mut c: i32 = 0;
        while c < 256 {
            let b = *self.prog.bytemap().offset(c as isize) as i32;
            while c < 256 - 1 && *self.prog.bytemap().offset((c + 1) as isize) as i32 == b {
                c += 1;
            }
            *input.index_mut(b as usize).m() = c;
            c = c.wrapping_add(1);
        }
        *input.index_mut(self.prog.bytemap_range() as usize).m() = Self::BYTE_END_TEXT as i32;
        // Scratch space for the output.
        rt::scoped!(vector<i32, allocator<i32>>, output = vector::<i32, allocator<i32>>::with_n(nnext as usize));
        // Flood to expand every state.
        let mut oom = false;
        while !q.empty() {
            let s = *q.front::<64>();
            q.pop_front_2::<64>();
            for c in rt::values(input.begin_mut().__i, input.end_mut().__i) {
                let mut ns = self.run_state_on_byte_unlocked(s, c);
                if ns.is_null() {
                    oom = true;
                    break;
                }
                if ns == deadstate!() {
                    *output.index_mut(self.byte_map(c) as usize).m() = -1;
                    continue;
                }
                if eq_2(
                    Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<DFAState>, i32>>::find_mut::<
                        Ptr<DFAState>,
                        map_slot_type<Ptr<DFAState>, i32>,
                        HashEqHash<Ptr<DFAState>>,
                    >(&m, ns.p())),
                    Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<DFAState>, i32>>::end_mut::<
                        map_slot_type<Ptr<DFAState>, i32>,
                    >(&m)),
                ) {
                    raw_hash_set_2::<FlatHashMapPolicy<Ptr<DFAState>, i32>>::emplace::<
                        Ptr<Ptr<DFAState>>,
                        i32,
                        i32,
                        HashEqHash<Ptr<DFAState>>,
                    >(
                        &m,
                        ns.p(),
                        Ptr::to(&mut (raw_hash_set_2::<FlatHashMapPolicy<Ptr<DFAState>, i32>>::size(&m) as i32)),
                    );
                    q.push_back_copy::<64>(ns.p());
                }
                *output.index_mut(self.byte_map(c) as usize).m() = *raw_hash_map::<
                    raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>>,
                >::index_flat_hash_map_policy::<
                    Ptr<DFAState>,
                    i32,
                    Ptr<DFAState>,
                    RawHashSetIteratorDFAStateFlatHashMapPolicy,
                >(&m, ns.p());
            }
            if cb.to_bool() {
                cb.call::<Ptr<i32>, _>(
                    if oom { Ptr::null() } else { output.data_mut() },
                    s == fullmatchstate!() || s.is_match(),
                );
            }
            if oom {
                break;
            }
        }
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<DFAState>, i32>>::size(&m) as i32
    }
}

impl Prog {
    /// Build the entire DFA for the given match kind.
    /// Usually the DFA is built out incrementally, as needed, which
    /// avoids lots of unnecessary work.
    /// If cb is not empty, it receives one callback per state built.
    /// Returns the number of states built.
    /// FOR TESTING OR EXPERIMENTAL PURPOSES ONLY.
    /// Build out all states in DFA for kind.  Returns number of states.
    pub unsafe fn build_entire_dfa(
        &self,
        kind: ProgMatchKind,
        cb: Ptr<function_5<*const __policy_storage, *const i32, bool>>,
    ) -> i32 {
        self.get_dfa(kind).build_all_states(cb)
    }
}

impl DFA {
    /// Computes min and max for matching strings.  Won't return strings
    /// bigger than maxlen.
    /// Computes min and max for matching string.
    /// Won't return strings bigger than maxlen.
    pub unsafe fn possible_match_range(&self, min: Ptr<string>, max: Ptr<string>, maxlen: i32) -> bool {
        if !self.ok() {
            return false;
        }
        // NOTE: if future users of possible_match_range want more precision when
        // presented with infinitely repeated elements, consider making this a
        // parameter to possible_match_range.
        // Keep track of the number of times we've visited states previously. We only
        // revisit a given state if it's part of a repeated group, so if the value
        // portion of the map tuple exceeds MAX_ELT_REPETITIONS we bail out and set
        // |*max| to |prefix_successor(*max)|.
        //
        // Also note that previously_visited_states[UnseenStatePtr] will, in the STL
        // tradition, implicitly insert a '0' value at first use. We take advantage
        // of that property below.
        rt::scoped!(FlatHashMapI32DFAState, previously_visited_states = FlatHashMapI32DFAState::new());
        // Pick out start state for anchored search at beginning of text.
        rt::object!(l = RWLocker::construct(self.cache_mutex.p()));
        let mut params = SearchParams::new(string_view::new(), string_view::new(), l);
        params.anchored = true;
        if !self.analyze_search(params.p()) {
            return false;
        }
        if params.start == deadstate!() {
            // No matching strings
            min.assign_str_2(Ptr::new(rt::EMPTY.as_ptr()));
            max.assign_str_2(Ptr::new(rt::EMPTY.as_ptr()));
            return true;
        }
        // Every string matches: no max
        if params.start == fullmatchstate!() {
            return false;
        }
        // The DFA is essentially a big graph rooted at params.start,
        // and paths in the graph correspond to accepted strings.
        // Each node in the graph has potentially 256+1 arrows
        // coming out, one for each byte plus the magic end of
        // text character BYTE_END_TEXT.

        // To find the smallest possible prefix of an accepted
        // string, we just walk the graph preferring to follow
        // arrows with the lowest bytes possible.  To find the
        // largest possible prefix, we follow the largest bytes
        // possible.

        // The test for whether there is an arrow from s on byte j is
        //    ns = run_state_on_byte_unlocked(s, j);
        //    if (ns == NULL)
        //      return false;
        //    if (ns != DeadState && ns->ninst > 0)
        // The run_state_on_byte_unlocked call asks the DFA to build out the graph.
        // It returns NULL only if the DFA has run out of memory,
        // in which case we can't be sure of anything.
        // The second check sees whether there was graph built
        // and whether it is interesting graph.  Nodes might have
        // ns->ninst == 0 if they exist only to represent the fact
        // that a match was found on the previous byte.

        // Build minimum prefix.
        let mut s = params.start;
        min.clear();
        rt::object!(lock = MutexLock::construct(self.mutex.p()));
        for _ in 0..maxlen {
            if *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>>>::index_flat_hash_map_policy::<
                Ptr<DFAState>,
                i32,
                Ptr<DFAState>,
                RawHashSetIteratorDFAStateFlatHashMapPolicy,
            >(&previously_visited_states, s.p())
                > *MAX_ELT_REPETITIONS.p()
            {
                break;
            }
            let p = raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>>>::index_flat_hash_map_policy::<
                Ptr<DFAState>,
                i32,
                Ptr<DFAState>,
                RawHashSetIteratorDFAStateFlatHashMapPolicy,
            >(&previously_visited_states, s.p());
            *p.m() = (*p).wrapping_add(1);
            // Stop if min is a match.
            let mut ns = self.run_state_on_byte(s, Self::BYTE_END_TEXT as i32);
            // DFA out of memory
            if ns.is_null() {
                return false;
            }
            if ns != deadstate!() && (ns == fullmatchstate!() || ns.is_match()) {
                break;
            }
            // Try to extend the string with low bytes.
            let mut extended = false;
            for j in 0..256i32 {
                ns = self.run_state_on_byte(s, j);
                // DFA out of memory
                if ns.is_null() {
                    return false;
                }
                if ns == fullmatchstate!() || (ns > specialstatemax!() && ns.ninst > 0) {
                    extended = true;
                    min.append_usize(1, j as i8);
                    s = ns;
                    break;
                }
            }
            if !extended {
                break;
            }
        }
        // Build maximum prefix.
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<DFAState>, i32>>::clear::<false, 16, 8>(&previously_visited_states);
        s = params.start;
        max.clear();
        for _ in 0..maxlen {
            if *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>>>::index_flat_hash_map_policy::<
                Ptr<DFAState>,
                i32,
                Ptr<DFAState>,
                RawHashSetIteratorDFAStateFlatHashMapPolicy,
            >(&previously_visited_states, s.p())
                > *MAX_ELT_REPETITIONS.p()
            {
                break;
            }
            let p = raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>>>::index_flat_hash_map_policy::<
                Ptr<DFAState>,
                i32,
                Ptr<DFAState>,
                RawHashSetIteratorDFAStateFlatHashMapPolicy,
            >(&previously_visited_states, s.p());
            *p.m() = (*p).wrapping_add(1);
            // Try to extend the string with high bytes.
            let mut extended = false;
            let mut j: i32 = 255;
            while j >= 0 {
                let mut ns = self.run_state_on_byte(s, j);
                if ns.is_null() {
                    return false;
                }
                if ns == fullmatchstate!() || (ns > specialstatemax!() && ns.ninst > 0) {
                    extended = true;
                    max.append_usize(1, j as i8);
                    s = ns;
                    break;
                }
                j -= 1;
            }
            if !extended {
                // Done, no need for prefix_successor.
                return true;
            }
        }
        // Stopped while still adding to *max - round aaaaaaaaaa... to aaaa...b
        prefix_successor(max);
        // If there are no bytes left, we have no way to say "there is no maximum
        // string".  We could make the interface more complicated and be able to
        // return "there is no maximum but here is a minimum", but that seems like
        // overkill -- the most common no-max case is all possible strings, so not
        // telling the caller that the empty string is the minimum match isn't a
        // great loss.
        if max.empty() {
            return false;
        }
        true
    }
}

/// NOTE: if future users of possible_match_range want more precision when
/// presented with infinitely repeated elements, consider making this a
/// parameter to possible_match_range.
pub static MAX_ELT_REPETITIONS: rt::Global<i32> = rt::Global::new(0);

impl Prog {
    /// Computes range for any strings matching regexp. The min and max can in
    /// some cases be arbitrarily precise, so the caller gets to specify the
    /// maximum desired length of string returned.
    ///
    /// Assuming possible_match_range(&min, &max, N) returns successfully, any
    /// string s that is an anchored match for this regexp satisfies
    ///   min <= s && s <= max.
    ///
    /// Note that possible_match_range() will only consider the first copy of an
    /// infinitely repeated element (i.e., any regexp element followed by a '*' or
    /// '+' operator). Regexps with "{N}" constructions are not affected, as those
    /// do not compile down to infinite repetitions.
    ///
    /// Returns true on success, false on error.
    /// possible_match_range for a Prog.
    pub unsafe fn possible_match_range(&self, min: Ptr<string>, max: Ptr<string>, maxlen: i32) -> bool {
        // Have to use dfa_longest to get all strings for full matches.
        // For example, (a|aa) never matches aa in first-match mode.
        self.get_dfa(ProgMatchKind::LongestMatch).possible_match_range(min, max, maxlen)
    }
}
