// Copyright 2008 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/dfa.cc

use crate::imports::{absl_lock, absl_unlock, ctor_i8_ptr_i32_LogSeverity, lock_shared, stderr, unlock_shared};
use crate::lib::__algorithm::sort::sort_i32_ptr;
use crate::lib::__atomic::atomic::{__Cr_atomic_d8969, __atomic_base_State_ptr_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__functional::function::__Cr_function_fn_6c94f;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_524292_655355_374b, FormatSpecTemplate_524292_655355_777d,
    FormatSpecTemplate_655355_655355_4a7f, str_format_internal_FormatSpecTemplate_19611,
    str_format_internal_FormatSpecTemplate_9b98b,
};
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::{Mutex, MutexLock};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::base::call_once::{
    absl_call_once_Lambda_Prog_ptr_once_flag_ref_Lambda_ref_Prog_ptr_ref_215_3cb50,
    absl_call_once_Lambda_Prog_ptr_once_flag_ref_Lambda_ref_Prog_ptr_ref_215_b7137,
    absl_call_once_Lambda_Prog_ptr_once_flag_ref_Lambda_ref_Prog_ptr_ref_215_dc0f5,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    FPrintF, FPrintF_MatchKind_string, FPrintF_bool_bool_u32_string_bool, FPrintF_isize_string, FPrintF_string,
    FPrintF_string_i32_u32_string_bool, FPrintF_string_u32, FPrintF_string_view_bool_e38c, StrFormat_State_ptr,
    StrFormat_const_i8_ptr_i32, StrFormat_u32,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::op_eq_const_i32;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, flat_hash_map_State_ptr_i32_d9a3};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set_State_ptr_5084};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_FlatHashMapPolicy_State_ptr_i32;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_4462b, container_internal_op_ne_iterator_ref_iterator_ref_c0f7f,
    raw_hash_set_3b56, raw_hash_set_3b56_iterator, raw_hash_set_FlatHashMapPolicy_State_ptr_i32,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashImpl, HashStateBase_MixingHashState, MixingHashState};
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{
    BeginPtr, EndPtr, Prog, Prog_Anchor, Prog_Inst, Prog_MatchKind, kEmptyBeginLine, kEmptyBeginText, kEmptyEndLine,
    kEmptyEndText, kEmptyNonWordBoundary, kEmptyWordBoundary, kInstAltMatch, kInstByteRange, kInstCapture,
    kInstEmptyWidth, kInstFail, kInstMatch, kInstNop,
};
use crate::third_party::re2::src::re2::re2::{
    DFASearchFailure, DFAStateCacheReset, GetDFASearchFailureHook, GetDFAStateCacheResetHook,
};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;
use crate::third_party::re2::src::util::strutil::PrefixSuccessor;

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

// Silence "zero-sized array in struct/union" warning for DFA::State::next_.

/// Controls whether the DFA should bail out early if the NFA would be faster.
pub static dfa_should_bail_when_slow: rt::Global<bool> = rt::Global::new(true);

impl Prog {
    /// Controls whether the DFA should bail out early if the NFA would be faster.
    /// FOR TESTING ONLY.
    pub unsafe fn TESTING_ONLY_set_dfa_should_bail_when_slow(b: bool) { *dfa_should_bail_when_slow.p() = b; }
}

/// Changing this to true compiles in prints that trace execution of the DFA.
/// Generates a lot of output -- only useful for debugging.
pub const ExtraDebug: bool = false;

/// A DFA implementation of a regular expression program.
/// Since this is entirely a forward declaration mandated by C++,
/// some of the comments here are better understood after reading
/// the comments in the sections that follow the DFA definition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFA {
    /// Constant after initialization.
    /// The regular expression program to run.
    pub prog_: *mut Prog,
    /// The kind of DFA.
    pub kind_: Prog_MatchKind,
    /// initialization failed (out of memory)
    pub init_failed_: bool,
    /// mutex_ >= cache_mutex_.r
    pub mutex_: Mutex,
    /// Scratch areas, protected by mutex_.
    /// Two pre-allocated work queues.
    pub q0_: *mut DFA_Workq,
    pub q1_: *mut DFA_Workq,
    /// Pre-allocated stack for AddToQueue
    pub stack_: PODArray<i32>,
    /// State* cache.  Many threads use and add to the cache simultaneously,
    /// holding cache_mutex_ for reading and mutex_ (above) when adding.
    /// If the cache fills and needs to be discarded, the discarding is done
    /// while holding cache_mutex_ for writing, to avoid interrupting other
    /// readers.  Any State* pointers are only valid while cache_mutex_
    /// is held.
    pub cache_mutex_: Mutex,
    /// Total memory budget for all States.
    pub mem_budget_: isize,
    /// Amount of memory remaining for new States.
    pub state_budget_: isize,
    /// All States computed so far.
    pub state_cache_: flat_hash_set_State_ptr_5084,
    pub start_: [DFA_StartInfo; DFA::kMaxStart as usize],
}

impl DFA {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { !(*this).init_failed_ }
}

/// A single DFA state.  The DFA is represented as a graph of these
/// States, linked by the next_ pointers.  If in state s and reading
/// byte c, the next state should be s->next_[c].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFA_State {
    /// Instruction pointers in the state.
    pub inst_: *mut i32,
    /// # of inst_ pointers.
    pub ninst_: i32,
    /// Empty string bitfield flags in effect on the way
    /// into this state, along with kFlagMatch if this
    /// is a matching state.
    pub flag_: u32,
    /// Outgoing arrows from State,
    /// one per input byte class
    pub next_: [__Cr_atomic_d8969<*mut DFA_State>; 0],
}

impl DFA_State {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            inst_: std::ptr::null_mut::<i32>(),
            ninst_: 0,
            flag_: 0,
            next_: rt::zeroed!([__Cr_atomic_d8969<*mut Self>; 0]),
        }
    }

    #[inline]
    pub unsafe fn IsMatch(this: *const Self) -> bool { ((*this).flag_ & DFA::kFlagMatch) != 0 }
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState(h: MixingHashState, a: *const DFA_State) -> MixingHashState {
    let ainst = <Span<i32>>::new_T_usize((*a).inst_, (*a).ninst_ as usize);
    HashStateBase_MixingHashState::combine_u32_Span_const_i32(h, &raw const (*a).flag_, ainst)
}

#[inline]
pub unsafe fn op_eq(a: *const DFA_State, b: *const DFA_State) -> bool {
    let ainst = <Span<i32>>::new_T_usize((*a).inst_, (*a).ninst_ as usize);
    let binst = <Span<i32>>::new_T_usize((*b).inst_, (*b).ninst_ as usize);
    a == b || ((*a).flag_ == (*b).flag_ && op_eq_const_i32(ainst, binst))
}

pub type DFA_Enum_144 = u32;
impl DFA {
    /// imaginary byte at end of text
    pub const kByteEndText: DFA_Enum_144 = 256;
    /// State.flag_: bits holding kEmptyXXX flags
    pub const kFlagEmptyMask: DFA_Enum_144 = 0xFF;
    /// State.flag_: this is a matching state
    pub const kFlagMatch: DFA_Enum_144 = 0x0100;
    /// State.flag_: last byte was a word char
    pub const kFlagLastWord: DFA_Enum_144 = 0x0200;
    /// needed kEmpty bits are or'ed in shifted left
    pub const kFlagNeedShift: DFA_Enum_144 = 16;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFA_StateHash {
    pub _empty: u8,
}

impl DFA_StateHash {
    #[inline]
    pub unsafe fn call(self, a: *const DFA_State) -> usize {
        HashImpl::<DFA_State> { _empty: 0, _of: std::marker::PhantomData }.call_State_ref(a)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFA_StateEqual {
    pub _empty: u8,
}

impl DFA_StateEqual {
    #[inline]
    pub unsafe fn call(self, a: *const DFA_State, b: *const DFA_State) -> bool { op_eq(a, b) }
}

pub type DFA_Enum_174 = u32;
impl DFA {
    /// Indices into start_ for unanchored searches.
    /// Add kStartAnchored for anchored searches.
    /// text at beginning of context
    pub const kStartBeginText: DFA_Enum_174 = 0;
    /// text at beginning of line
    pub const kStartBeginLine: DFA_Enum_174 = 2;
    /// text follows a word character
    pub const kStartAfterWordChar: DFA_Enum_174 = 4;
    /// text follows non-word character
    pub const kStartAfterNonWordChar: DFA_Enum_174 = 6;
    pub const kMaxStart: DFA_Enum_174 = 8;
    pub const kStartAnchored: DFA_Enum_174 = 1;
}

/// Search parameters
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFA_SearchParams {
    pub text: basic_string_view<i8, char_traits_i8>,
    pub context: basic_string_view<i8, char_traits_i8>,
    pub anchored: bool,
    pub can_prefix_accel: bool,
    pub want_earliest_match: bool,
    pub run_forward: bool,
    pub start: *mut DFA_State,
    pub cache_lock: *mut DFA_RWLocker,
    /// "out" parameter: whether search gave up
    pub failed: bool,
    /// "out" parameter: end pointer for match
    pub ep: *const i8,
    pub matches: *mut SparseSet,
}

impl DFA_SearchParams {
    #[inline]
    pub unsafe fn new(
        text: basic_string_view<i8, char_traits_i8>,
        context: basic_string_view<i8, char_traits_i8>,
        cache_lock: *mut DFA_RWLocker,
    ) -> Self {
        Self {
            text,
            context,
            anchored: false,
            can_prefix_accel: false,
            want_earliest_match: false,
            run_forward: false,
            start: std::ptr::null_mut::<DFA_State>(),
            cache_lock,
            failed: false,
            ep: std::ptr::null::<i8>(),
            matches: std::ptr::null_mut::<SparseSet>(),
        }
    }
}

/// Before each search, the parameters to Search are analyzed by
/// AnalyzeSearch to determine the state in which to start.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFA_StartInfo {
    pub start: __Cr_atomic_d8969<*mut DFA_State>,
}

impl DFA_StartInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { start: __Cr_atomic_d8969::<*mut DFA_State>::new_T(std::ptr::null_mut::<DFA_State>()) }
    }
}

impl DFA {
    /// Looks up bytes in bytemap_ but handles case c == kByteEndText too.
    #[inline]
    pub unsafe fn ByteMap(this: *mut Self, c: i32) -> i32 {
        if c == Self::kByteEndText as i32 {
            return Prog::bytemap_range((*this).prog_);
        }
        *Prog::bytemap((*this).prog_).offset(c as isize) as i32
    }
}

/// Shorthand for casting to uint8_t*.
#[inline]
pub unsafe fn BytePtr(v: *const rt::c_void) -> *const u8 { v as *const u8 }

// Work queues

// Marks separate thread groups of different priority
// in the work queue when in leftmost-longest matching mode.

// Separates the match IDs from the instructions in inst_.
// Used only for "many match" DFA states.

/// Internally, the DFA uses a sparse array of
/// program instruction pointers as a work queue.
/// In leftmost longest mode, marks separate sections
/// of workq that started executing at different
/// locations in the string (earlier locations first).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFA_Workq {
    pub base: SparseSet,
    /// size excluding marks
    pub n_: i32,
    /// maximum number of marks
    pub maxmark_: i32,
    /// id of next mark
    pub nextmark_: i32,
    /// last inserted was mark
    pub last_was_mark_: bool,
}

impl DFA_Workq {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SparseSet::dtor(this as *mut SparseSet); }

    /// Constructor: n is number of normal slots, maxmark number of mark slots.
    #[inline]
    pub unsafe fn new(n: i32, maxmark: i32) -> Self {
        Self {
            base: SparseSet::new(n.wrapping_add(maxmark)),
            n_: n,
            maxmark_: maxmark,
            nextmark_: n,
            last_was_mark_: true,
        }
    }

    #[inline]
    pub unsafe fn is_mark(this: *mut Self, i: i32) -> bool { i >= (*this).n_ }

    #[inline]
    pub unsafe fn maxmark(this: *mut Self) -> i32 { (*this).maxmark_ }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        SparseSet::clear(this as *mut SparseSet);
        (*this).nextmark_ = (*this).n_;
    }

    #[inline]
    pub unsafe fn mark(this: *mut Self) {
        if (*this).last_was_mark_ {
            return;
        }
        (*this).last_was_mark_ = false;
        let v_1 = (*this).nextmark_;
        (*this).nextmark_ = v_1.wrapping_add(1);
        SparseSet::insert_new(this as *mut SparseSet, v_1);
    }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { (*this).n_.wrapping_add((*this).maxmark_) }

    #[inline]
    pub unsafe fn insert_new(this: *mut Self, id: i32) {
        (*this).last_was_mark_ = false;
        SparseSet::insert_new(this as *mut SparseSet, id);
    }
}

impl DFA {
    pub unsafe fn ctor(this: *mut Self, prog: *mut Prog, kind: Prog_MatchKind, max_mem: isize) {
        (*this).prog_ = prog;
        (*this).kind_ = kind;
        (*this).init_failed_ = false;
        (*this).mutex_ = Mutex::new();
        (*this).q0_ = std::ptr::null_mut::<DFA_Workq>();
        (*this).q1_ = std::ptr::null_mut::<DFA_Workq>();
        (*this).stack_ = PODArray::<i32>::new();
        (*this).cache_mutex_ = Mutex::new();
        (*this).mem_budget_ = max_mem;
        (*this).state_cache_ = flat_hash_set_State_ptr_5084::absl_new_510c9();
        rt::construct_array(&raw mut (*this).start_ as *mut DFA_StartInfo, rt::len(&raw const (*this).start_), |e_1| {
            *e_1 = DFA_StartInfo::new()
        });
        if ExtraDebug {
            {
                rt::temp!(t_5, basic_string<i8>);
                let a_2 = *stderr.p();
                let t_7 =
                    str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"\nkind %d\n%s\n".as_ptr());
                let p_4 = &raw const (*this).kind_;
                Prog::DumpUnanchored(t_5.p(), (*this).prog_);
                let a_6 = t_5.live() as *const basic_string<i8>;
                FPrintF_MatchKind_string(a_2, &raw const t_7, *p_4, a_6);
            }
        }
        let mut nmark: i32 = 0;
        if (*this).kind_ == Prog::kLongestMatch {
            nmark = Prog::size((*this).prog_);
        }
        // See DFA::AddToQueue() for why this is so.
        let nstack = Prog::inst_count((*this).prog_, kInstCapture)
            .wrapping_add(Prog::inst_count((*this).prog_, kInstEmptyWidth))
            .wrapping_add(Prog::inst_count((*this).prog_, kInstNop))
            .wrapping_add(nmark)
            .wrapping_add(1); // + 1 for start inst
        // Account for space needed for DFA, q0, q1, stack.
        (*this).mem_budget_ = (*this).mem_budget_.wrapping_sub(size_of::<Self>() as isize);
        (*this).mem_budget_ = (*this).mem_budget_.wrapping_sub(
            (Prog::size((*this).prog_).wrapping_add(nmark) as isize)
                .wrapping_mul((size_of::<i32>() + size_of::<i32>()) as isize)
                .wrapping_mul(2),
        ); // q0, q1
        (*this).mem_budget_ =
            (*this).mem_budget_.wrapping_sub((nstack as isize).wrapping_mul(size_of::<i32>() as isize)); // stack
        if (*this).mem_budget_ < 0 {
            (*this).init_failed_ = true;
            return;
        }
        (*this).state_budget_ = (*this).mem_budget_;
        // Make sure there is a reasonable amount of working room left.
        // At minimum, the search requires room for two states in order
        // to limp along, restarting frequently.  We'll get better performance
        // if there is room for a larger number of states, say 20.
        // Note that a state stores list heads only, so we use the program
        // list count for the upper bound, not the program size.
        let nnext = Prog::bytemap_range((*this).prog_).wrapping_add(1); // + 1 for kByteEndText slot
        let one_state = size_of::<DFA_State>()
            .wrapping_add((nnext as usize).wrapping_mul(size_of::<__Cr_atomic_d8969<*mut DFA_State>>()))
            .wrapping_add((Prog::list_count((*this).prog_).wrapping_add(nmark) as usize).wrapping_mul(size_of::<i32>()))
            as isize;
        if (*this).state_budget_ < 20isize.wrapping_mul(one_state) {
            (*this).init_failed_ = true;
            return;
        }
        (*this).q0_ = rt::new_at(
            rt::operator_new(size_of::<DFA_Workq>()) as *mut DFA_Workq,
            DFA_Workq::new(Prog::size((*this).prog_), nmark),
        );
        (*this).q1_ = rt::new_at(
            rt::operator_new(size_of::<DFA_Workq>()) as *mut DFA_Workq,
            DFA_Workq::new(Prog::size((*this).prog_), nmark),
        );
        PODArray::<i32>::op_assign(&raw mut (*this).stack_, &mut rt::scoped(PODArray::<i32>::new_i32(nstack)).0);
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).q0_.is_null() {
            DFA_Workq::dtor((*this).q0_);
            rt::operator_delete((*this).q0_ as *mut rt::c_void);
        }
        if !(*this).q1_.is_null() {
            DFA_Workq::dtor((*this).q1_);
            rt::operator_delete((*this).q1_ as *mut rt::c_void);
        }
        Self::ClearCache(this);
        flat_hash_set_State_ptr_5084::absl_dtor_ee225(&raw mut (*this).state_cache_);
        PODArray::<i32>::dtor(&raw mut (*this).stack_);
    }

    // In the DFA state graph, s->next[c] == NULL means that the
    // state has not yet been computed and needs to be.  We need
    // a different special value to signal that s->next[c] is a
    // state that can never lead to a match (and thus the search
    // can be called off).  Hence DeadState.

    // Signals that the rest of the string matches no matter what it is.

    // Debugging printouts

    /// For debugging, returns a text representation of a Workq.
    /// For debugging, returns a string representation of the work queue.
    pub unsafe fn DumpWorkq(ret: *mut basic_string<i8>, q: *mut DFA_Workq) {
        <basic_string<i8>>::ctor(ret);
        let _s = rt::guard(ret);
        let mut sep: *const i8 = rt::EMPTY.as_ptr();
        let mut it = SparseSet::begin(q as *mut SparseSet);
        while it != SparseSet::end(q as *mut SparseSet) {
            if DFA_Workq::is_mark(q, *it) {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"|".as_ptr());
                sep = rt::EMPTY.as_ptr();
            } else {
                {
                    let mut t_2 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<262148, 655355>);
                    rt::temp!(t_1, basic_string<i8>);
                    StrFormat_const_i8_ptr_i32(
                        t_1.p(),
                        {
                            t_2 = str_format_internal_FormatSpecTemplate_9b98b::<262148, 655355>::new(c"%s%d".as_ptr());
                            &raw const t_2
                        },
                        sep,
                        it,
                    );
                    <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
                }
                sep = c",".as_ptr();
            }
            it = it.add(1);
        }
        core::mem::forget(_s);
    }

    /// For debugging, returns a text representation of State.
    /// For debugging, returns a string representation of the state.
    pub unsafe fn DumpState(ret: *mut basic_string<i8>, state: *mut DFA_State) {
        if state.is_null() {
            <basic_string<i8>>::ctor_0(ret, c"_".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if state == 1usize as *mut DFA_State {
            <basic_string<i8>>::ctor_0(ret, c"X".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if state == 2usize as *mut DFA_State {
            <basic_string<i8>>::ctor_0(ret, c"*".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::ctor(ret);
        let _s = rt::guard(ret);
        let mut sep: *const i8 = rt::EMPTY.as_ptr();
        {
            let mut t_2 = rt::room!(str_format_internal_FormatSpecTemplate_19611<262144>);
            rt::temp!(t_1, basic_string<i8>);
            StrFormat_State_ptr(
                t_1.p(),
                {
                    t_2 = str_format_internal_FormatSpecTemplate_19611::<262144>::new(c"(%p)".as_ptr());
                    &raw const t_2
                },
                state,
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
        }
        let mut i: i32 = 0;
        while i < (*state).ninst_ {
            if *(*state).inst_.offset(i as isize) == -1 {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"|".as_ptr());
                sep = rt::EMPTY.as_ptr();
            } else if *(*state).inst_.offset(i as isize) == -2 {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"||".as_ptr());
                sep = rt::EMPTY.as_ptr();
            } else {
                {
                    let mut t_4 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<262148, 655355>);
                    rt::temp!(t_3, basic_string<i8>);
                    StrFormat_const_i8_ptr_i32(
                        t_3.p(),
                        {
                            t_4 = str_format_internal_FormatSpecTemplate_9b98b::<262148, 655355>::new(c"%s%d".as_ptr());
                            &raw const t_4
                        },
                        sep,
                        (*state).inst_.offset(i as isize),
                    );
                    <basic_string<i8>>::op_add_assign_string_ref(ret, t_3.live());
                }
                sep = c",".as_ptr();
            }
            i = i.wrapping_add(1);
        }
        {
            let mut t_6 = rt::room!(str_format_internal_FormatSpecTemplate_19611<655355>);
            rt::temp!(t_5, basic_string<i8>);
            StrFormat_u32(
                t_5.p(),
                {
                    t_6 = str_format_internal_FormatSpecTemplate_19611::<655355>::new(c" flag=%#x".as_ptr());
                    &raw const t_6
                },
                &raw const (*state).flag_,
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_5.live());
        }
        core::mem::forget(_s);
    }

    //
    //
    // DFA state graph construction.
    //
    // The DFA state graph is a heavily-linked collection of State* structures.
    // The state_cache_ is a set of all the State structures ever allocated,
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
    // each by an instruction id.  These pointers are ordered in the State.inst_
    // list in the same order that the executions would happen in a backtracking
    // search: if a match is found during execution of inst_[2], inst_[i] for i>=3
    // can be discarded.
    //
    // Textbooks also typically do not consider context-aware empty string operators
    // like ^ or $.  These are handled by the flag word, which specifies the set
    // of empty-string operators that should be matched when executing at the
    // current text position.  These flag bits are defined in prog.h.
    // The flag word also contains two DFA-specific bits: kFlagMatch if the state
    // is a matching state (one that reached a kInstMatch in the program)
    // and kFlagLastWord if the last processed byte was a word character, for the
    // implementation of \B and \b.
    //
    // The flag word also contains, shifted up 16 bits, the bits looked for by
    // any kInstEmptyWidth instructions in the state.  These provide a useful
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
    /// L >= mutex_
    /// Looks in the State cache for a State matching q, flag.
    /// If one is found, returns it.  If one is not found, allocates one,
    /// inserts it in the cache, and returns it.
    /// If mq is not null, MatchSep and the match IDs in mq will be appended
    /// to the State.
    pub unsafe fn WorkqToCachedState(
        this: *mut Self,
        q: *mut DFA_Workq,
        mq: *mut DFA_Workq,
        mut flag: u32,
    ) -> *mut DFA_State {
        // mutex_.AssertHeld();

        // Construct array of instruction ids for the new state.
        // In some cases, kInstAltMatch may trigger an upgrade to FullMatchState.
        // Otherwise, "compress" q down to list heads for storage; StateToWorkq()
        // will "decompress" it for computation by exploring from each list head.
        //
        // Historically, only kInstByteRange, kInstEmptyWidth and kInstMatch were
        // useful to keep, but it turned out that kInstAlt was necessary to keep:
        //
        // > [*] kInstAlt would seem useless to record in a state, since
        // > we've already followed both its arrows and saved all the
        // > interesting states we can reach from there.  The problem
        // > is that one of the empty-width instructions might lead
        // > back to the same kInstAlt (if an empty-width operator is starred),
        // > producing a different evaluation order depending on whether
        // > we keep the kInstAlt to begin with.  Sigh.
        // > A specific case that this affects is /(^|a)+/ matching "a".
        // > If we don't save the kInstAlt, we will match the whole "a" (0,1)
        // > but in fact the correct leftmost-first match is the leading "" (0,0).
        //
        // Recall that flattening transformed the Prog from "tree" form to "list"
        // form: in the former, kInstAlt existed explicitly... and abundantly; in
        // the latter, it's implied between the instructions that compose a list.
        // Thus, because the information wasn't lost, the bug doesn't remanifest.
        let mut inst = PODArray::<i32>::new_i32(DFA_Workq::size(q));
        let _inst = rt::guard(&raw mut inst);
        let mut n: i32 = 0;
        let mut needflags: u32 = 0; // flags needed by kInstEmptyWidth instructions
        let mut sawmatch = false; // whether queue contains guaranteed kInstMatch
        let mut sawmark = false; // whether queue contains a Mark
        if ExtraDebug {
            {
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string_u32(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_9b98b::<524292, 655355>::new(
                        c"WorkqToCachedState %s [%#x]".as_ptr(),
                    ),
                    {
                        Self::DumpWorkq(t_1.p(), q);
                        t_1.live()
                    },
                    &raw const flag,
                );
            }
        }
        let mut it = SparseSet::begin(q as *mut SparseSet);
        'outer: while it != SparseSet::end(q as *mut SparseSet) {
            'next: {
                let id = *it;
                if sawmatch && ((*this).kind_ == Prog::kFirstMatch || DFA_Workq::is_mark(q, id)) {
                    break 'outer;
                }
                if DFA_Workq::is_mark(q, id) {
                    if n > 0 && *inst.op_index(n.wrapping_sub(1)) != -1 {
                        sawmark = true;
                        *inst.op_index({
                            let v_2 = n;
                            n = v_2.wrapping_add(1);
                            v_2
                        }) = -1;
                    }
                    break 'next;
                }
                let mut ip = Prog::inst((*this).prog_, id);
                if Prog_Inst::opcode(ip) == kInstAltMatch {
                    // This state will continue to a match no matter what
                    // the rest of the input is.  If it is the highest priority match
                    // being considered, return the special FullMatchState
                    // to indicate that it's all matches from here out.
                    if (*this).kind_ != Prog::kManyMatch
                        && ((*this).kind_ != Prog::kFirstMatch
                            || (it == SparseSet::begin(q as *mut SparseSet) && Prog_Inst::greedy(ip, (*this).prog_)))
                        && ((*this).kind_ != Prog::kLongestMatch || !sawmark)
                        && (flag & Self::kFlagMatch) != 0
                    {
                        if ExtraDebug {
                            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c" -> FullMatchState\n".as_ptr()));
                        }
                        return 2usize as *mut DFA_State;
                    }
                }
                // Record iff id is the head of its list, which must
                // be the case if id-1 is the last of *its* list. :)
                if Prog_Inst::last(Prog::inst((*this).prog_, id.wrapping_sub(1))) != 0 {
                    *inst.op_index({
                        let v_3 = n;
                        n = v_3.wrapping_add(1);
                        v_3
                    }) = *it;
                }
                if Prog_Inst::opcode(ip) == kInstEmptyWidth {
                    needflags |= Prog_Inst::empty(ip);
                }
                if Prog_Inst::opcode(ip) == kInstMatch && !Prog::anchor_end((*this).prog_) {
                    sawmatch = true;
                }
            }
            it = it.add(1);
        }
        if n > 0 && *inst.op_index(n.wrapping_sub(1)) == -1 {
            n = n.wrapping_sub(1);
        }
        // If there are no empty-width instructions waiting to execute,
        // then the extra flag bits will not be used, so there is no
        // point in saving them.  (Discarding them reduces the number
        // of distinct states.)
        if needflags == 0 {
            flag &= Self::kFlagMatch;
        }
        // NOTE(rsc): The code above cannot do flag &= needflags,
        // because if the right flags were present to pass the current
        // kInstEmptyWidth instructions, new kInstEmptyWidth instructions
        // might be reached that in turn need different flags.
        // The only sure thing is that if there are no kInstEmptyWidth
        // instructions at all, no flags will be needed.
        // We could do the extra work to figure out the full set of
        // possibly needed flags by exploring past the kInstEmptyWidth
        // instructions, but the check above -- are any flags needed
        // at all? -- handles the most common case.  More fine-grained
        // analysis can only be justified by measurements showing that
        // too many redundant states are being allocated.

        // If there are no Insts in the list, it's a dead state,
        // which is useful to signal with a special pointer so that
        // the execution loop can stop early.  This is only okay
        // if the state is *not* a matching state.
        if n == 0 && flag == 0 {
            if ExtraDebug {
                FPrintF(*stderr.p(), &FormatSpecTemplate::new(c" -> DeadState\n".as_ptr()));
            }
            return 1usize as *mut DFA_State;
        }
        // If we're in longest match mode, the state is a sequence of
        // unordered state sets separated by Marks.  Sort each set
        // to canonicalize, to reduce the number of distinct sets stored.
        if (*this).kind_ == Prog::kLongestMatch {
            let mut ip = inst.data();
            let ep = ip.offset(n as isize);
            while ip < ep {
                let mut markp = ip;
                while markp < ep && *markp != -1 {
                    markp = markp.add(1);
                }
                sort_i32_ptr(ip, markp);
                if markp < ep {
                    markp = markp.add(1);
                }
                ip = markp;
            }
        }
        // If we're in many match mode, canonicalize for similar reasons:
        // we have an unordered set of states (i.e. we don't have Marks)
        // and sorting will reduce the number of distinct sets stored.
        if (*this).kind_ == Prog::kManyMatch {
            let mut ip = inst.data();
            let ep = ip.offset(n as isize);
            sort_i32_ptr(ip, ep);
        }
        // Append MatchSep and the match IDs in mq if necessary.
        if !mq.is_null() {
            *inst.op_index({
                let v_5 = n;
                n = v_5.wrapping_add(1);
                v_5
            }) = -2;
            let mut i = SparseSet::begin(mq as *mut SparseSet);
            while i != SparseSet::end(mq as *mut SparseSet) {
                let id = *i;
                let mut ip = Prog::inst((*this).prog_, id);
                if Prog_Inst::opcode(ip) == kInstMatch {
                    *inst.op_index({
                        let v_6 = n;
                        n = v_6.wrapping_add(1);
                        v_6
                    }) = Prog_Inst::match_id(ip);
                }
                i = i.add(1);
            }
        }
        // Save the needed empty-width flags in the top bits for use later.
        flag |= needflags.wrapping_shl(Self::kFlagNeedShift);
        let state = Self::CachedState(this, inst.data(), n, flag);
        state
    }

    /// Looks up and returns a State matching the inst, ninst, and flag.
    /// L >= mutex_
    /// Looks in the State cache for a State matching inst, ninst, flag.
    /// If one is found, returns it.  If one is not found, allocates one,
    /// inserts it in the cache, and returns it.
    pub unsafe fn CachedState(this: *mut Self, inst: *mut i32, ninst: i32, flag: u32) -> *mut DFA_State {
        // mutex_.AssertHeld();

        // Look in the cache for a pre-existing state.
        // We have to initialise the struct like this because otherwise
        // MSVC will complain about the flexible array member. :(
        let mut state = DFA_State::new();
        state.inst_ = inst;
        state.ninst_ = ninst;
        state.flag_ = flag;
        let it = raw_hash_set_3b56::find_State_ptr(&raw mut (*this).state_cache_.base, &&raw mut state);
        if container_internal_op_ne_iterator_ref_iterator_ref_c0f7f::<
            FlatHashSetPolicy<*mut DFA_State>,
            DFA_StateHash,
            DFA_StateEqual,
            *mut DFA_State,
        >(&raw const it, &raw_hash_set_3b56::end::<*mut DFA_State>(&raw mut (*this).state_cache_.base))
        {
            if ExtraDebug {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c" -cached-> %s\n".as_ptr()),
                        {
                            Self::DumpState(
                                t_1.p(),
                                *raw_hash_set_3b56_iterator::container_internal_op_deref_const_bc31f(&raw const it),
                            );
                            t_1.live()
                        },
                    );
                }
            }
            return *raw_hash_set_3b56_iterator::container_internal_op_deref_const_bc31f(&raw const it);
        }
        // Must have enough memory for new state.
        // In addition to what we're going to allocate,
        // the state cache hash table seems to incur about 18 bytes per
        // State*. Worst case for non-small sets is it being half full, where each
        // value present takes up 1 byte hash sample plus the pointer itself.
        let kStateCacheOverhead: i32 = 18;
        let nnext = Prog::bytemap_range((*this).prog_).wrapping_add(1); // + 1 for kByteEndText slot
        let mem = size_of::<DFA_State>()
            .wrapping_add((nnext as usize).wrapping_mul(size_of::<__Cr_atomic_d8969<*mut DFA_State>>()))
            as i32;
        let instmem = ninst.wrapping_mul(size_of::<i32>() as i32);
        if (*this).mem_budget_ < mem.wrapping_add(instmem).wrapping_add(kStateCacheOverhead) as isize {
            (*this).mem_budget_ = -1;
            return std::ptr::null_mut::<DFA_State>();
        }
        (*this).mem_budget_ =
            (*this).mem_budget_.wrapping_sub(mem.wrapping_add(instmem).wrapping_add(kStateCacheOverhead) as isize);
        // Allocate new state along with room for next_ and inst_.
        // inst_ is stored separately since it's colder; this also
        // means that the States for a given DFA are the same size
        // class, so the allocator can hopefully pack them better.
        let space = allocator::<i8>::__Cr_allocate_usize_4c8a3(&mut rt::zeroed!(allocator<i8>), mem as usize);
        let s = rt::new_at(space as *mut DFA_State, DFA_State::new());
        rt::construct_array(&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>, nnext as usize, |e_4| {
            *e_4 = __Cr_atomic_d8969::<*mut DFA_State>::__Cr_new_4d469()
        });
        // Work around a unfortunate bug in older versions of libstdc++.
        // (https://gcc.gnu.org/bugzilla/show_bug.cgi?id=64658)
        for i in 0..nnext {
            rt::new_at(
                (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>).offset(i as isize),
                __Cr_atomic_d8969::<*mut DFA_State>::new_T(std::ptr::null_mut::<DFA_State>()),
            );
        }
        (*s).inst_ = allocator::<i32>::__Cr_allocate_usize_4c8a3(&mut rt::zeroed!(allocator<i32>), ninst as usize);
        (*s).inst_;
        rt::memmove((*s).inst_ as *mut rt::c_void, inst as *const rt::c_void, instmem as usize);
        (*s).ninst_ = ninst;
        (*s).flag_ = flag;
        if ExtraDebug {
            {
                rt::temp!(t_7, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c" -> %s\n".as_ptr()),
                    {
                        Self::DumpState(t_7.p(), s);
                        t_7.live()
                    },
                );
            }
        }
        // Put state in cache and return it.
        raw_hash_set_3b56::insert(&raw mut (*this).state_cache_.base, s);
        s
    }

    /// Clear the cache entirely.
    /// Must hold cache_mutex_.w or be in destructor.
    /// Clear the cache.  Must hold cache_mutex_.w or be in destructor.
    pub unsafe fn ClearCache(this: *mut Self) {
        let mut begin = raw_hash_set_3b56::begin(&raw mut (*this).state_cache_.base);
        let end = raw_hash_set_3b56::end::<*mut DFA_State>(&raw mut (*this).state_cache_.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_c0f7f::<
            FlatHashSetPolicy<*mut DFA_State>,
            DFA_StateHash,
            DFA_StateEqual,
            *mut DFA_State,
        >(&raw const begin, &raw const end)
        {
            let tmp = begin;
            raw_hash_set_3b56_iterator::op_inc(&raw mut begin);
            // Deallocate the instruction array, which is stored separately as above.
            allocator::<i32>::__Cr_deallocate_T_usize_9d1a1(
                &mut rt::zeroed!(allocator<i32>),
                (**raw_hash_set_3b56_iterator::container_internal_op_deref_const_bc31f(&raw const tmp)).inst_,
                (**raw_hash_set_3b56_iterator::container_internal_op_deref_const_bc31f(&raw const tmp)).ninst_ as usize,
            );
            // Deallocate the blob of memory that we allocated in DFA::CachedState().
            // We recompute mem in order to benefit from sized delete where possible.
            let nnext = Prog::bytemap_range((*this).prog_).wrapping_add(1); // + 1 for kByteEndText slot
            let mem = size_of::<DFA_State>()
                .wrapping_add((nnext as usize).wrapping_mul(size_of::<__Cr_atomic_d8969<*mut DFA_State>>()))
                as i32;
            allocator::<i8>::__Cr_deallocate_T_usize_9d1a1(
                &mut rt::zeroed!(allocator<i8>),
                *raw_hash_set_3b56_iterator::container_internal_op_deref_const_bc31f(&raw const tmp) as *mut i8,
                mem as usize,
            );
        }
        raw_hash_set_3b56::container_internal_clear_32d85(&raw mut (*this).state_cache_.base);
    }

    /// Converts a State into a Workq: the opposite of WorkqToCachedState.
    /// L >= mutex_
    /// Copies insts in state s to the work queue q.
    pub unsafe fn StateToWorkq(this: *mut Self, s: *mut DFA_State, q: *mut DFA_Workq) {
        DFA_Workq::clear(q);
        let mut i: i32 = 0;
        while i < (*s).ninst_ {
            if *(*s).inst_.offset(i as isize) == -1 {
                DFA_Workq::mark(q);
            } else if *(*s).inst_.offset(i as isize) == -2 {
                // Nothing after this is an instruction!
                break;
            } else {
                // Explore from the head of the list.
                Self::AddToQueue(this, q, *(*s).inst_.offset(i as isize), (*s).flag_ & Self::kFlagEmptyMask);
            }
            i = i.wrapping_add(1);
        }
    }

    /// Adds the instruction id to the Workq, following empty arrows
    /// according to flag.
    /// L >= mutex_
    /// Adds ip to the work queue, following empty arrows according to flag.
    pub unsafe fn AddToQueue(this: *mut Self, q: *mut DFA_Workq, mut id: i32, flag: u32) {
        // Use stack_ to hold our stack of instructions yet to process.
        // It was preallocated as follows:
        //   one entry per Capture;
        //   one entry per EmptyWidth; and
        //   one entry per Nop.
        // This reflects the maximum number of stack pushes that each can
        // perform. (Each instruction can be processed at most once.)
        // When using marks, we also added nmark == prog_->size().
        // (Otherwise, nmark == 0.)
        let stk = (*this).stack_.data();
        let mut nstk: i32 = 0;
        let v_1 = nstk;
        nstk = v_1.wrapping_add(1);
        *stk.offset(v_1 as isize) = id;
        'outer: while nstk > 0 {
            nstk = nstk.wrapping_sub(1);
            id = *stk.offset(nstk as isize);
            'Loop: loop {
                if id == -1 {
                    DFA_Workq::mark(q);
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
                if SparseSet::contains(q as *const SparseSet, id) {
                    continue 'outer;
                }
                DFA_Workq::insert_new(q, id);
                // Process instruction.
                let ip = Prog::inst((*this).prog_, id);
                match Prog_Inst::opcode(ip) {
                    // just save these on the queue
                    kInstByteRange | kInstMatch => 'switch: {
                        if Prog_Inst::last(ip) != 0 {
                            break 'switch;
                        }
                        id = id.wrapping_add(1);
                        continue 'Loop;
                    }
                    // DFA treats captures as no-ops.
                    kInstCapture | kInstNop => {
                        if Prog_Inst::last(ip) == 0 {
                            let v_3 = nstk;
                            nstk = v_3.wrapping_add(1);
                            *stk.offset(v_3 as isize) = id.wrapping_add(1);
                        }
                        // If this instruction is the [00-FF]* loop at the beginning of
                        // a leftmost-longest unanchored search, separate with a Mark so
                        // that future threads (which will start farther to the right in
                        // the input string) are lower priority than current threads.
                        if Prog_Inst::opcode(ip) == kInstNop
                            && DFA_Workq::maxmark(q) > 0
                            && id == Prog::start_unanchored((*this).prog_)
                            && id != Prog::start((*this).prog_)
                        {
                            let v_4 = nstk;
                            nstk = v_4.wrapping_add(1);
                            *stk.offset(v_4 as isize) = -1;
                        }
                        id = Prog_Inst::out(ip);
                        continue;
                    }
                    kInstAltMatch => {
                        id = id.wrapping_add(1);
                        continue;
                    }
                    kInstEmptyWidth => 'switch: {
                        if Prog_Inst::last(ip) == 0 {
                            let v_5 = nstk;
                            nstk = v_5.wrapping_add(1);
                            *stk.offset(v_5 as isize) = id.wrapping_add(1);
                        }
                        // Continue on if we have all the right flag bits.
                        if (Prog_Inst::empty(ip) & !flag) != 0 {
                            break 'switch;
                        }
                        id = Prog_Inst::out(ip);
                        continue 'Loop;
                    }
                    _ => {
                        rt::temp!(t_2, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_2.p(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            878,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                            LogMessage::op_shl_i8_array_ref::<19>(
                                LogMessage::InternalStream(t_2.live()),
                                c"unhandled opcode: ".as_ptr() as *const [i8; 19],
                            ),
                            &Prog_Inst::opcode(ip),
                        ));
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
    /// L >= mutex_
    /// Runs the work queue, processing the empty strings indicated by flag.
    /// For example, flag == kEmptyBeginLine|kEmptyEndLine means to match
    /// both ^ and $.  It is important that callers pass all flags at once:
    /// processing both ^ and $ is not the same as first processing only ^
    /// and then processing only $.  Doing the two-step sequence won't match
    /// ^$^$^$ but processing ^ and $ simultaneously will (and is the behavior
    /// exhibited by existing implementations).
    pub unsafe fn RunWorkqOnEmptyString(this: *mut Self, oldq: *mut DFA_Workq, newq: *mut DFA_Workq, flag: u32) {
        DFA_Workq::clear(newq);
        let mut i = SparseSet::begin(oldq as *mut SparseSet);
        while i != SparseSet::end(oldq as *mut SparseSet) {
            if DFA_Workq::is_mark(oldq, *i) {
                Self::AddToQueue(this, newq, -1, flag);
            } else {
                Self::AddToQueue(this, newq, *i, flag);
            }
            i = i.add(1);
        }
    }

    /// Runs a Workq on a given byte followed by a set of empty-string flags,
    /// producing a new Workq in nq.  If a match instruction is encountered,
    /// sets *ismatch to true.
    /// L >= mutex_
    /// Runs the work queue, processing the single byte c followed by any empty
    /// strings indicated by flag.  For example, c == 'a' and flag == kEmptyEndLine,
    /// means to match c$.  Sets the bool *ismatch to true if the end of the
    /// regular expression program has been reached (the regexp has matched).
    pub unsafe fn RunWorkqOnByte(
        this: *mut Self,
        oldq: *mut DFA_Workq,
        newq: *mut DFA_Workq,
        c: i32,
        flag: u32,
        ismatch: *mut bool,
    ) {
        // mutex_.AssertHeld();

        DFA_Workq::clear(newq);
        let mut i = SparseSet::begin(oldq as *mut SparseSet);
        while i != SparseSet::end(oldq as *mut SparseSet) {
            'next: {
                if DFA_Workq::is_mark(oldq, *i) {
                    if *ismatch {
                        return;
                    }
                    DFA_Workq::mark(newq);
                    break 'next;
                }
                let id = *i;
                let mut ip = Prog::inst((*this).prog_, id);
                match Prog_Inst::opcode(ip) {
                    // never succeeds
                    // already followed
                    // already followed
                    // already followed
                    // already followed
                    kInstFail | kInstCapture | kInstNop | kInstAltMatch | kInstEmptyWidth => {}
                    // can follow if c is in range
                    kInstByteRange => 'switch: {
                        if !Prog_Inst::Matches(ip, c) {
                            break 'switch;
                        }
                        Self::AddToQueue(this, newq, Prog_Inst::out(ip), flag);
                        if Prog_Inst::hint(ip) != 0 {
                            // We have a hint, but we must cancel out the
                            // increment that will occur after the break.
                            i = i.offset(Prog_Inst::hint(ip).wrapping_sub(1) as isize);
                        } else {
                            // We have no hint, so we must find the end
                            // of the current list and then skip to it.
                            let ip0 = ip;
                            while Prog_Inst::last(ip) == 0 {
                                ip = ip.add(1);
                            }
                            i = i.offset(rt::ptr_diff(ip, ip0));
                        }
                    }
                    kInstMatch => 'switch: {
                        if Prog::anchor_end((*this).prog_)
                            && c != Self::kByteEndText as i32
                            && (*this).kind_ != Prog::kManyMatch
                        {
                            break 'switch;
                        }
                        *ismatch = true;
                        if (*this).kind_ == Prog::kFirstMatch {
                            // Can stop processing work queue since we found a match.
                            return;
                        }
                    }
                    _ => {
                        rt::temp!(t_1, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_1.p(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            967,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                            LogMessage::op_shl_i8_array_ref::<19>(
                                LogMessage::InternalStream(t_1.live()),
                                c"unhandled opcode: ".as_ptr() as *const [i8; 19],
                            ),
                            &Prog_Inst::opcode(ip),
                        ));
                    }
                }
            }
            i = i.add(1);
        }
        if ExtraDebug {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                FPrintF_string_i32_u32_string_bool(
                    *stderr.p(),
                    &FormatSpecTemplate_524292_655355_777d::new(c"%s on %d[%#x] -> %s [%d]\n".as_ptr()),
                    {
                        Self::DumpWorkq(t_2.p(), oldq);
                        t_2.live()
                    },
                    &raw const c,
                    &raw const flag,
                    {
                        Self::DumpWorkq(t_3.p(), newq);
                        t_3.live()
                    },
                    ismatch,
                );
            }
        }
    }

    /// Runs a State on a given byte, returning the next state.
    /// cache_mutex_.r <= L < mutex_
    /// Processes input byte c in state, returning new state.
    /// Caller does not hold mutex.
    pub unsafe fn RunStateOnByteUnlocked(this: *mut Self, state: *mut DFA_State, c: i32) -> *mut DFA_State {
        // Keep only one RunStateOnByte going
        // even if the DFA is being run by multiple threads.
        rt::local!(l, MutexLock);
        MutexLock::ctor(l, &raw mut (*this).mutex_);
        let _l = rt::guard(l);
        Self::RunStateOnByte(this, state, c)
    }

    /// L >= mutex_
    /// Processes input byte c in state, returning new state.
    pub unsafe fn RunStateOnByte(this: *mut Self, state: *mut DFA_State, c: i32) -> *mut DFA_State {
        // mutex_.AssertHeld();

        if state <= 2usize as *mut DFA_State {
            if state == 2usize as *mut DFA_State {
                // It is convenient for routines like PossibleMatchRange
                // if we implement RunStateOnByte for FullMatchState:
                // once you get into this state you never get out,
                // so it's pretty easy.
                return 2usize as *mut DFA_State;
            }
            if state == 1usize as *mut DFA_State {
                {
                    rt::temp!(t_1, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_1.p(),
                        c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                        1035,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<28>(
                        LogMessage::InternalStream(t_1.live()),
                        c"DeadState in RunStateOnByte".as_ptr() as *const [i8; 28],
                    ));
                }
                return std::ptr::null_mut::<DFA_State>();
            }
            if state.is_null() {
                {
                    rt::temp!(t_2, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_2.p(),
                        c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                        1039,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<29>(
                        LogMessage::InternalStream(t_2.live()),
                        c"NULL state in RunStateOnByte".as_ptr() as *const [i8; 29],
                    ));
                }
                return std::ptr::null_mut::<DFA_State>();
            }
            {
                rt::temp!(t_3, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_3.p(),
                    c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                    1042,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<43>(
                    LogMessage::InternalStream(t_3.live()),
                    c"Unexpected special state in RunStateOnByte".as_ptr() as *const [i8; 43],
                ));
            }
            return std::ptr::null_mut::<DFA_State>();
        }
        // If someone else already computed this, return it.
        let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            (&raw mut (*state).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>).offset(Self::ByteMap(this, c) as isize)
                as *const __atomic_base_State_ptr_0,
            memory_order_relaxed,
        );
        if !ns.is_null() {
            return ns;
        }
        // Convert state into Workq.
        Self::StateToWorkq(this, state, (*this).q0_);
        // Flags marking the kinds of empty-width things (^ $ etc)
        // around this byte.  Before the byte we have the flags recorded
        // in the State structure itself.  After the byte we have
        // nothing yet (but that will change: read on).
        let needflag = (*state).flag_.wrapping_shr(Self::kFlagNeedShift);
        let mut beforeflag = (*state).flag_ & Self::kFlagEmptyMask;
        let oldbeforeflag = beforeflag;
        let mut afterflag: u32 = 0;
        if c == b'\n' as i32 {
            // Insert implicit $ and ^ around \n
            beforeflag |= kEmptyEndLine;
            afterflag |= kEmptyBeginLine;
        }
        if c == Self::kByteEndText as i32 {
            // Insert implicit $ and \z before the fake "end text" byte.
            beforeflag |= kEmptyEndLine | kEmptyEndText;
        }
        // The state flag kFlagLastWord says whether the last
        // byte processed was a word character.  Use that info to
        // insert empty-width (non-)word boundaries.
        let islastword = ((*state).flag_ & Self::kFlagLastWord) != 0;
        let isword = c != Self::kByteEndText as i32 && Prog::IsWordChar(c as u8);
        if isword == islastword {
            beforeflag |= kEmptyNonWordBoundary;
        } else {
            beforeflag |= kEmptyWordBoundary;
        }
        // Okay, finally ready to run.
        // Only useful to rerun on empty string if there are new, useful flags.
        if (beforeflag & !oldbeforeflag & needflag) != 0 {
            Self::RunWorkqOnEmptyString(this, (*this).q0_, (*this).q1_, beforeflag);
            __Cr_swap_T_T_41_4e003::<*mut DFA_Workq>(&raw mut (*this).q0_, &raw mut (*this).q1_);
        }
        let mut ismatch = false;
        Self::RunWorkqOnByte(this, (*this).q0_, (*this).q1_, c, afterflag, &raw mut ismatch);
        __Cr_swap_T_T_41_4e003::<*mut DFA_Workq>(&raw mut (*this).q0_, &raw mut (*this).q1_);
        // Save afterflag along with ismatch and isword in new state.
        let mut flag = afterflag;
        if ismatch {
            flag |= Self::kFlagMatch;
        }
        if isword {
            flag |= Self::kFlagLastWord;
        }
        if ismatch && (*this).kind_ == Prog::kManyMatch {
            ns = Self::WorkqToCachedState(this, (*this).q0_, (*this).q1_, flag);
        } else {
            ns = Self::WorkqToCachedState(this, (*this).q0_, std::ptr::null_mut::<DFA_Workq>(), flag);
        }
        // Flush ns before linking to it.
        // Write barrier before updating state->next_ so that the
        // main search loop can proceed without any locking, for speed.
        // (Otherwise it would need one mutex operation per input byte.)
        __atomic_base_State_ptr_0::store(
            (&raw mut (*state).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>).offset(Self::ByteMap(this, c) as isize)
                as *mut __atomic_base_State_ptr_0,
            ns,
            memory_order_release,
        );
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
pub struct DFA_RWLocker {
    pub mu_: *mut Mutex,
    pub writing_: bool,
}

impl rt::Destroy for DFA_RWLocker {
    #[inline(always)]
    unsafe fn destroy(this: *mut DFA_RWLocker) { DFA_RWLocker::dtor(this) }
}

impl DFA_RWLocker {
    pub unsafe fn ctor(this: *mut Self, mu: *mut Mutex) {
        (*this).mu_ = mu;
        (*this).writing_ = false;
        lock_shared((*this).mu_);
    }

    /// If the lock is only held for reading right now,
    /// drop the read lock and re-acquire for writing.
    /// Subsequent calls to LockForWriting are no-ops.
    /// Notice that the lock is *released* temporarily.
    /// This function is marked as ABSL_NO_THREAD_SAFETY_ANALYSIS because
    /// the annotations don't support lock upgrade.
    pub unsafe fn LockForWriting(this: *mut Self) {
        if !(*this).writing_ {
            unlock_shared((*this).mu_);
            absl_lock((*this).mu_);
            (*this).writing_ = true;
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).writing_ {
            unlock_shared((*this).mu_);
        } else {
            absl_unlock((*this).mu_);
        }
    }
}

impl DFA {
    // When the DFA's State cache fills, we discard all the states in the
    // cache and start over.  Many threads can be using and adding to the
    // cache at the same time, so we synchronize using the cache_mutex_
    // to keep from stepping on other threads.  Specifically, all the
    // threads using the current cache hold cache_mutex_ for reading.
    // When a thread decides to flush the cache, it drops cache_mutex_
    // and then re-acquires it for writing.  That ensures there are no
    // other threads accessing the cache anymore.  The rest of the search
    // runs holding cache_mutex_ for writing, avoiding any contention
    // with or cache pollution caused by other threads.

    /// Resets the DFA State cache, flushing all saved State* information.
    /// Releases and reacquires cache_mutex_ via cache_lock, so any
    /// State* existing before the call are not valid after the call.
    /// Use a StateSaver to preserve important states across the call.
    /// cache_mutex_.r <= L < mutex_
    /// After: cache_mutex_.w <= L < mutex_
    pub unsafe fn ResetCache(this: *mut Self, cache_lock: *mut DFA_RWLocker) {
        // Re-acquire the cache_mutex_ for writing (exclusive use).
        DFA_RWLocker::LockForWriting(cache_lock);
        rt::known(GetDFAStateCacheResetHook())(&DFAStateCacheReset {
            state_budget: (*this).state_budget_,
            state_cache_size: raw_hash_set_3b56::size(&raw const (*this).state_cache_.base),
        });
        // Clear the cache, reset the memory budget.
        for i in 0..Self::kMaxStart as i32 {
            __atomic_base_State_ptr_0::store(
                &raw mut (*(&raw mut (*this).start_ as *mut DFA_StartInfo).offset(i as isize)).start.base,
                std::ptr::null_mut::<DFA_State>(),
                memory_order_relaxed,
            );
        }
        Self::ClearCache(this);
        (*this).mem_budget_ = (*this).state_budget_;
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
//   ResetCache(cache_lock);
//   s = saver.Restore();
//
// The saver should always have room in the cache to re-create the state,
// because resetting the cache locks out all other threads, and the cache
// is known to have room for at least a couple states (otherwise the DFA
// constructor fails).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFA_StateSaver {
    /// the DFA to use
    pub dfa_: *mut DFA,
    /// saved info from State
    pub inst_: *mut i32,
    pub ninst_: i32,
    pub flag_: u32,
    /// whether original state was special
    pub is_special_: bool,
    /// if is_special_, the original state
    pub special_: *mut DFA_State,
}

impl rt::Destroy for DFA_StateSaver {
    #[inline(always)]
    unsafe fn destroy(this: *mut DFA_StateSaver) { DFA_StateSaver::dtor(this) }
}

impl DFA_StateSaver {
    pub unsafe fn ctor(this: *mut Self, dfa: *mut DFA, state: *mut DFA_State) {
        (*this).dfa_ = dfa;
        if state <= 2usize as *mut DFA_State {
            (*this).inst_ = std::ptr::null_mut::<i32>();
            (*this).ninst_ = 0;
            (*this).flag_ = 0;
            (*this).is_special_ = true;
            (*this).special_ = state;
            return;
        }
        (*this).is_special_ = false;
        (*this).special_ = std::ptr::null_mut::<DFA_State>();
        (*this).flag_ = (*state).flag_;
        (*this).ninst_ = (*state).ninst_;
        (*this).inst_ = rt::operator_new(rt::array_size::<i32>((*this).ninst_ as usize, 0)) as *mut i32;
        rt::memmove(
            (*this).inst_ as *mut rt::c_void,
            (*state).inst_ as *const rt::c_void,
            ((*this).ninst_ as usize).wrapping_mul(size_of::<i32>()),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).is_special_ {
            if !(*this).inst_.is_null() {
                rt::operator_delete((*this).inst_ as *mut rt::c_void);
            }
        }
    }

    /// Recreates and returns a state equivalent to the
    /// original state passed to the constructor.
    /// Returns NULL if the cache has filled, but
    /// since the DFA guarantees to have room in the cache
    /// for a couple states, should never return NULL
    /// if used right after ResetCache.
    pub unsafe fn Restore(this: *mut Self) -> *mut DFA_State {
        if (*this).is_special_ {
            return (*this).special_;
        }
        rt::local!(l, MutexLock);
        MutexLock::ctor(l, &raw mut (*(*this).dfa_).mutex_);
        let _l = rt::guard(l);
        let s = DFA::CachedState((*this).dfa_, (*this).inst_, (*this).ninst_, (*this).flag_);
        if s.is_null() {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                    1273,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<36>(
                    LogMessage::InternalStream(t_1.live()),
                    c"StateSaver failed to restore state.".as_ptr() as *const [i8; 36],
                ));
            }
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
    // fully explored.  In this case, RunStateOnByte must be invoked to
    // determine the next state, which is cached in s->next[c] to save
    // future effort.  An alternative reason for s->next[c] to be null is
    // that the DFA has reached a so-called "dead state", in which any match
    // is no longer possible.  In this case RunStateOnByte will return NULL
    // and the processing of the string can stop early.
    //
    // Second, a 256-element pointer array for s->next_ makes each State
    // quite large (2kB on 64-bit machines).  Instead, dfa->bytemap_[]
    // maps from bytes to "byte classes" and then next_ only needs to have
    // as many pointers as there are byte classes.  A byte class is simply a
    // range of bytes that the regexp never distinguishes between.
    // A regexp looking for a[abc] would have four byte ranges -- 0 to 'a'-1,
    // 'a', 'b' to 'c', and 'c' to 0xFF.  The bytemap slows us a little bit
    // but in exchange we typically cut the size of a State (and thus our
    // memory footprint) by about 5-10x.  The comments still refer to
    // s->next[c] for simplicity, but code should refer to s->next_[bytemap_[c]].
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
    /// cache_mutex_.r <= L < mutex_
    /// Might unlock and relock cache_mutex_ via params->cache_lock.
    /// The generic search loop.  Searches text for a match, returning
    /// the pointer to the end of the chosen match, or NULL if no match.
    /// The bools are equal to the same-named variables in params, but
    /// making them function arguments lets the inliner specialize
    /// this function to each combination (see two paragraphs above).
    #[inline]
    pub unsafe fn InlinedSearchLoop_0_0_0(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        let mut start = (*params).start;
        let bp = BytePtr((*params).text.data() as *const rt::c_void); // start of text
        let mut p = bp; // text scanning point
        let mut ep = BytePtr((*params).text.data().add((*params).text.size()) as *const rt::c_void); // end of text
        let mut resetp: *const u8 = std::ptr::null::<u8>(); // p at last cache reset
        __Cr_swap_T_T_41_4e003::<*const u8>(&raw mut p, &raw mut ep);
        let bytemap = Prog::bytemap((*this).prog_);
        let mut lastmatch: *const u8 = std::ptr::null::<u8>(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if ExtraDebug {
            {
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@stx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_1.p(), s);
                        t_1.live()
                    },
                );
            }
        }
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @stx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_2.p(), s);
                            t_2.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        while p != ep {
            if ExtraDebug {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    FPrintF_isize_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"@%d: %s\n".as_ptr()),
                        &rt::ptr_diff(p, bp),
                        {
                            Self::DumpState(t_3.p(), s);
                            t_3.live()
                        },
                    );
                }
            }
            p = p.sub(1);
            let c = *p as i32;
            // Note that multiple threads might be consulting
            // s->next_[bytemap[c]] simultaneously.
            // RunStateOnByte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call RunStateOnByteUnlocked).
            // RunStateOnByte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not ByteMap() here, because
            // c is known to be an actual byte and not kByteEndText.

            let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
                (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                    .offset(*bytemap.offset(c as isize) as isize) as *const __atomic_base_State_ptr_0,
                memory_order_acquire,
            );
            if ns.is_null() {
                ns = Self::RunStateOnByteUnlocked(this, s, c);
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
                    if *dfa_should_bail_when_slow.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_3b56::size(&raw const (*this).state_cache_.base))
                        && (*this).kind_ != Prog::kManyMatch
                    {
                        (*params).failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::local!(save_start, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_start, this, start);
                    let _save_start = rt::guard(save_start);
                    rt::local!(save_s, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_s, this, s);
                    let _save_s = rt::guard(save_s);
                    // Discard all the States in the cache.
                    Self::ResetCache(this, (*params).cache_lock);
                    // Restore start and s so we can continue.
                    start = DFA_StateSaver::Restore(save_start);
                    if start.is_null()
                        || ({
                            s = DFA_StateSaver::Restore(save_s);
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        (*params).failed = true;
                        return false;
                    }
                    ns = Self::RunStateOnByteUnlocked(this, s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t_4, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_4.p(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<47>(
                                LogMessage::InternalStream(t_4.live()),
                                c"RunStateOnByteUnlocked failed after ResetCache".as_ptr() as *const [i8; 47],
                            ));
                        }
                        (*params).failed = true;
                        return false;
                    }
                }
            }
            if ns <= 2usize as *mut DFA_State {
                if ns == 1usize as *mut DFA_State {
                    (*params).ep = lastmatch as *const i8;
                    return matched;
                }
                // FullMatchState
                (*params).ep = ep as *const i8;
                return true;
            }
            s = ns;
            if DFA_State::IsMatch(s) {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.add(1);
                if ExtraDebug {
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        FPrintF_isize_string(
                            *stderr.p(),
                            &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(
                                c"match @%d! [%s]\n".as_ptr(),
                            ),
                            &rt::ptr_diff(lastmatch, bp),
                            {
                                Self::DumpState(t_5.p(), s);
                                t_5.live()
                            },
                        );
                    }
                }
                if !(*params).matches.is_null() {
                    let mut i = (*s).ninst_.wrapping_sub(1);
                    while i >= 0 {
                        let id = *(*s).inst_.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        SparseSet::insert((*params).matches, id);
                        i = i.wrapping_sub(1);
                    }
                }
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if ExtraDebug {
            {
                rt::temp!(t_6, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@etx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_6.p(), s);
                        t_6.live()
                    },
                );
            }
        }
        let lastbyte: i32 = if BeginPtr((*params).text) == BeginPtr((*params).context) {
            Self::kByteEndText as i32
        } else {
            *BeginPtr((*params).text).offset(-1) as i32 & 0xFF
        };
        let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                .offset(Self::ByteMap(this, lastbyte) as isize) as *const __atomic_base_State_ptr_0,
            memory_order_acquire,
        );
        if ns.is_null() {
            ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
            if ns.is_null() {
                rt::local!(save_s, DFA_StateSaver);
                DFA_StateSaver::ctor(save_s, this, s);
                let _save_s_2 = rt::guard(save_s);
                Self::ResetCache(this, (*params).cache_lock);
                s = DFA_StateSaver::Restore(save_s);
                if s.is_null() {
                    (*params).failed = true;
                    return false;
                }
                ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t_7, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_7.p(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                            LogMessage::InternalStream(t_7.live()),
                            c"RunStateOnByteUnlocked failed after Reset".as_ptr() as *const [i8; 42],
                        ));
                    }
                    (*params).failed = true;
                    return false;
                }
            }
        }
        if ns <= 2usize as *mut DFA_State {
            if ns == 1usize as *mut DFA_State {
                (*params).ep = lastmatch as *const i8;
                return matched;
            }
            // FullMatchState
            (*params).ep = ep as *const i8;
            return true;
        }
        s = ns;
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @etx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_8.p(), s);
                            t_8.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        (*params).ep = lastmatch as *const i8;
        matched
    }

    #[inline]
    pub unsafe fn InlinedSearchLoop_0_0_1(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        let mut start = (*params).start;
        let bp = BytePtr((*params).text.data() as *const rt::c_void); // start of text
        let mut p = bp; // text scanning point
        let ep = BytePtr((*params).text.data().add((*params).text.size()) as *const rt::c_void); // end of text
        let mut resetp: *const u8 = std::ptr::null::<u8>(); // p at last cache reset
        let bytemap = Prog::bytemap((*this).prog_);
        let mut lastmatch: *const u8 = std::ptr::null::<u8>(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if ExtraDebug {
            {
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@stx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_1.p(), s);
                        t_1.live()
                    },
                );
            }
        }
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @stx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_2.p(), s);
                            t_2.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        while p != ep {
            if ExtraDebug {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    FPrintF_isize_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"@%d: %s\n".as_ptr()),
                        &rt::ptr_diff(p, bp),
                        {
                            Self::DumpState(t_3.p(), s);
                            t_3.live()
                        },
                    );
                }
            }
            let v_4 = p;
            p = v_4.add(1);
            let c = *v_4 as i32;
            // Note that multiple threads might be consulting
            // s->next_[bytemap[c]] simultaneously.
            // RunStateOnByte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call RunStateOnByteUnlocked).
            // RunStateOnByte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not ByteMap() here, because
            // c is known to be an actual byte and not kByteEndText.

            let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
                (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                    .offset(*bytemap.offset(c as isize) as isize) as *const __atomic_base_State_ptr_0,
                memory_order_acquire,
            );
            if ns.is_null() {
                ns = Self::RunStateOnByteUnlocked(this, s, c);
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
                    if *dfa_should_bail_when_slow.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_3b56::size(&raw const (*this).state_cache_.base))
                        && (*this).kind_ != Prog::kManyMatch
                    {
                        (*params).failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::local!(save_start, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_start, this, start);
                    let _save_start = rt::guard(save_start);
                    rt::local!(save_s, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_s, this, s);
                    let _save_s = rt::guard(save_s);
                    // Discard all the States in the cache.
                    Self::ResetCache(this, (*params).cache_lock);
                    // Restore start and s so we can continue.
                    start = DFA_StateSaver::Restore(save_start);
                    if start.is_null()
                        || ({
                            s = DFA_StateSaver::Restore(save_s);
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        (*params).failed = true;
                        return false;
                    }
                    ns = Self::RunStateOnByteUnlocked(this, s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t_5, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_5.p(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<47>(
                                LogMessage::InternalStream(t_5.live()),
                                c"RunStateOnByteUnlocked failed after ResetCache".as_ptr() as *const [i8; 47],
                            ));
                        }
                        (*params).failed = true;
                        return false;
                    }
                }
            }
            if ns <= 2usize as *mut DFA_State {
                if ns == 1usize as *mut DFA_State {
                    (*params).ep = lastmatch as *const i8;
                    return matched;
                }
                // FullMatchState
                (*params).ep = ep as *const i8;
                return true;
            }
            s = ns;
            if DFA_State::IsMatch(s) {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.sub(1);
                if ExtraDebug {
                    {
                        rt::temp!(t_6, basic_string<i8>);
                        FPrintF_isize_string(
                            *stderr.p(),
                            &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(
                                c"match @%d! [%s]\n".as_ptr(),
                            ),
                            &rt::ptr_diff(lastmatch, bp),
                            {
                                Self::DumpState(t_6.p(), s);
                                t_6.live()
                            },
                        );
                    }
                }
                if !(*params).matches.is_null() {
                    let mut i = (*s).ninst_.wrapping_sub(1);
                    while i >= 0 {
                        let id = *(*s).inst_.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        SparseSet::insert((*params).matches, id);
                        i = i.wrapping_sub(1);
                    }
                }
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if ExtraDebug {
            {
                rt::temp!(t_7, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@etx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_7.p(), s);
                        t_7.live()
                    },
                );
            }
        }
        let lastbyte: i32 = if EndPtr((*params).text) == EndPtr((*params).context) {
            Self::kByteEndText as i32
        } else {
            *EndPtr((*params).text).add(0) as i32 & 0xFF
        };
        let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                .offset(Self::ByteMap(this, lastbyte) as isize) as *const __atomic_base_State_ptr_0,
            memory_order_acquire,
        );
        if ns.is_null() {
            ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
            if ns.is_null() {
                rt::local!(save_s, DFA_StateSaver);
                DFA_StateSaver::ctor(save_s, this, s);
                let _save_s_2 = rt::guard(save_s);
                Self::ResetCache(this, (*params).cache_lock);
                s = DFA_StateSaver::Restore(save_s);
                if s.is_null() {
                    (*params).failed = true;
                    return false;
                }
                ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t_8, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_8.p(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                            LogMessage::InternalStream(t_8.live()),
                            c"RunStateOnByteUnlocked failed after Reset".as_ptr() as *const [i8; 42],
                        ));
                    }
                    (*params).failed = true;
                    return false;
                }
            }
        }
        if ns <= 2usize as *mut DFA_State {
            if ns == 1usize as *mut DFA_State {
                (*params).ep = lastmatch as *const i8;
                return matched;
            }
            // FullMatchState
            (*params).ep = ep as *const i8;
            return true;
        }
        s = ns;
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_9, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @etx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_9.p(), s);
                            t_9.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        (*params).ep = lastmatch as *const i8;
        matched
    }

    #[inline]
    pub unsafe fn InlinedSearchLoop_0_1_0(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        let mut start = (*params).start;
        let bp = BytePtr((*params).text.data() as *const rt::c_void); // start of text
        let mut p = bp; // text scanning point
        let mut ep = BytePtr((*params).text.data().add((*params).text.size()) as *const rt::c_void); // end of text
        let mut resetp: *const u8 = std::ptr::null::<u8>(); // p at last cache reset
        __Cr_swap_T_T_41_4e003::<*const u8>(&raw mut p, &raw mut ep);
        let bytemap = Prog::bytemap((*this).prog_);
        let mut lastmatch: *const u8 = std::ptr::null::<u8>(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if ExtraDebug {
            {
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@stx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_1.p(), s);
                        t_1.live()
                    },
                );
            }
        }
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @stx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_2.p(), s);
                            t_2.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
            (*params).ep = lastmatch as *const i8;
            return true;
        }
        while p != ep {
            if ExtraDebug {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    FPrintF_isize_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"@%d: %s\n".as_ptr()),
                        &rt::ptr_diff(p, bp),
                        {
                            Self::DumpState(t_3.p(), s);
                            t_3.live()
                        },
                    );
                }
            }
            p = p.sub(1);
            let c = *p as i32;
            // Note that multiple threads might be consulting
            // s->next_[bytemap[c]] simultaneously.
            // RunStateOnByte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call RunStateOnByteUnlocked).
            // RunStateOnByte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not ByteMap() here, because
            // c is known to be an actual byte and not kByteEndText.

            let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
                (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                    .offset(*bytemap.offset(c as isize) as isize) as *const __atomic_base_State_ptr_0,
                memory_order_acquire,
            );
            if ns.is_null() {
                ns = Self::RunStateOnByteUnlocked(this, s, c);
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
                    if *dfa_should_bail_when_slow.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_3b56::size(&raw const (*this).state_cache_.base))
                        && (*this).kind_ != Prog::kManyMatch
                    {
                        (*params).failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::local!(save_start, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_start, this, start);
                    let _save_start = rt::guard(save_start);
                    rt::local!(save_s, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_s, this, s);
                    let _save_s = rt::guard(save_s);
                    // Discard all the States in the cache.
                    Self::ResetCache(this, (*params).cache_lock);
                    // Restore start and s so we can continue.
                    start = DFA_StateSaver::Restore(save_start);
                    if start.is_null()
                        || ({
                            s = DFA_StateSaver::Restore(save_s);
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        (*params).failed = true;
                        return false;
                    }
                    ns = Self::RunStateOnByteUnlocked(this, s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t_4, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_4.p(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<47>(
                                LogMessage::InternalStream(t_4.live()),
                                c"RunStateOnByteUnlocked failed after ResetCache".as_ptr() as *const [i8; 47],
                            ));
                        }
                        (*params).failed = true;
                        return false;
                    }
                }
            }
            if ns <= 2usize as *mut DFA_State {
                if ns == 1usize as *mut DFA_State {
                    (*params).ep = lastmatch as *const i8;
                    return matched;
                }
                // FullMatchState
                (*params).ep = ep as *const i8;
                return true;
            }
            s = ns;
            if DFA_State::IsMatch(s) {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.add(1);
                if ExtraDebug {
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        FPrintF_isize_string(
                            *stderr.p(),
                            &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(
                                c"match @%d! [%s]\n".as_ptr(),
                            ),
                            &rt::ptr_diff(lastmatch, bp),
                            {
                                Self::DumpState(t_5.p(), s);
                                t_5.live()
                            },
                        );
                    }
                }
                if !(*params).matches.is_null() {
                    let mut i = (*s).ninst_.wrapping_sub(1);
                    while i >= 0 {
                        let id = *(*s).inst_.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        SparseSet::insert((*params).matches, id);
                        i = i.wrapping_sub(1);
                    }
                }
                (*params).ep = lastmatch as *const i8;
                return true;
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if ExtraDebug {
            {
                rt::temp!(t_6, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@etx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_6.p(), s);
                        t_6.live()
                    },
                );
            }
        }
        let lastbyte: i32 = if BeginPtr((*params).text) == BeginPtr((*params).context) {
            Self::kByteEndText as i32
        } else {
            *BeginPtr((*params).text).offset(-1) as i32 & 0xFF
        };
        let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                .offset(Self::ByteMap(this, lastbyte) as isize) as *const __atomic_base_State_ptr_0,
            memory_order_acquire,
        );
        if ns.is_null() {
            ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
            if ns.is_null() {
                rt::local!(save_s, DFA_StateSaver);
                DFA_StateSaver::ctor(save_s, this, s);
                let _save_s_2 = rt::guard(save_s);
                Self::ResetCache(this, (*params).cache_lock);
                s = DFA_StateSaver::Restore(save_s);
                if s.is_null() {
                    (*params).failed = true;
                    return false;
                }
                ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t_7, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_7.p(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                            LogMessage::InternalStream(t_7.live()),
                            c"RunStateOnByteUnlocked failed after Reset".as_ptr() as *const [i8; 42],
                        ));
                    }
                    (*params).failed = true;
                    return false;
                }
            }
        }
        if ns <= 2usize as *mut DFA_State {
            if ns == 1usize as *mut DFA_State {
                (*params).ep = lastmatch as *const i8;
                return matched;
            }
            // FullMatchState
            (*params).ep = ep as *const i8;
            return true;
        }
        s = ns;
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @etx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_8.p(), s);
                            t_8.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        (*params).ep = lastmatch as *const i8;
        matched
    }

    #[inline]
    pub unsafe fn InlinedSearchLoop_0_1_1(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        let mut start = (*params).start;
        let bp = BytePtr((*params).text.data() as *const rt::c_void); // start of text
        let mut p = bp; // text scanning point
        let ep = BytePtr((*params).text.data().add((*params).text.size()) as *const rt::c_void); // end of text
        let mut resetp: *const u8 = std::ptr::null::<u8>(); // p at last cache reset
        let bytemap = Prog::bytemap((*this).prog_);
        let mut lastmatch: *const u8 = std::ptr::null::<u8>(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if ExtraDebug {
            {
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@stx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_1.p(), s);
                        t_1.live()
                    },
                );
            }
        }
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @stx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_2.p(), s);
                            t_2.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
            (*params).ep = lastmatch as *const i8;
            return true;
        }
        while p != ep {
            if ExtraDebug {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    FPrintF_isize_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"@%d: %s\n".as_ptr()),
                        &rt::ptr_diff(p, bp),
                        {
                            Self::DumpState(t_3.p(), s);
                            t_3.live()
                        },
                    );
                }
            }
            let v_4 = p;
            p = v_4.add(1);
            let c = *v_4 as i32;
            // Note that multiple threads might be consulting
            // s->next_[bytemap[c]] simultaneously.
            // RunStateOnByte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call RunStateOnByteUnlocked).
            // RunStateOnByte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not ByteMap() here, because
            // c is known to be an actual byte and not kByteEndText.

            let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
                (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                    .offset(*bytemap.offset(c as isize) as isize) as *const __atomic_base_State_ptr_0,
                memory_order_acquire,
            );
            if ns.is_null() {
                ns = Self::RunStateOnByteUnlocked(this, s, c);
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
                    if *dfa_should_bail_when_slow.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_3b56::size(&raw const (*this).state_cache_.base))
                        && (*this).kind_ != Prog::kManyMatch
                    {
                        (*params).failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::local!(save_start, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_start, this, start);
                    let _save_start = rt::guard(save_start);
                    rt::local!(save_s, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_s, this, s);
                    let _save_s = rt::guard(save_s);
                    // Discard all the States in the cache.
                    Self::ResetCache(this, (*params).cache_lock);
                    // Restore start and s so we can continue.
                    start = DFA_StateSaver::Restore(save_start);
                    if start.is_null()
                        || ({
                            s = DFA_StateSaver::Restore(save_s);
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        (*params).failed = true;
                        return false;
                    }
                    ns = Self::RunStateOnByteUnlocked(this, s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t_5, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_5.p(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<47>(
                                LogMessage::InternalStream(t_5.live()),
                                c"RunStateOnByteUnlocked failed after ResetCache".as_ptr() as *const [i8; 47],
                            ));
                        }
                        (*params).failed = true;
                        return false;
                    }
                }
            }
            if ns <= 2usize as *mut DFA_State {
                if ns == 1usize as *mut DFA_State {
                    (*params).ep = lastmatch as *const i8;
                    return matched;
                }
                // FullMatchState
                (*params).ep = ep as *const i8;
                return true;
            }
            s = ns;
            if DFA_State::IsMatch(s) {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.sub(1);
                if ExtraDebug {
                    {
                        rt::temp!(t_6, basic_string<i8>);
                        FPrintF_isize_string(
                            *stderr.p(),
                            &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(
                                c"match @%d! [%s]\n".as_ptr(),
                            ),
                            &rt::ptr_diff(lastmatch, bp),
                            {
                                Self::DumpState(t_6.p(), s);
                                t_6.live()
                            },
                        );
                    }
                }
                if !(*params).matches.is_null() {
                    let mut i = (*s).ninst_.wrapping_sub(1);
                    while i >= 0 {
                        let id = *(*s).inst_.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        SparseSet::insert((*params).matches, id);
                        i = i.wrapping_sub(1);
                    }
                }
                (*params).ep = lastmatch as *const i8;
                return true;
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if ExtraDebug {
            {
                rt::temp!(t_7, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@etx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_7.p(), s);
                        t_7.live()
                    },
                );
            }
        }
        let lastbyte: i32 = if EndPtr((*params).text) == EndPtr((*params).context) {
            Self::kByteEndText as i32
        } else {
            *EndPtr((*params).text).add(0) as i32 & 0xFF
        };
        let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                .offset(Self::ByteMap(this, lastbyte) as isize) as *const __atomic_base_State_ptr_0,
            memory_order_acquire,
        );
        if ns.is_null() {
            ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
            if ns.is_null() {
                rt::local!(save_s, DFA_StateSaver);
                DFA_StateSaver::ctor(save_s, this, s);
                let _save_s_2 = rt::guard(save_s);
                Self::ResetCache(this, (*params).cache_lock);
                s = DFA_StateSaver::Restore(save_s);
                if s.is_null() {
                    (*params).failed = true;
                    return false;
                }
                ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t_8, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_8.p(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                            LogMessage::InternalStream(t_8.live()),
                            c"RunStateOnByteUnlocked failed after Reset".as_ptr() as *const [i8; 42],
                        ));
                    }
                    (*params).failed = true;
                    return false;
                }
            }
        }
        if ns <= 2usize as *mut DFA_State {
            if ns == 1usize as *mut DFA_State {
                (*params).ep = lastmatch as *const i8;
                return matched;
            }
            // FullMatchState
            (*params).ep = ep as *const i8;
            return true;
        }
        s = ns;
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_9, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @etx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_9.p(), s);
                            t_9.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        (*params).ep = lastmatch as *const i8;
        matched
    }

    #[inline]
    pub unsafe fn InlinedSearchLoop_1_0_0(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        let mut start = (*params).start;
        let bp = BytePtr((*params).text.data() as *const rt::c_void); // start of text
        let mut p = bp; // text scanning point
        let mut ep = BytePtr((*params).text.data().add((*params).text.size()) as *const rt::c_void); // end of text
        let mut resetp: *const u8 = std::ptr::null::<u8>(); // p at last cache reset
        __Cr_swap_T_T_41_4e003::<*const u8>(&raw mut p, &raw mut ep);
        let bytemap = Prog::bytemap((*this).prog_);
        let mut lastmatch: *const u8 = std::ptr::null::<u8>(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if ExtraDebug {
            {
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@stx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_1.p(), s);
                        t_1.live()
                    },
                );
            }
        }
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @stx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_2.p(), s);
                            t_2.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        while p != ep {
            if ExtraDebug {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    FPrintF_isize_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"@%d: %s\n".as_ptr()),
                        &rt::ptr_diff(p, bp),
                        {
                            Self::DumpState(t_3.p(), s);
                            t_3.live()
                        },
                    );
                }
            }
            if s == start {
                // In start state, only way out is to find the prefix,
                // so we use prefix accel (e.g. memchr) to skip ahead.
                // If not found, we can skip to the end of the string.
                p = BytePtr(Prog::PrefixAccel((*this).prog_, p as *const rt::c_void, rt::ptr_diff(ep, p) as usize));
                if p.is_null() {
                    p = ep;
                    break;
                }
            }
            p = p.sub(1);
            let c = *p as i32;
            // Note that multiple threads might be consulting
            // s->next_[bytemap[c]] simultaneously.
            // RunStateOnByte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call RunStateOnByteUnlocked).
            // RunStateOnByte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not ByteMap() here, because
            // c is known to be an actual byte and not kByteEndText.

            let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
                (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                    .offset(*bytemap.offset(c as isize) as isize) as *const __atomic_base_State_ptr_0,
                memory_order_acquire,
            );
            if ns.is_null() {
                ns = Self::RunStateOnByteUnlocked(this, s, c);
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
                    if *dfa_should_bail_when_slow.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_3b56::size(&raw const (*this).state_cache_.base))
                        && (*this).kind_ != Prog::kManyMatch
                    {
                        (*params).failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::local!(save_start, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_start, this, start);
                    let _save_start = rt::guard(save_start);
                    rt::local!(save_s, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_s, this, s);
                    let _save_s = rt::guard(save_s);
                    // Discard all the States in the cache.
                    Self::ResetCache(this, (*params).cache_lock);
                    // Restore start and s so we can continue.
                    start = DFA_StateSaver::Restore(save_start);
                    if start.is_null()
                        || ({
                            s = DFA_StateSaver::Restore(save_s);
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        (*params).failed = true;
                        return false;
                    }
                    ns = Self::RunStateOnByteUnlocked(this, s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t_4, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_4.p(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<47>(
                                LogMessage::InternalStream(t_4.live()),
                                c"RunStateOnByteUnlocked failed after ResetCache".as_ptr() as *const [i8; 47],
                            ));
                        }
                        (*params).failed = true;
                        return false;
                    }
                }
            }
            if ns <= 2usize as *mut DFA_State {
                if ns == 1usize as *mut DFA_State {
                    (*params).ep = lastmatch as *const i8;
                    return matched;
                }
                // FullMatchState
                (*params).ep = ep as *const i8;
                return true;
            }
            s = ns;
            if DFA_State::IsMatch(s) {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.add(1);
                if ExtraDebug {
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        FPrintF_isize_string(
                            *stderr.p(),
                            &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(
                                c"match @%d! [%s]\n".as_ptr(),
                            ),
                            &rt::ptr_diff(lastmatch, bp),
                            {
                                Self::DumpState(t_5.p(), s);
                                t_5.live()
                            },
                        );
                    }
                }
                if !(*params).matches.is_null() {
                    let mut i = (*s).ninst_.wrapping_sub(1);
                    while i >= 0 {
                        let id = *(*s).inst_.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        SparseSet::insert((*params).matches, id);
                        i = i.wrapping_sub(1);
                    }
                }
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if ExtraDebug {
            {
                rt::temp!(t_6, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@etx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_6.p(), s);
                        t_6.live()
                    },
                );
            }
        }
        let lastbyte: i32 = if BeginPtr((*params).text) == BeginPtr((*params).context) {
            Self::kByteEndText as i32
        } else {
            *BeginPtr((*params).text).offset(-1) as i32 & 0xFF
        };
        let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                .offset(Self::ByteMap(this, lastbyte) as isize) as *const __atomic_base_State_ptr_0,
            memory_order_acquire,
        );
        if ns.is_null() {
            ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
            if ns.is_null() {
                rt::local!(save_s, DFA_StateSaver);
                DFA_StateSaver::ctor(save_s, this, s);
                let _save_s_2 = rt::guard(save_s);
                Self::ResetCache(this, (*params).cache_lock);
                s = DFA_StateSaver::Restore(save_s);
                if s.is_null() {
                    (*params).failed = true;
                    return false;
                }
                ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t_7, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_7.p(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                            LogMessage::InternalStream(t_7.live()),
                            c"RunStateOnByteUnlocked failed after Reset".as_ptr() as *const [i8; 42],
                        ));
                    }
                    (*params).failed = true;
                    return false;
                }
            }
        }
        if ns <= 2usize as *mut DFA_State {
            if ns == 1usize as *mut DFA_State {
                (*params).ep = lastmatch as *const i8;
                return matched;
            }
            // FullMatchState
            (*params).ep = ep as *const i8;
            return true;
        }
        s = ns;
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @etx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_8.p(), s);
                            t_8.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        (*params).ep = lastmatch as *const i8;
        matched
    }

    #[inline]
    pub unsafe fn InlinedSearchLoop_1_0_1(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        let mut start = (*params).start;
        let bp = BytePtr((*params).text.data() as *const rt::c_void); // start of text
        let mut p = bp; // text scanning point
        let ep = BytePtr((*params).text.data().add((*params).text.size()) as *const rt::c_void); // end of text
        let mut resetp: *const u8 = std::ptr::null::<u8>(); // p at last cache reset
        let bytemap = Prog::bytemap((*this).prog_);
        let mut lastmatch: *const u8 = std::ptr::null::<u8>(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if ExtraDebug {
            {
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@stx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_1.p(), s);
                        t_1.live()
                    },
                );
            }
        }
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @stx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_2.p(), s);
                            t_2.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        while p != ep {
            if ExtraDebug {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    FPrintF_isize_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"@%d: %s\n".as_ptr()),
                        &rt::ptr_diff(p, bp),
                        {
                            Self::DumpState(t_3.p(), s);
                            t_3.live()
                        },
                    );
                }
            }
            if s == start {
                // In start state, only way out is to find the prefix,
                // so we use prefix accel (e.g. memchr) to skip ahead.
                // If not found, we can skip to the end of the string.
                p = BytePtr(Prog::PrefixAccel((*this).prog_, p as *const rt::c_void, rt::ptr_diff(ep, p) as usize));
                if p.is_null() {
                    p = ep;
                    break;
                }
            }
            let v_4 = p;
            p = v_4.add(1);
            let c = *v_4 as i32;
            // Note that multiple threads might be consulting
            // s->next_[bytemap[c]] simultaneously.
            // RunStateOnByte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call RunStateOnByteUnlocked).
            // RunStateOnByte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not ByteMap() here, because
            // c is known to be an actual byte and not kByteEndText.

            let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
                (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                    .offset(*bytemap.offset(c as isize) as isize) as *const __atomic_base_State_ptr_0,
                memory_order_acquire,
            );
            if ns.is_null() {
                ns = Self::RunStateOnByteUnlocked(this, s, c);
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
                    if *dfa_should_bail_when_slow.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_3b56::size(&raw const (*this).state_cache_.base))
                        && (*this).kind_ != Prog::kManyMatch
                    {
                        (*params).failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::local!(save_start, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_start, this, start);
                    let _save_start = rt::guard(save_start);
                    rt::local!(save_s, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_s, this, s);
                    let _save_s = rt::guard(save_s);
                    // Discard all the States in the cache.
                    Self::ResetCache(this, (*params).cache_lock);
                    // Restore start and s so we can continue.
                    start = DFA_StateSaver::Restore(save_start);
                    if start.is_null()
                        || ({
                            s = DFA_StateSaver::Restore(save_s);
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        (*params).failed = true;
                        return false;
                    }
                    ns = Self::RunStateOnByteUnlocked(this, s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t_5, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_5.p(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<47>(
                                LogMessage::InternalStream(t_5.live()),
                                c"RunStateOnByteUnlocked failed after ResetCache".as_ptr() as *const [i8; 47],
                            ));
                        }
                        (*params).failed = true;
                        return false;
                    }
                }
            }
            if ns <= 2usize as *mut DFA_State {
                if ns == 1usize as *mut DFA_State {
                    (*params).ep = lastmatch as *const i8;
                    return matched;
                }
                // FullMatchState
                (*params).ep = ep as *const i8;
                return true;
            }
            s = ns;
            if DFA_State::IsMatch(s) {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.sub(1);
                if ExtraDebug {
                    {
                        rt::temp!(t_6, basic_string<i8>);
                        FPrintF_isize_string(
                            *stderr.p(),
                            &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(
                                c"match @%d! [%s]\n".as_ptr(),
                            ),
                            &rt::ptr_diff(lastmatch, bp),
                            {
                                Self::DumpState(t_6.p(), s);
                                t_6.live()
                            },
                        );
                    }
                }
                if !(*params).matches.is_null() {
                    let mut i = (*s).ninst_.wrapping_sub(1);
                    while i >= 0 {
                        let id = *(*s).inst_.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        SparseSet::insert((*params).matches, id);
                        i = i.wrapping_sub(1);
                    }
                }
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if ExtraDebug {
            {
                rt::temp!(t_7, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@etx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_7.p(), s);
                        t_7.live()
                    },
                );
            }
        }
        let lastbyte: i32 = if EndPtr((*params).text) == EndPtr((*params).context) {
            Self::kByteEndText as i32
        } else {
            *EndPtr((*params).text).add(0) as i32 & 0xFF
        };
        let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                .offset(Self::ByteMap(this, lastbyte) as isize) as *const __atomic_base_State_ptr_0,
            memory_order_acquire,
        );
        if ns.is_null() {
            ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
            if ns.is_null() {
                rt::local!(save_s, DFA_StateSaver);
                DFA_StateSaver::ctor(save_s, this, s);
                let _save_s_2 = rt::guard(save_s);
                Self::ResetCache(this, (*params).cache_lock);
                s = DFA_StateSaver::Restore(save_s);
                if s.is_null() {
                    (*params).failed = true;
                    return false;
                }
                ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t_8, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_8.p(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                            LogMessage::InternalStream(t_8.live()),
                            c"RunStateOnByteUnlocked failed after Reset".as_ptr() as *const [i8; 42],
                        ));
                    }
                    (*params).failed = true;
                    return false;
                }
            }
        }
        if ns <= 2usize as *mut DFA_State {
            if ns == 1usize as *mut DFA_State {
                (*params).ep = lastmatch as *const i8;
                return matched;
            }
            // FullMatchState
            (*params).ep = ep as *const i8;
            return true;
        }
        s = ns;
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_9, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @etx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_9.p(), s);
                            t_9.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        (*params).ep = lastmatch as *const i8;
        matched
    }

    #[inline]
    pub unsafe fn InlinedSearchLoop_1_1_0(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        let mut start = (*params).start;
        let bp = BytePtr((*params).text.data() as *const rt::c_void); // start of text
        let mut p = bp; // text scanning point
        let mut ep = BytePtr((*params).text.data().add((*params).text.size()) as *const rt::c_void); // end of text
        let mut resetp: *const u8 = std::ptr::null::<u8>(); // p at last cache reset
        __Cr_swap_T_T_41_4e003::<*const u8>(&raw mut p, &raw mut ep);
        let bytemap = Prog::bytemap((*this).prog_);
        let mut lastmatch: *const u8 = std::ptr::null::<u8>(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if ExtraDebug {
            {
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@stx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_1.p(), s);
                        t_1.live()
                    },
                );
            }
        }
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @stx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_2.p(), s);
                            t_2.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
            (*params).ep = lastmatch as *const i8;
            return true;
        }
        while p != ep {
            if ExtraDebug {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    FPrintF_isize_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"@%d: %s\n".as_ptr()),
                        &rt::ptr_diff(p, bp),
                        {
                            Self::DumpState(t_3.p(), s);
                            t_3.live()
                        },
                    );
                }
            }
            if s == start {
                // In start state, only way out is to find the prefix,
                // so we use prefix accel (e.g. memchr) to skip ahead.
                // If not found, we can skip to the end of the string.
                p = BytePtr(Prog::PrefixAccel((*this).prog_, p as *const rt::c_void, rt::ptr_diff(ep, p) as usize));
                if p.is_null() {
                    p = ep;
                    break;
                }
            }
            p = p.sub(1);
            let c = *p as i32;
            // Note that multiple threads might be consulting
            // s->next_[bytemap[c]] simultaneously.
            // RunStateOnByte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call RunStateOnByteUnlocked).
            // RunStateOnByte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not ByteMap() here, because
            // c is known to be an actual byte and not kByteEndText.

            let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
                (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                    .offset(*bytemap.offset(c as isize) as isize) as *const __atomic_base_State_ptr_0,
                memory_order_acquire,
            );
            if ns.is_null() {
                ns = Self::RunStateOnByteUnlocked(this, s, c);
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
                    if *dfa_should_bail_when_slow.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_3b56::size(&raw const (*this).state_cache_.base))
                        && (*this).kind_ != Prog::kManyMatch
                    {
                        (*params).failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::local!(save_start, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_start, this, start);
                    let _save_start = rt::guard(save_start);
                    rt::local!(save_s, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_s, this, s);
                    let _save_s = rt::guard(save_s);
                    // Discard all the States in the cache.
                    Self::ResetCache(this, (*params).cache_lock);
                    // Restore start and s so we can continue.
                    start = DFA_StateSaver::Restore(save_start);
                    if start.is_null()
                        || ({
                            s = DFA_StateSaver::Restore(save_s);
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        (*params).failed = true;
                        return false;
                    }
                    ns = Self::RunStateOnByteUnlocked(this, s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t_4, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_4.p(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<47>(
                                LogMessage::InternalStream(t_4.live()),
                                c"RunStateOnByteUnlocked failed after ResetCache".as_ptr() as *const [i8; 47],
                            ));
                        }
                        (*params).failed = true;
                        return false;
                    }
                }
            }
            if ns <= 2usize as *mut DFA_State {
                if ns == 1usize as *mut DFA_State {
                    (*params).ep = lastmatch as *const i8;
                    return matched;
                }
                // FullMatchState
                (*params).ep = ep as *const i8;
                return true;
            }
            s = ns;
            if DFA_State::IsMatch(s) {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.add(1);
                if ExtraDebug {
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        FPrintF_isize_string(
                            *stderr.p(),
                            &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(
                                c"match @%d! [%s]\n".as_ptr(),
                            ),
                            &rt::ptr_diff(lastmatch, bp),
                            {
                                Self::DumpState(t_5.p(), s);
                                t_5.live()
                            },
                        );
                    }
                }
                if !(*params).matches.is_null() {
                    let mut i = (*s).ninst_.wrapping_sub(1);
                    while i >= 0 {
                        let id = *(*s).inst_.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        SparseSet::insert((*params).matches, id);
                        i = i.wrapping_sub(1);
                    }
                }
                (*params).ep = lastmatch as *const i8;
                return true;
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if ExtraDebug {
            {
                rt::temp!(t_6, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@etx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_6.p(), s);
                        t_6.live()
                    },
                );
            }
        }
        let lastbyte: i32 = if BeginPtr((*params).text) == BeginPtr((*params).context) {
            Self::kByteEndText as i32
        } else {
            *BeginPtr((*params).text).offset(-1) as i32 & 0xFF
        };
        let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                .offset(Self::ByteMap(this, lastbyte) as isize) as *const __atomic_base_State_ptr_0,
            memory_order_acquire,
        );
        if ns.is_null() {
            ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
            if ns.is_null() {
                rt::local!(save_s, DFA_StateSaver);
                DFA_StateSaver::ctor(save_s, this, s);
                let _save_s_2 = rt::guard(save_s);
                Self::ResetCache(this, (*params).cache_lock);
                s = DFA_StateSaver::Restore(save_s);
                if s.is_null() {
                    (*params).failed = true;
                    return false;
                }
                ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t_7, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_7.p(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                            LogMessage::InternalStream(t_7.live()),
                            c"RunStateOnByteUnlocked failed after Reset".as_ptr() as *const [i8; 42],
                        ));
                    }
                    (*params).failed = true;
                    return false;
                }
            }
        }
        if ns <= 2usize as *mut DFA_State {
            if ns == 1usize as *mut DFA_State {
                (*params).ep = lastmatch as *const i8;
                return matched;
            }
            // FullMatchState
            (*params).ep = ep as *const i8;
            return true;
        }
        s = ns;
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @etx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_8.p(), s);
                            t_8.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        (*params).ep = lastmatch as *const i8;
        matched
    }

    #[inline]
    pub unsafe fn InlinedSearchLoop_1_1_1(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        let mut start = (*params).start;
        let bp = BytePtr((*params).text.data() as *const rt::c_void); // start of text
        let mut p = bp; // text scanning point
        let ep = BytePtr((*params).text.data().add((*params).text.size()) as *const rt::c_void); // end of text
        let mut resetp: *const u8 = std::ptr::null::<u8>(); // p at last cache reset
        let bytemap = Prog::bytemap((*this).prog_);
        let mut lastmatch: *const u8 = std::ptr::null::<u8>(); // most recent matching position in text
        let mut matched = false;
        let mut s = start;
        if ExtraDebug {
            {
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@stx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_1.p(), s);
                        t_1.live()
                    },
                );
            }
        }
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @stx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_2.p(), s);
                            t_2.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
            (*params).ep = lastmatch as *const i8;
            return true;
        }
        while p != ep {
            if ExtraDebug {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    FPrintF_isize_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(c"@%d: %s\n".as_ptr()),
                        &rt::ptr_diff(p, bp),
                        {
                            Self::DumpState(t_3.p(), s);
                            t_3.live()
                        },
                    );
                }
            }
            if s == start {
                // In start state, only way out is to find the prefix,
                // so we use prefix accel (e.g. memchr) to skip ahead.
                // If not found, we can skip to the end of the string.
                p = BytePtr(Prog::PrefixAccel((*this).prog_, p as *const rt::c_void, rt::ptr_diff(ep, p) as usize));
                if p.is_null() {
                    p = ep;
                    break;
                }
            }
            let v_4 = p;
            p = v_4.add(1);
            let c = *v_4 as i32;
            // Note that multiple threads might be consulting
            // s->next_[bytemap[c]] simultaneously.
            // RunStateOnByte takes care of the appropriate locking,
            // including a memory barrier so that the unlocked access
            // (sometimes known as "double-checked locking") is safe.
            // The alternative would be either one DFA per thread
            // or one mutex operation per input byte.
            //
            // ns == DeadState means the state is known to be dead
            // (no more matches are possible).
            // ns == NULL means the state has not yet been computed
            // (need to call RunStateOnByteUnlocked).
            // RunStateOnByte returns ns == NULL if it is out of memory.
            // ns == FullMatchState means the rest of the string matches.
            //
            // Okay to use bytemap[] not ByteMap() here, because
            // c is known to be an actual byte and not kByteEndText.

            let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
                (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                    .offset(*bytemap.offset(c as isize) as isize) as *const __atomic_base_State_ptr_0,
                memory_order_acquire,
            );
            if ns.is_null() {
                ns = Self::RunStateOnByteUnlocked(this, s, c);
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
                    if *dfa_should_bail_when_slow.p()
                        && !resetp.is_null()
                        && (rt::ptr_diff(p, resetp) as usize)
                            < 10usize.wrapping_mul(raw_hash_set_3b56::size(&raw const (*this).state_cache_.base))
                        && (*this).kind_ != Prog::kManyMatch
                    {
                        (*params).failed = true;
                        return false;
                    }
                    resetp = p;
                    // Prepare to save start and s across the reset.
                    rt::local!(save_start, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_start, this, start);
                    let _save_start = rt::guard(save_start);
                    rt::local!(save_s, DFA_StateSaver);
                    DFA_StateSaver::ctor(save_s, this, s);
                    let _save_s = rt::guard(save_s);
                    // Discard all the States in the cache.
                    Self::ResetCache(this, (*params).cache_lock);
                    // Restore start and s so we can continue.
                    start = DFA_StateSaver::Restore(save_start);
                    if start.is_null()
                        || ({
                            s = DFA_StateSaver::Restore(save_s);
                            s
                        })
                        .is_null()
                    {
                        // Restore already did ABSL_LOG(DFATAL).
                        (*params).failed = true;
                        return false;
                    }
                    ns = Self::RunStateOnByteUnlocked(this, s, c);
                    if ns.is_null() {
                        {
                            rt::temp!(t_5, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_5.p(),
                                c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                                1463,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<47>(
                                LogMessage::InternalStream(t_5.live()),
                                c"RunStateOnByteUnlocked failed after ResetCache".as_ptr() as *const [i8; 47],
                            ));
                        }
                        (*params).failed = true;
                        return false;
                    }
                }
            }
            if ns <= 2usize as *mut DFA_State {
                if ns == 1usize as *mut DFA_State {
                    (*params).ep = lastmatch as *const i8;
                    return matched;
                }
                // FullMatchState
                (*params).ep = ep as *const i8;
                return true;
            }
            s = ns;
            if DFA_State::IsMatch(s) {
                matched = true;
                // The DFA notices the match one byte late,
                // so adjust p before using it in the match.
                lastmatch = p.sub(1);
                if ExtraDebug {
                    {
                        rt::temp!(t_6, basic_string<i8>);
                        FPrintF_isize_string(
                            *stderr.p(),
                            &str_format_internal_FormatSpecTemplate_9b98b::<655355, 524292>::new(
                                c"match @%d! [%s]\n".as_ptr(),
                            ),
                            &rt::ptr_diff(lastmatch, bp),
                            {
                                Self::DumpState(t_6.p(), s);
                                t_6.live()
                            },
                        );
                    }
                }
                if !(*params).matches.is_null() {
                    let mut i = (*s).ninst_.wrapping_sub(1);
                    while i >= 0 {
                        let id = *(*s).inst_.offset(i as isize);
                        if id == -2 {
                            break;
                        }
                        SparseSet::insert((*params).matches, id);
                        i = i.wrapping_sub(1);
                    }
                }
                (*params).ep = lastmatch as *const i8;
                return true;
            }
        }
        // Process one more byte to see if it triggers a match.
        // (Remember, matches are delayed one byte.)
        if ExtraDebug {
            {
                rt::temp!(t_7, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"@etx: %s\n".as_ptr()),
                    {
                        Self::DumpState(t_7.p(), s);
                        t_7.live()
                    },
                );
            }
        }
        let lastbyte: i32 = if EndPtr((*params).text) == EndPtr((*params).context) {
            Self::kByteEndText as i32
        } else {
            *EndPtr((*params).text).add(0) as i32 & 0xFF
        };
        let mut ns = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            (&raw mut (*s).next_ as *mut __Cr_atomic_d8969<*mut DFA_State>)
                .offset(Self::ByteMap(this, lastbyte) as isize) as *const __atomic_base_State_ptr_0,
            memory_order_acquire,
        );
        if ns.is_null() {
            ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
            if ns.is_null() {
                rt::local!(save_s, DFA_StateSaver);
                DFA_StateSaver::ctor(save_s, this, s);
                let _save_s_2 = rt::guard(save_s);
                Self::ResetCache(this, (*params).cache_lock);
                s = DFA_StateSaver::Restore(save_s);
                if s.is_null() {
                    (*params).failed = true;
                    return false;
                }
                ns = Self::RunStateOnByteUnlocked(this, s, lastbyte);
                if ns.is_null() {
                    {
                        rt::temp!(t_8, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_8.p(),
                            c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                            1535,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                            LogMessage::InternalStream(t_8.live()),
                            c"RunStateOnByteUnlocked failed after Reset".as_ptr() as *const [i8; 42],
                        ));
                    }
                    (*params).failed = true;
                    return false;
                }
            }
        }
        if ns <= 2usize as *mut DFA_State {
            if ns == 1usize as *mut DFA_State {
                (*params).ep = lastmatch as *const i8;
                return matched;
            }
            // FullMatchState
            (*params).ep = ep as *const i8;
            return true;
        }
        s = ns;
        if DFA_State::IsMatch(s) {
            matched = true;
            lastmatch = p;
            if ExtraDebug {
                {
                    rt::temp!(t_9, basic_string<i8>);
                    FPrintF_string(
                        *stderr.p(),
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"match @etx! [%s]\n".as_ptr()),
                        {
                            Self::DumpState(t_9.p(), s);
                            t_9.live()
                        },
                    );
                }
            }
            if !(*params).matches.is_null() {
                let mut i = (*s).ninst_.wrapping_sub(1);
                while i >= 0 {
                    let id = *(*s).inst_.offset(i as isize);
                    if id == -2 {
                        break;
                    }
                    SparseSet::insert((*params).matches, id);
                    i = i.wrapping_sub(1);
                }
            }
        }
        (*params).ep = lastmatch as *const i8;
        matched
    }

    /// The specialized versions of InlinedSearchLoop.  The three letters
    /// at the ends of the name denote the true/false values used as the
    /// last three parameters of InlinedSearchLoop.
    /// cache_mutex_.r <= L < mutex_
    /// Might unlock and relock cache_mutex_ via params->cache_lock.
    /// Inline specializations of the general loop.
    pub unsafe fn SearchFFF(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        Self::InlinedSearchLoop_0_0_0(this, params)
    }

    pub unsafe fn SearchFFT(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        Self::InlinedSearchLoop_0_0_1(this, params)
    }

    pub unsafe fn SearchFTF(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        Self::InlinedSearchLoop_0_1_0(this, params)
    }

    pub unsafe fn SearchFTT(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        Self::InlinedSearchLoop_0_1_1(this, params)
    }

    pub unsafe fn SearchTFF(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        Self::InlinedSearchLoop_1_0_0(this, params)
    }

    pub unsafe fn SearchTFT(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        Self::InlinedSearchLoop_1_0_1(this, params)
    }

    pub unsafe fn SearchTTF(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        Self::InlinedSearchLoop_1_1_0(this, params)
    }

    pub unsafe fn SearchTTT(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        Self::InlinedSearchLoop_1_1_1(this, params)
    }

    /// The main search loop: calls an appropriate specialized version of
    /// InlinedSearchLoop.
    /// cache_mutex_.r <= L < mutex_
    /// Might unlock and relock cache_mutex_ via params->cache_lock.
    /// For performance, calls the appropriate specialized version
    /// of InlinedSearchLoop.
    pub unsafe fn FastSearchLoop(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        // Because the methods are private, the Searches array
        // cannot be declared at top level.
        let index: i32 = 4i32
            .wrapping_mul((*params).can_prefix_accel as i32)
            .wrapping_add(2i32.wrapping_mul((*params).want_earliest_match as i32))
            .wrapping_add(1i32.wrapping_mul((*params).run_forward as i32));
        {
            let f_1 = *(DFA_FastSearchLoop_Searches.p() as *mut rt::MemberFn).offset(index as isize);
            f_1.get::<unsafe fn(*mut Self, *mut DFA_SearchParams) -> bool, _>(this)(f_1.adjust(this), params)
        }
    }
}

/// Because the methods are private, the Searches array
/// cannot be declared at top level.
pub static DFA_FastSearchLoop_Searches: rt::Global<[rt::MemberFn; 8]> = rt::Global::new([
    rt::MemberFn::new(DFA::SearchFFF as unsafe fn(*mut DFA, *mut DFA_SearchParams) -> bool),
    rt::MemberFn::new(DFA::SearchFFT as unsafe fn(*mut DFA, *mut DFA_SearchParams) -> bool),
    rt::MemberFn::new(DFA::SearchFTF as unsafe fn(*mut DFA, *mut DFA_SearchParams) -> bool),
    rt::MemberFn::new(DFA::SearchFTT as unsafe fn(*mut DFA, *mut DFA_SearchParams) -> bool),
    rt::MemberFn::new(DFA::SearchTFF as unsafe fn(*mut DFA, *mut DFA_SearchParams) -> bool),
    rt::MemberFn::new(DFA::SearchTFT as unsafe fn(*mut DFA, *mut DFA_SearchParams) -> bool),
    rt::MemberFn::new(DFA::SearchTTF as unsafe fn(*mut DFA, *mut DFA_SearchParams) -> bool),
    rt::MemberFn::new(DFA::SearchTTT as unsafe fn(*mut DFA, *mut DFA_SearchParams) -> bool),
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
    // combine to make the eight cases recorded in the DFA's begin_text_[2],
    // begin_line_[2], after_wordchar_[2], and after_nonwordchar_[2] cached
    // StartInfos.  The start state for each is filled in the first time it
    // is used for an actual search.

    /// Fills in params->start and params->can_prefix_accel using
    /// the other search parameters.  Returns true on success,
    /// false on failure.
    /// cache_mutex_.r <= L < mutex_
    /// Examines text, context, and anchored to determine the right start
    /// state for the DFA search loop.  Fills in params and returns true on success.
    /// Returns false on failure.
    pub unsafe fn AnalyzeSearch(this: *mut Self, params: *mut DFA_SearchParams) -> bool {
        let text = (*params).text;
        let context = (*params).context;
        // Sanity check: make sure that text lies within context.
        if BeginPtr(text) < BeginPtr(context) || EndPtr(text) > EndPtr(context) {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                    1652,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<30>(
                    LogMessage::InternalStream(t_1.live()),
                    c"context does not contain text".as_ptr() as *const [i8; 30],
                ));
            }
            (*params).start = 1usize as *mut DFA_State;
            return true;
        }
        // Determine correct search type.
        let mut start: i32;
        let flags: u32;
        if (*params).run_forward {
            if BeginPtr(text) == BeginPtr(context) {
                start = Self::kStartBeginText as i32;
                flags = kEmptyBeginText | kEmptyBeginLine;
            } else if *BeginPtr(text).offset(-1) as u8 == b'\n' {
                start = Self::kStartBeginLine as i32;
                flags = kEmptyBeginLine;
            } else if Prog::IsWordChar(*BeginPtr(text).offset(-1) as u8 & 0xFF) {
                start = Self::kStartAfterWordChar as i32;
                flags = Self::kFlagLastWord;
            } else {
                start = Self::kStartAfterNonWordChar as i32;
                flags = 0;
            }
        } else if EndPtr(text) == EndPtr(context) {
            start = Self::kStartBeginText as i32;
            flags = kEmptyBeginText | kEmptyBeginLine;
        } else if *EndPtr(text).add(0) as u8 == b'\n' {
            start = Self::kStartBeginLine as i32;
            flags = kEmptyBeginLine;
        } else if Prog::IsWordChar(*EndPtr(text).add(0) as u8 & 0xFF) {
            start = Self::kStartAfterWordChar as i32;
            flags = Self::kFlagLastWord;
        } else {
            start = Self::kStartAfterNonWordChar as i32;
            flags = 0;
        }
        if (*params).anchored {
            start |= Self::kStartAnchored as i32;
        }
        let info = (&raw mut (*this).start_ as *mut DFA_StartInfo).offset(start as isize);
        // Try once without cache_lock for writing.
        // Try again after resetting the cache
        // (ResetCache will relock cache_lock for writing).
        if !Self::AnalyzeSearchHelper(this, params, info, flags) {
            Self::ResetCache(this, (*params).cache_lock);
            if !Self::AnalyzeSearchHelper(this, params, info, flags) {
                (*params).failed = true;
                {
                    rt::temp!(t_2, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_2.p(),
                        c"../../third_party/re2/src/re2/dfa.cc".as_ptr(),
                        1700,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<31>(
                        LogMessage::InternalStream(t_2.live()),
                        c"Failed to analyze start state.".as_ptr() as *const [i8; 31],
                    ));
                }
                return false;
            }
        }
        (*params).start = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*info).start.base,
            memory_order_acquire,
        );
        // Even if we could prefix accel, we cannot do so when anchored and,
        // less obviously, we cannot do so when we are going to need flags.
        // This trick works only when there is a single byte that leads to a
        // different state!
        if Prog::can_prefix_accel((*this).prog_)
            && !(*params).anchored
            && (*params).start > 2usize as *mut DFA_State
            && (*(*params).start).flag_.wrapping_shr(Self::kFlagNeedShift) == 0
        {
            (*params).can_prefix_accel = true;
        }
        if ExtraDebug {
            {
                rt::temp!(t_3, basic_string<i8>);
                FPrintF_bool_bool_u32_string_bool(
                    *stderr.p(),
                    &FormatSpecTemplate_655355_655355_4a7f::new(
                        c"anchored=%d fwd=%d flags=%#x state=%s can_prefix_accel=%d\n".as_ptr(),
                    ),
                    &raw const (*params).anchored,
                    &raw const (*params).run_forward,
                    &raw const flags,
                    {
                        Self::DumpState(t_3.p(), (*params).start);
                        t_3.live()
                    },
                    &raw const (*params).can_prefix_accel,
                );
            }
        }
        true
    }

    /// Fills in info if needed.  Returns true on success, false on failure.
    pub unsafe fn AnalyzeSearchHelper(
        this: *mut Self,
        params: *mut DFA_SearchParams,
        info: *mut DFA_StartInfo,
        flags: u32,
    ) -> bool {
        // Quick check.
        let mut start = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*info).start.base,
            memory_order_acquire,
        );
        if !start.is_null() {
            return true;
        }
        rt::local!(l, MutexLock);
        MutexLock::ctor(l, &raw mut (*this).mutex_);
        let _l = rt::guard(l);
        start = __atomic_base_State_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*info).start.base,
            memory_order_relaxed,
        );
        if !start.is_null() {
            return true;
        }
        DFA_Workq::clear((*this).q0_);
        Self::AddToQueue(
            this,
            (*this).q0_,
            if (*params).anchored { Prog::start((*this).prog_) } else { Prog::start_unanchored((*this).prog_) },
            flags,
        );
        start = Self::WorkqToCachedState(this, (*this).q0_, std::ptr::null_mut::<DFA_Workq>(), flags);
        if start.is_null() {
            return false;
        }
        // Synchronize with "quick check" above.
        __atomic_base_State_ptr_0::store(&raw mut (*info).start.base, start, memory_order_release);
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
    /// The actual DFA search: calls AnalyzeSearch and then FastSearchLoop.
    pub unsafe fn Search(
        this: *mut Self,
        text: basic_string_view<i8, char_traits_i8>,
        context: basic_string_view<i8, char_traits_i8>,
        anchored: bool,
        want_earliest_match: bool,
        run_forward: bool,
        failed: *mut bool,
        epp: *mut *const i8,
        matches: *mut SparseSet,
    ) -> bool {
        *epp = std::ptr::null::<i8>();
        if !Self::ok(this) {
            *failed = true;
            return false;
        }
        *failed = false;
        if ExtraDebug {
            {
                rt::temp!(t_1, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"\nprogram:\n%s\n".as_ptr()),
                    {
                        Prog::DumpUnanchored(t_1.p(), (*this).prog_);
                        t_1.live()
                    },
                );
            }
            FPrintF_string_view_bool_e38c(
                *stderr.p(),
                &FormatSpecTemplate_524292_655355_374b::new(
                    c"text %s anchored=%d earliest=%d fwd=%d kind %d\n".as_ptr(),
                ),
                &raw const text,
                &raw const anchored,
                &raw const want_earliest_match,
                &raw const run_forward,
                (*this).kind_,
            );
        }
        rt::local!(l, DFA_RWLocker);
        DFA_RWLocker::ctor(l, &raw mut (*this).cache_mutex_);
        let _l = rt::guard(l);
        let mut params = DFA_SearchParams::new(text, context, l);
        params.anchored = anchored;
        params.want_earliest_match = want_earliest_match;
        params.run_forward = run_forward;
        // matches should be null except when using RE2::Set.
        params.matches = matches;
        if !Self::AnalyzeSearch(this, &raw mut params) {
            *failed = true;
            return false;
        }
        if params.start == 1usize as *mut DFA_State {
            return false;
        }
        if params.start == 2usize as *mut DFA_State {
            if run_forward == want_earliest_match {
                *epp = text.data();
            } else {
                *epp = text.data().add(text.size());
            }
            return true;
        }
        if ExtraDebug {
            {
                rt::temp!(t_2, basic_string<i8>);
                FPrintF_string(
                    *stderr.p(),
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"start %s\n".as_ptr()),
                    {
                        Self::DumpState(t_2.p(), params.start);
                        t_2.live()
                    },
                );
            }
        }
        let ret_ = Self::FastSearchLoop(this, &raw mut params);
        if params.failed {
            *failed = true;
            return false;
        }
        *epp = params.ep;
        ret_
    }
}

impl Prog {
    pub unsafe fn GetDFA(this: *mut Self, kind: Prog_MatchKind) -> *mut DFA {
        // For a forward DFA, half the memory goes to each DFA.
        // However, if it is a "many match" DFA, then there is
        // no counterpart with which the memory must be shared.
        //
        // For a reverse DFA, all the memory goes to the
        // "longest match" DFA, because RE2 never does reverse
        // "first match" searches.
        if kind == Self::kFirstMatch {
            absl_call_once_Lambda_Prog_ptr_once_flag_ref_Lambda_ref_Prog_ptr_ref_215_3cb50(
                &raw mut (*this).dfa_first_once_,
                &mut Prog_GetDFA_Lambda_1810 { _empty: 0 },
                &mut { this },
            );
            (*this).dfa_first_
        } else if kind == Self::kManyMatch {
            absl_call_once_Lambda_Prog_ptr_once_flag_ref_Lambda_ref_Prog_ptr_ref_215_b7137(
                &raw mut (*this).dfa_first_once_,
                &mut Prog_GetDFA_Lambda_1815 { _empty: 0 },
                &mut { this },
            );
            (*this).dfa_first_
        } else {
            absl_call_once_Lambda_Prog_ptr_once_flag_ref_Lambda_ref_Prog_ptr_ref_215_dc0f5(
                &raw mut (*this).dfa_longest_once_,
                &mut Prog_GetDFA_Lambda_1820 { _empty: 0 },
                &mut { this },
            );
            (*this).dfa_longest_
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prog_GetDFA_Lambda_1810 {
    pub _empty: u8,
}

impl Prog_GetDFA_Lambda_1810 {
    #[inline]
    pub unsafe fn call(this: *const Self, prog: *mut Prog) {
        let p_1 = rt::operator_new(size_of::<DFA>()) as *mut DFA;
        DFA::ctor(p_1, prog, Prog::kFirstMatch, (*prog).dfa_mem_ / 2);
        (*prog).dfa_first_ = p_1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prog_GetDFA_Lambda_1815 {
    pub _empty: u8,
}

impl Prog_GetDFA_Lambda_1815 {
    #[inline]
    pub unsafe fn call(this: *const Self, prog: *mut Prog) {
        let p_1 = rt::operator_new(size_of::<DFA>()) as *mut DFA;
        DFA::ctor(p_1, prog, Prog::kManyMatch, (*prog).dfa_mem_);
        (*prog).dfa_first_ = p_1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prog_GetDFA_Lambda_1820 {
    pub _empty: u8,
}

impl Prog_GetDFA_Lambda_1820 {
    #[inline]
    pub unsafe fn call(this: *const Self, prog: *mut Prog) {
        if !(*prog).reversed_ {
            let p_1 = rt::operator_new(size_of::<DFA>()) as *mut DFA;
            DFA::ctor(p_1, prog, Prog::kLongestMatch, (*prog).dfa_mem_ / 2);
            (*prog).dfa_longest_ = p_1;
        } else {
            let p_2 = rt::operator_new(size_of::<DFA>()) as *mut DFA;
            DFA::ctor(p_2, prog, Prog::kLongestMatch, (*prog).dfa_mem_);
            (*prog).dfa_longest_ = p_2;
        }
    }
}

impl Prog {
    pub unsafe fn DeleteDFA(this: *mut Self, dfa: *mut DFA) {
        if !dfa.is_null() {
            DFA::dtor(dfa);
            rt::operator_delete(dfa as *mut rt::c_void);
        }
    }

    /// Search using DFA: much faster than NFA but only finds
    /// end of match and can use a lot more memory.
    /// Returns whether a match was found.
    /// If the DFA runs out of memory, sets *failed to true and returns false.
    /// If matches != NULL and kind == kManyMatch and there is a match,
    /// SearchDFA fills matches with the match IDs of the final matching state.
    /// Executes the regexp program to search in text,
    /// which itself is inside the larger context.  (As a convenience,
    /// passing a NULL context is equivalent to passing text.)
    /// Returns true if a match is found, false if not.
    /// If a match is found, fills in match0->end() to point at the end of the match
    /// and sets match0->begin() to text.begin(), since the DFA can't track
    /// where the match actually began.
    ///
    /// This is the only external interface (class DFA only exists in this file).
    ///
    pub unsafe fn SearchDFA(
        this: *mut Self,
        text: basic_string_view<i8, char_traits_i8>,
        mut context: basic_string_view<i8, char_traits_i8>,
        anchor: Prog_Anchor,
        mut kind: Prog_MatchKind,
        match0: *mut basic_string_view<i8, char_traits_i8>,
        failed: *mut bool,
        matches: *mut SparseSet,
    ) -> bool {
        *failed = false;
        if context.data().is_null() {
            context = text;
        }
        let mut caret = Self::anchor_start(this);
        let mut dollar = Self::anchor_end(this);
        if (*this).reversed_ {
            __Cr_swap_T_T_41_4e003::<bool>(&raw mut caret, &raw mut dollar);
        }
        if caret && BeginPtr(context) != BeginPtr(text) {
            return false;
        }
        if dollar && EndPtr(context) != EndPtr(text) {
            return false;
        }
        // Handle full match by running an anchored longest match
        // and then checking if it covers all of text.
        let anchored = anchor == Self::kAnchored || Self::anchor_start(this) || kind == Self::kFullMatch;
        let mut endmatch = false;
        if kind == Self::kManyMatch {
            // This is split out in order to avoid clobbering kind.
        } else if kind == Self::kFullMatch || Self::anchor_end(this) {
            endmatch = true;
            kind = Self::kLongestMatch;
        }
        // If the caller doesn't care where the match is (just whether one exists),
        // then we can stop at the very first match we find, the so-called
        // "earliest match".
        let mut want_earliest_match = false;
        if kind == Self::kManyMatch {
            // This is split out in order to avoid clobbering kind.
            if matches.is_null() {
                want_earliest_match = true;
            }
        } else if match0.is_null() && !endmatch {
            want_earliest_match = true;
            kind = Self::kLongestMatch;
        }
        let dfa = Self::GetDFA(this, kind);
        let mut ep = std::ptr::null::<i8>();
        let matched = DFA::Search(
            dfa,
            text,
            context,
            anchored,
            want_earliest_match,
            !(*this).reversed_,
            failed,
            &raw mut ep,
            matches,
        );
        if *failed {
            // Nothing yet...
            rt::known(GetDFASearchFailureHook())(&DFASearchFailure { _empty: 0 });
            return false;
        }
        if !matched {
            return false;
        }
        if endmatch && ep != if (*this).reversed_ { text.data() } else { text.data().add(text.size()) } {
            return false;
        }
        // If caller cares, record the boundary of the match.
        // We only know where it ends, so use the boundary of text
        // as the beginning.
        if !match0.is_null() {
            if (*this).reversed_ {
                *match0 = basic_string_view::<i8, char_traits_i8>::new_T(
                    ep,
                    rt::ptr_diff(text.data().add(text.size()), ep) as usize,
                );
            } else {
                *match0 =
                    basic_string_view::<i8, char_traits_i8>::new_T(text.data(), rt::ptr_diff(ep, text.data()) as usize);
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
    pub unsafe fn BuildAllStates(this: *mut Self, cb: *const __Cr_function_fn_6c94f) -> i32 {
        if !Self::ok(this) {
            return 0;
        }
        // Pick out start state for unanchored search
        // at beginning of text.
        rt::local!(l, DFA_RWLocker);
        DFA_RWLocker::ctor(l, &raw mut (*this).cache_mutex_);
        let _l = rt::guard(l);
        let mut params = DFA_SearchParams::new(
            basic_string_view::<i8, char_traits_i8>::new(),
            basic_string_view::<i8, char_traits_i8>::new(),
            l,
        );
        params.anchored = false;
        if !Self::AnalyzeSearch(this, &raw mut params)
            || params.start.is_null()
            || params.start == 1usize as *mut DFA_State
        {
            return 0;
        }
        // Add start state to work queue.
        // Note that any State* that we handle here must point into the cache,
        // so we can simply depend on pointer-as-a-number hashing and equality.
        let mut m = flat_hash_map_State_ptr_i32_d9a3::absl_new_62f29();
        let _m = rt::guard(&raw mut m);
        let mut q = __Cr_deque_04573::<*mut DFA_State>::new();
        let _q = rt::guard(&raw mut q);
        raw_hash_set_FlatHashMapPolicy_State_ptr_i32::emplace_State_ptr_ref_i32_0(
            &raw mut m.base.base,
            &raw mut params.start,
            &mut (raw_hash_set_FlatHashMapPolicy_State_ptr_i32::size(&raw const m.base.base) as i32),
        );
        __Cr_deque_04573::<*mut DFA_State>::__Cr_push_back_T_8d4f9::<64>(&raw mut q, &raw const params.start);
        // Compute the input bytes needed to cover all of the next pointers.
        let nnext = Prog::bytemap_range((*this).prog_).wrapping_add(1); // + 1 for kByteEndText slot
        rt::local!(input, vector_i32);
        vector_i32::__Cr_ctor_usize_b679f(input, nnext as usize);
        let _input = rt::guard(input);
        let mut c: i32 = 0;
        while c < 256 {
            let b = *Prog::bytemap((*this).prog_).offset(c as isize) as i32;
            while c < 256 - 1 && *Prog::bytemap((*this).prog_).offset(c.wrapping_add(1) as isize) as i32 == b {
                c = c.wrapping_add(1);
            }
            *vector_i32::op_index(input, b as usize) = c;
            c = c.wrapping_add(1);
        }
        *vector_i32::op_index(input, Prog::bytemap_range((*this).prog_) as usize) = Self::kByteEndText as i32;
        // Scratch space for the output.
        rt::local!(output, vector_i32);
        vector_i32::__Cr_ctor_usize_b679f(output, nnext as usize);
        let _output = rt::guard(output);
        // Flood to expand every state.
        let mut oom = false;
        while !__Cr_deque_04573::<*mut DFA_State>::empty(&raw const q) {
            let s = *__Cr_deque_04573::<*mut DFA_State>::front::<64>(&raw mut q);
            __Cr_deque_04573::<*mut DFA_State>::__Cr_pop_front_def4d::<64>(&raw mut q);
            for c in rt::values(vector_i32::begin(input).__i_, vector_i32::end(input).__i_) {
                let mut ns = Self::RunStateOnByteUnlocked(this, s, c);
                if ns.is_null() {
                    oom = true;
                    break;
                }
                if ns == 1usize as *mut DFA_State {
                    *vector_i32::op_index(output, Self::ByteMap(this, c) as usize) = -1;
                    continue;
                }
                if container_internal_op_eq_iterator_ref_iterator_ref_4462b::<
                    FlatHashMapPolicy<*mut DFA_State, i32>,
                    map_slot_type<*mut DFA_State, i32>,
                >(
                    &raw_hash_set_FlatHashMapPolicy_State_ptr_i32::container_internal_find_T_3509_5921d(
                        &raw mut m.base.base,
                        &raw const ns,
                    ),
                    &raw_hash_set_FlatHashMapPolicy_State_ptr_i32::end::<map_slot_type<*mut DFA_State, i32>>(
                        &raw mut m.base.base,
                    ),
                ) {
                    raw_hash_set_FlatHashMapPolicy_State_ptr_i32::emplace_State_ptr_ref_i32_0(
                        &raw mut m.base.base,
                        &raw mut ns,
                        &mut (raw_hash_set_FlatHashMapPolicy_State_ptr_i32::size(&raw const m.base.base) as i32),
                    );
                    __Cr_deque_04573::<*mut DFA_State>::__Cr_push_back_T_8d4f9::<64>(&raw mut q, &raw const ns);
                }
                *vector_i32::op_index(output, Self::ByteMap(this, c) as usize) =
                    *raw_hash_map_FlatHashMapPolicy_State_ptr_i32::op_index_State_ptr_41f1(
                        &raw mut m.base,
                        &raw const ns,
                    );
            }
            if __Cr_function_fn_6c94f::to_bool(cb) {
                __Cr_function_fn_6c94f::__Cr_call_T_T_const_0e045(
                    cb,
                    if oom { std::ptr::null_mut::<i32>() } else { vector_i32::data(output) },
                    s == 2usize as *mut DFA_State || DFA_State::IsMatch(s),
                );
            }
            if oom {
                break;
            }
        }
        raw_hash_set_FlatHashMapPolicy_State_ptr_i32::size(&raw const m.base.base) as i32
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
    pub unsafe fn BuildEntireDFA(this: *mut Self, kind: Prog_MatchKind, cb: *const __Cr_function_fn_6c94f) -> i32 {
        DFA::BuildAllStates(Self::GetDFA(this, kind), cb)
    }
}

impl DFA {
    /// Computes min and max for matching strings.  Won't return strings
    /// bigger than maxlen.
    /// Computes min and max for matching string.
    /// Won't return strings bigger than maxlen.
    pub unsafe fn PossibleMatchRange(
        this: *mut Self,
        min: *mut basic_string<i8>,
        max: *mut basic_string<i8>,
        maxlen: i32,
    ) -> bool {
        if !Self::ok(this) {
            return false;
        }
        // NOTE: if future users of PossibleMatchRange want more precision when
        // presented with infinitely repeated elements, consider making this a
        // parameter to PossibleMatchRange.
        // Keep track of the number of times we've visited states previously. We only
        // revisit a given state if it's part of a repeated group, so if the value
        // portion of the map tuple exceeds kMaxEltRepetitions we bail out and set
        // |*max| to |PrefixSuccessor(*max)|.
        //
        // Also note that previously_visited_states[UnseenStatePtr] will, in the STL
        // tradition, implicitly insert a '0' value at first use. We take advantage
        // of that property below.
        let mut previously_visited_states = flat_hash_map_State_ptr_i32_d9a3::absl_new_62f29();
        let _previously_visited_states = rt::guard(&raw mut previously_visited_states);
        // Pick out start state for anchored search at beginning of text.
        rt::local!(l, DFA_RWLocker);
        DFA_RWLocker::ctor(l, &raw mut (*this).cache_mutex_);
        let _l = rt::guard(l);
        let mut params = DFA_SearchParams::new(
            basic_string_view::<i8, char_traits_i8>::new(),
            basic_string_view::<i8, char_traits_i8>::new(),
            l,
        );
        params.anchored = true;
        if !Self::AnalyzeSearch(this, &raw mut params) {
            return false;
        }
        if params.start == 1usize as *mut DFA_State {
            // No matching strings
            <basic_string<i8>>::op_assign_i8_ptr(min, rt::EMPTY.as_ptr());
            <basic_string<i8>>::op_assign_i8_ptr(max, rt::EMPTY.as_ptr());
            return true;
        }
        // Every string matches: no max
        if params.start == 2usize as *mut DFA_State {
            return false;
        }
        // The DFA is essentially a big graph rooted at params.start,
        // and paths in the graph correspond to accepted strings.
        // Each node in the graph has potentially 256+1 arrows
        // coming out, one for each byte plus the magic end of
        // text character kByteEndText.

        // To find the smallest possible prefix of an accepted
        // string, we just walk the graph preferring to follow
        // arrows with the lowest bytes possible.  To find the
        // largest possible prefix, we follow the largest bytes
        // possible.

        // The test for whether there is an arrow from s on byte j is
        //    ns = RunStateOnByteUnlocked(s, j);
        //    if (ns == NULL)
        //      return false;
        //    if (ns != DeadState && ns->ninst > 0)
        // The RunStateOnByteUnlocked call asks the DFA to build out the graph.
        // It returns NULL only if the DFA has run out of memory,
        // in which case we can't be sure of anything.
        // The second check sees whether there was graph built
        // and whether it is interesting graph.  Nodes might have
        // ns->ninst == 0 if they exist only to represent the fact
        // that a match was found on the previous byte.

        // Build minimum prefix.
        let mut s = params.start;
        <basic_string<i8>>::clear(min);
        rt::local!(lock, MutexLock);
        MutexLock::ctor(lock, &raw mut (*this).mutex_);
        let _lock = rt::guard(lock);
        for _ in 0..maxlen {
            if *raw_hash_map_FlatHashMapPolicy_State_ptr_i32::op_index_State_ptr_41f1(
                &raw mut previously_visited_states.base,
                &raw const s,
            ) > *DFA_PossibleMatchRange_kMaxEltRepetitions.p()
            {
                break;
            }
            let p_1 = raw_hash_map_FlatHashMapPolicy_State_ptr_i32::op_index_State_ptr_41f1(
                &raw mut previously_visited_states.base,
                &raw const s,
            );
            *p_1 = (*p_1).wrapping_add(1);
            // Stop if min is a match.
            let mut ns = Self::RunStateOnByte(this, s, Self::kByteEndText as i32);
            // DFA out of memory
            if ns.is_null() {
                return false;
            }
            if ns != 1usize as *mut DFA_State && (ns == 2usize as *mut DFA_State || DFA_State::IsMatch(ns)) {
                break;
            }
            // Try to extend the string with low bytes.
            let mut extended = false;
            for j in 0..256i32 {
                ns = Self::RunStateOnByte(this, s, j);
                // DFA out of memory
                if ns.is_null() {
                    return false;
                }
                if ns == 2usize as *mut DFA_State || (ns > 2usize as *mut DFA_State && (*ns).ninst_ > 0) {
                    extended = true;
                    <basic_string<i8>>::append_usize_i8(min, 1, j as i8);
                    s = ns;
                    break;
                }
            }
            if !extended {
                break;
            }
        }
        // Build maximum prefix.
        raw_hash_set_FlatHashMapPolicy_State_ptr_i32::container_internal_clear_21112(
            &raw mut previously_visited_states.base.base,
        );
        s = params.start;
        <basic_string<i8>>::clear(max);
        for _ in 0..maxlen {
            if *raw_hash_map_FlatHashMapPolicy_State_ptr_i32::op_index_State_ptr_41f1(
                &raw mut previously_visited_states.base,
                &raw const s,
            ) > *DFA_PossibleMatchRange_kMaxEltRepetitions.p()
            {
                break;
            }
            let p_2 = raw_hash_map_FlatHashMapPolicy_State_ptr_i32::op_index_State_ptr_41f1(
                &raw mut previously_visited_states.base,
                &raw const s,
            );
            *p_2 = (*p_2).wrapping_add(1);
            // Try to extend the string with high bytes.
            let mut extended = false;
            let mut j: i32 = 255;
            while j >= 0 {
                let mut ns = Self::RunStateOnByte(this, s, j);
                if ns.is_null() {
                    return false;
                }
                if ns == 2usize as *mut DFA_State || (ns > 2usize as *mut DFA_State && (*ns).ninst_ > 0) {
                    extended = true;
                    <basic_string<i8>>::append_usize_i8(max, 1, j as i8);
                    s = ns;
                    break;
                }
                j = j.wrapping_sub(1);
            }
            if !extended {
                // Done, no need for PrefixSuccessor.
                return true;
            }
        }
        // Stopped while still adding to *max - round aaaaaaaaaa... to aaaa...b
        PrefixSuccessor(max);
        // If there are no bytes left, we have no way to say "there is no maximum
        // string".  We could make the interface more complicated and be able to
        // return "there is no maximum but here is a minimum", but that seems like
        // overkill -- the most common no-max case is all possible strings, so not
        // telling the caller that the empty string is the minimum match isn't a
        // great loss.
        if <basic_string<i8>>::__Cr_empty_const_672c8(max) {
            return false;
        }
        true
    }
}

/// NOTE: if future users of PossibleMatchRange want more precision when
/// presented with infinitely repeated elements, consider making this a
/// parameter to PossibleMatchRange.
pub static DFA_PossibleMatchRange_kMaxEltRepetitions: rt::Global<i32> = rt::Global::new(0);

impl Prog {
    /// Computes range for any strings matching regexp. The min and max can in
    /// some cases be arbitrarily precise, so the caller gets to specify the
    /// maximum desired length of string returned.
    ///
    /// Assuming PossibleMatchRange(&min, &max, N) returns successfully, any
    /// string s that is an anchored match for this regexp satisfies
    ///   min <= s && s <= max.
    ///
    /// Note that PossibleMatchRange() will only consider the first copy of an
    /// infinitely repeated element (i.e., any regexp element followed by a '*' or
    /// '+' operator). Regexps with "{N}" constructions are not affected, as those
    /// do not compile down to infinite repetitions.
    ///
    /// Returns true on success, false on error.
    /// PossibleMatchRange for a Prog.
    pub unsafe fn PossibleMatchRange(
        this: *mut Self,
        min: *mut basic_string<i8>,
        max: *mut basic_string<i8>,
        maxlen: i32,
    ) -> bool {
        // Have to use dfa_longest_ to get all strings for full matches.
        // For example, (a|aa) never matches aa in first-match mode.
        DFA::PossibleMatchRange(Self::GetDFA(this, Self::kLongestMatch), min, max, maxlen)
    }
}
