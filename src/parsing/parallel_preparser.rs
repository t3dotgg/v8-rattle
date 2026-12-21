// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parallel-preparser.cc, src/parsing/parallel-preparser.h

use std::ptr;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::equal_with_last2_str;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, AtomicPreparsedFunctionState, AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, make_unique, unique_ptr};
use crate::lib::optional::{OptionalPendingCompilationErrorHandler, OptionalPreParser, optional_3};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_765_VALUE, source_location};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorZone, vector};
use crate::src::ast::ast_value_factory::{AstRawString, AstStringConstants, AstValueFactory};
use crate::src::ast::scopes::{FreeVariablesReference, PrivateNameScopeIterator, Scope};
use crate::src::base::bounds::{is_in_range_u16, is_in_range_u8_i8};
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{LanguageMode, ParsingWhileDebugging};
use crate::src::copies::base::bits::{count_population_u32, count_trailing_zeros_non_zero_u32};
use crate::src::copies::lib::memory::{make_unique_parallel_preparser_worker, make_unique_zone};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::init::v8::V8;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::function_kind::{FunctionKind, is_arrow_function};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::parse_info::{ParseInfo, UnoptimizedCompileFlags};
use crate::src::parsing::preparse_data::{PreparseDataBuilder, ProducedPreparseData};
use crate::src::parsing::scanner::{Scanner, Utf16CharacterStream};
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::strings::char_predicates::{is_ascii_identifier, is_decimal_digit};
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// A function of a script, and what the PreParser found out about it on another
/// thread, without knowing anything about the scopes around it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparsedFunction {
    pub start: PreparsedFunctionStart,
    /// Of a function expression, else nullptr. In memory of the thread that found
    /// the function.
    pub name: Ptr<AstRawString>,
    pub expected_end_position: i32,
    pub state: AtomicPreparsedFunctionState,
    /// The rest can be read once the state is kDone.
    pub language_mode: LanguageMode,
    pub uses_outer_this: bool,
    pub uses_super_property: bool,
    pub needs_private_name_context_chain_recalc: bool,
    pub allow_eval_cache: bool,
    pub end_position: i32,
    pub num_parameters: i32,
    pub function_length: i32,
    pub num_inner_infos: i32,
    pub preparse_data_builder: Ptr<PreparseDataBuilder>,
    pub produced_preparse_data: Ptr<ProducedPreparseData>,
    /// In memory of the thread that preparsed the function.
    pub free_variables: Vector<FreeVariablesReference>,
    pub private_names: Vector<FreeVariablesReference>,
    pub use_counters: Vector<UseCounterFeature>,
}

/// Everything that the result depends on, besides the text of the function
/// and its name.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparsedFunctionStart {
    /// Of the parenthesis in front of the parameters. An arrow function can also
    /// begin with its only parameter, or with `async`.
    pub position: i32,
    pub kind: FunctionKind,
    pub syntax_kind: FunctionSyntaxKind,
    pub language_mode: LanguageMode,
}

impl PreparsedFunctionStart {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.position == other.position
            && (self.kind == other.kind
                && (self.syntax_kind == other.syntax_kind && self.language_mode == other.language_mode))
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreparsedFunctionState {
    Waiting,
    InWork,
    Done,
    Failed,
}

impl PreparsedFunction {
    #[inline]
    pub unsafe fn new(start: PreparsedFunctionStart, name: Ptr<AstRawString>, expected_end_position: i32) -> Self {
        Self {
            start,
            name,
            expected_end_position,
            state: AtomicPreparsedFunctionState::from_value(PreparsedFunctionState::Waiting),
            language_mode: LanguageMode::Sloppy,
            uses_outer_this: false,
            uses_super_property: false,
            needs_private_name_context_chain_recalc: false,
            allow_eval_cache: false,
            end_position: 0,
            num_parameters: 0,
            function_length: 0,
            num_inner_infos: 0,
            preparse_data_builder: Ptr::null(),
            produced_preparse_data: Ptr::null(),
            free_variables: Vector::new(),
            private_names: Vector::new(),
            use_counters: Vector::new(),
        }
    }

    /// Whether this is the function with this start and name. If the other threads
    /// are wrong about where a function ends, they can see functions that aren't
    /// there, or another name in front of a real one. The name counts only where
    /// the function declares it.
    #[inline]
    pub unsafe fn is(&self, other: PreparsedFunctionStart, other_name: Ptr<AstRawString>) -> bool {
        self.start.eq(other)
            && (!matches!(self.start.syntax_kind, FunctionSyntaxKind::NamedExpression)
                || (self.name.hash() == other_name.hash() && AstRawString::equal(self.name, other_name)))
    }

    /// Whether the caller is now the one who has to preparse it.
    #[inline]
    pub unsafe fn try_claim(&self) -> bool {
        let mut expected = PreparsedFunctionState::Waiting;
        AtomicBaseFalse::<PreparsedFunctionState, __cxx_atomic_base_impl<PreparsedFunctionState>>::load(&self.state, MEMORY_ORDER_RELAXED) == expected && AtomicBaseFalse::<PreparsedFunctionState, __cxx_atomic_base_impl<PreparsedFunctionState>>::compare_exchange_strong_with_memory_order(&self.state, expected.p(), PreparsedFunctionState::InWork, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQUIRE)
    }
}

/// What is in front of the parameters of a method in a class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MethodHead {
    /// Of the parenthesis behind the name.
    pub position: i32,
    pub kind: FunctionKind,
    pub is_constructor: bool,
}

/// Preparses the functions of a large script on other threads, while the main
/// thread parses the script.
///
/// Since the result for a function depends only on what is in
/// {PreparsedFunction} above, it doesn't matter who gets it, nor when. One of
/// the threads runs ahead: it preparses the whole script, but goes past all
/// functions that aren't likely to be called at once, and only looks for their
/// ends by counting brackets. Others preparse these functions, many at a time.
/// When the main thread comes to a function that is done, it takes the result.
/// If nobody has begun with it, the main thread does it itself, as it does
/// without this class.
///
/// Nothing breaks if the first thread is wrong about where a function ends, or
/// if it doesn't see an error: then there are only functions that nobody asks
/// for.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelPreparser {
    /// About the script.
    pub flags: UnoptimizedCompileFlags,
    pub language_mode: LanguageMode,
    pub has_module_in_scope_chain: bool,
    pub hash_seed: HashSeed,
    pub allocator: Ptr<AccountingAllocator>,
    pub ast_string_constants: Ptr<AstStringConstants>,
    /// One of these is empty.
    pub one_byte_source: Vector<u8>,
    pub two_byte_source: Vector<u16>,
    pub no_gc: optional_3<DisallowGarbageCollection>,
    pub job: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub stop: AtomicBool,
    pub has_scout: AtomicBool,
    pub scout_is_done: AtomicBool,
    pub workers:
        [unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>; ParallelPreparser::MAX_WORKERS],
    /// The memory of the results of each worker.
    pub zones: VectorZone,
    /// For the main thread.
    pub first_batch: ParallelPreparserBatch,
    pub batch: Ptr<ParallelPreparserBatch>,
    pub next: Ptr<PreparsedFunction>,
    /// The one that the main thread keeps for itself.
    pub reserved: Ptr<PreparsedFunction>,
    /// For the other threads.
    pub mutex: Mutex,
    pub last_batch: Ptr<ParallelPreparserBatch>,
    pub next_batch_for_worker: Ptr<ParallelPreparserBatch>,
    pub batches_for_workers: atomic<i32, __atomic_base<i32>>,
    /// Of the script's size.
    pub max_helpers: i32,
    /// Those who preparse functions or wait for them.
    pub helpers: atomic<i32, __atomic_base<i32>>,
    /// Those who are on their way, at first the one who finds the functions, and
    /// the first one who preparses them.
    pub expected_workers: atomic<i32, __atomic_base<i32>>,
}

#[cfg(not(feature = "libv8.so"))]
/// Functions next to each other, for one thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelPreparserBatch {
    pub begin: Ptr<PreparsedFunction>,
    pub end: Ptr<PreparsedFunction>,
    pub next: AtomicPtr<Ptr<ParallelPreparserBatch>>,
}

impl ParallelPreparser {
    /// What is known about the function with this start and name, or nullptr if the
    /// caller has to preparse it. Has to be called in the order of the positions.
    #[inline]
    pub unsafe fn find(&self, start: Ptr<PreparsedFunctionStart>, name: Ptr<AstRawString>) -> Ptr<PreparsedFunction> {
        loop {
            while self.next != self.batch.end {
                if self.next.start.position == start.position {
                    let function = self.next;
                    self.m().next = function.add(1);
                    return if function.is(*start, name) { self.get(function) } else { Ptr::null() };
                }
                if self.next.start.position > start.position {
                    return Ptr::null();
                }
                self.m().next = self.next.add(1);
            }
            let mut batch = self.batch.next.load(MEMORY_ORDER_ACQUIRE);
            if batch.is_null() {
                if !V8_FLAGS.stress_parallel_preparse.to_value() {
                    return Ptr::null();
                }
                batch = self.wait_for_batch();
                if batch.is_null() {
                    return Ptr::null();
                }
            }
            self.m().batch = batch;
            self.m().next = batch.begin;
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl ParallelPreparserBatch {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { begin: Ptr::null(), end: Ptr::null(), next: AtomicPtr::<Ptr<Self>>::from_value(Ptr::null()) }
    }
}

impl ParallelPreparser {
    /// One of them finds the functions, so at first it's one less that preparses.
    pub const MAX_WORKERS: usize = 8;

    /// Of the script, for each of the others.
    pub const MIN_SIZE_FOR_HELPER: usize = (32 * KB) as usize;

    /// How long a worker waits for functions before it gives its thread back.
    pub const MAX_IDLE_TIME_IN_US: i32 = 100;

    #[inline]
    pub unsafe fn is_stopped(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.stop, MEMORY_ORDER_RELAXED)
    }
}

/// For the PreParser that runs ahead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionScout {
    pub owner: Ptr<ParallelPreparser>,
    pub zone: Ptr<Zone>,
    pub delegate: Ptr<JobDelegate>,
    pub functions: vector<FunctionScoutFunction, allocator<FunctionScoutFunction>>,
    pub size: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionScoutFunction {
    pub start: PreparsedFunctionStart,
    pub name: Ptr<AstRawString>,
    pub end_position: i32,
}

impl FunctionScout {
    #[inline]
    pub unsafe fn new(owner: Ptr<ParallelPreparser>, zone: Ptr<Zone>, delegate: Ptr<JobDelegate>) -> Self {
        Self { owner, zone, delegate, functions: vector::new(), size: 0 }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.publish();
        self.functions.destroy();
    }

    /// Of functions that aren't split up. While the main thread is close behind,
    /// it would only have to wait for large ones.
    pub const MAX_FUNCTION_SIZE: i32 = 64 * KB;

    pub const MAX_FIRST_FUNCTION_SIZE: i32 = 16 * KB;

    #[inline]
    pub unsafe fn max_function_size(position: i32) -> i32 {
        rt::clamp(position / 8, Self::MAX_FIRST_FUNCTION_SIZE, Self::MAX_FUNCTION_SIZE)
    }

    /// Of functions in one batch.
    pub const MIN_BATCH_SIZE: i32 = 4 * KB;
}

impl rt::Destroy for FunctionScout {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionScout) { FunctionScout::destroy(&*this) }
}

/// Sixteen characters as bytes. Those above 0xFF turn into 0xFF or 0x00.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextBlock {
    pub bytes: rt::x86::__m128i,
}

impl TextBlock {
    pub const SIZE: i32 = 16;

    #[inline(always)]
    pub unsafe fn new(chars: Ptr<u8>) -> Self { Self { bytes: Self::load(chars.cast()) } }

    #[inline(always)]
    pub unsafe fn from_u16(chars: Ptr<u16>) -> Self {
        Self { bytes: rt::x86::_mm_packus_epi16(Self::load(chars.cast()), Self::load(chars.add(8).cast())) }
    }

    /// Has bit i set if character i is one of these.
    #[inline(always)]
    pub unsafe fn find_73_(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(b'"' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(39));
        found = rt::x86::_mm_or_si128(found, self.equal(b'`' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(b'/' as i8));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn find_126_(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(b'"' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(92));
        found = rt::x86::_mm_or_si128(found, self.equal(b'\n' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(13));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn find_40(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(b'(' as i8));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn find_41(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(b')' as i8));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn find_42(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(b'*' as i8));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn find_47(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(b'/' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(b'[' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(b']' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(92));
        found = rt::x86::_mm_or_si128(found, self.equal(b'\n' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(13));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn find_39(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(39));
        found = rt::x86::_mm_or_si128(found, self.equal(92));
        found = rt::x86::_mm_or_si128(found, self.equal(b'\n' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(13));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn find_10(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(b'\n' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(13));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn find_96(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(b'`' as i8));
        found = rt::x86::_mm_or_si128(found, self.equal(92));
        found = rt::x86::_mm_or_si128(found, self.equal(b'$' as i8));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn find_123(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(b'{' as i8));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn find_125(self) -> u32 {
        let mut found: rt::x86::__m128i = rt::x86::_mm_setzero_si128();
        found = rt::x86::_mm_or_si128(found, self.equal(b'}' as i8));
        rt::x86::_mm_movemask_epi8(found) as u32
    }

    #[inline(always)]
    pub unsafe fn load(chars: Ptr<rt::c_void>) -> rt::x86::__m128i {
        rt::x86::_mm_loadu_si128(chars.raw() as *mut rt::x86::__m128i)
    }

    #[inline(always)]
    pub unsafe fn equal(self, c: i8) -> rt::x86::__m128i {
        rt::x86::_mm_cmpeq_epi8(self.bytes, rt::x86::_mm_set1_epi8(c))
    }
}

/// Finds the end of a function by its brackets. This is much faster than to
/// preparse it, but only a parser knows for sure where a regular expression
/// starts, so this can be wrong.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionEndFinder<Char> {
    /// There is always a bracket at {begin}, so loops backwards end there.
    pub begin: Ptr<Char>,
    pub end: Ptr<Char>,
    pub cursor: Ptr<Char>,
}

impl<Char: Copy> FunctionEndFinder<Char> {
    #[inline]
    pub unsafe fn new(text: Vector<Char>) -> Self {
        Self { begin: text.begin(), end: text.end(), cursor: text.begin() }
    }

    #[inline]
    pub unsafe fn skip_escape(&self) -> bool {
        if self.cursor == self.end {
            return false;
        }
        self.m().cursor = self.cursor.add(1);
        true
    }

    #[inline]
    pub unsafe fn is_keyword_before_expression(&self, last: Ptr<Char>) -> bool
    where
        Self: WordAt<Char>,
    {
        rt::local!(buffer, [i8; 12]);
        let word = <Self as WordAt<Char>>::word_at(self, last, buffer);
        {
            rt::local!(t, [Ptr<i8>; 14]);
            *t.cast::<Ptr<i8>>().m() = c"return".p();
            *t.cast::<Ptr<i8>>().add(1).m() = c"typeof".p();
            *t.cast::<Ptr<i8>>().add(2).m() = c"case".p();
            *t.cast::<Ptr<i8>>().add(3).m() = c"do".p();
            *t.cast::<Ptr<i8>>().add(4).m() = c"else".p();
            *t.cast::<Ptr<i8>>().add(5).m() = c"in".p();
            *t.cast::<Ptr<i8>>().add(6).m() = c"of".p();
            *t.cast::<Ptr<i8>>().add(7).m() = c"instanceof".p();
            *t.cast::<Ptr<i8>>().add(8).m() = c"new".p();
            *t.cast::<Ptr<i8>>().add(9).m() = c"void".p();
            *t.cast::<Ptr<i8>>().add(10).m() = c"delete".p();
            *t.cast::<Ptr<i8>>().add(11).m() = c"throw".p();
            *t.cast::<Ptr<i8>>().add(12).m() = c"await".p();
            *t.cast::<Ptr<i8>>().add(13).m() = c"yield".p();
            let range = initializer_list::<Ptr<i8>>::of(t.raw());
            for keyword in rt::values(range.begin(), range.end()) {
                if eq(word, string_view::from_value(keyword)) {
                    return true;
                }
            }
        }
        false
    }
}

impl FunctionEndFinder<u8> {
    /// {text} starts at the parenthesis in front of the parameters, or at the
    /// brace in front of the body. Returns the length up to the end of the
    /// function, or 0.
    #[inline]
    pub unsafe fn find(&self) -> i32 {
        if *self.cursor == b'(' {
            self.m().cursor = self.cursor.add(1);
            if !self.skip_brackets_40(0) {
                return 0;
            }
            while self.cursor != self.end && *self.cursor != b'{' {
                let v = self.cursor;
                self.m().cursor = v.add(1);
                let c = *v;
                if if c == b'/' { !self.skip_comment() } else { !Self::is_space(c) } {
                    return 0;
                }
            }
            if self.cursor == self.end {
                return 0;
            }
        }
        // DCHECK_EQ('{', *cursor);
        self.m().cursor = self.cursor.add(1);
        if !self.skip_brackets_123(0) {
            return 0;
        }
        rt::ptr_diff(self.cursor, self.begin) as i32
    }

    #[inline]
    pub unsafe fn is_space(c: u8) -> bool { c == b' ' || is_in_range_u8_i8(c, 9, 13) }

    #[inline]
    pub unsafe fn is_name_character(c: u8) -> bool { is_ascii_identifier(c as u32) || c > 0x7F || c == 92 }

    // All of these start behind the character that made them necessary, stop
    // behind the character that ends what they skip, and return false at the end
    // of the text.

    #[inline]
    pub unsafe fn skip_brackets_40(&self, nesting: i32) -> bool {
        let mut depth: i32 = 1;
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            let block = TextBlock::new(self.cursor);
            let others = block.find_73_();
            let opening = block.find_40();
            let closing = block.find_41();
            if others == 0 {
                let closed = count_population_u32(closing) as i32;
                if depth > closed {
                    depth = depth.wrapping_add((count_population_u32(opening) as i32).wrapping_sub(closed));
                    self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
                    continue;
                }
            }
            // One bracket after the other, up to the first of the others.
            let mut brackets = (opening | closing) & (others.wrapping_sub(1) & !others);
            while brackets != 0 {
                let index = count_trailing_zeros_non_zero_u32(brackets) as i32;
                if (closing.wrapping_shr(index as u32) & 1) == 0 {
                    depth = depth.wrapping_add(1);
                } else {
                    depth = depth.wrapping_sub(1);
                    if depth == 0 {
                        self.m().cursor = self.cursor.offset(index.wrapping_add(1) as isize);
                        return true;
                    }
                }
                brackets &= brackets.wrapping_sub(1);
            }
            if others == 0 {
                self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
                continue;
            }
            self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(others).wrapping_add(1) as isize);
            if !self.skip_other(*self.cursor.offset(-1), nesting) {
                return false;
            }
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'(' {
                depth = depth.wrapping_add(1);
            } else if c == b')' {
                depth = depth.wrapping_sub(1);
                if depth == 0 {
                    return true;
                }
            } else if !self.skip_other(c, nesting) {
                return false;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn skip_brackets_123(&self, nesting: i32) -> bool {
        let mut depth: i32 = 1;
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            let block = TextBlock::new(self.cursor);
            let others = block.find_73_();
            let opening = block.find_123();
            let closing = block.find_125();
            if others == 0 {
                let closed = count_population_u32(closing) as i32;
                if depth > closed {
                    depth = depth.wrapping_add((count_population_u32(opening) as i32).wrapping_sub(closed));
                    self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
                    continue;
                }
            }
            // One bracket after the other, up to the first of the others.
            let mut brackets = (opening | closing) & (others.wrapping_sub(1) & !others);
            while brackets != 0 {
                let index = count_trailing_zeros_non_zero_u32(brackets) as i32;
                if (closing.wrapping_shr(index as u32) & 1) == 0 {
                    depth = depth.wrapping_add(1);
                } else {
                    depth = depth.wrapping_sub(1);
                    if depth == 0 {
                        self.m().cursor = self.cursor.offset(index.wrapping_add(1) as isize);
                        return true;
                    }
                }
                brackets &= brackets.wrapping_sub(1);
            }
            if others == 0 {
                self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
                continue;
            }
            self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(others).wrapping_add(1) as isize);
            if !self.skip_other(*self.cursor.offset(-1), nesting) {
                return false;
            }
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'{' {
                depth = depth.wrapping_add(1);
            } else if c == b'}' {
                depth = depth.wrapping_sub(1);
                if depth == 0 {
                    return true;
                }
            } else if !self.skip_other(c, nesting) {
                return false;
            }
        }
        false
    }

    /// What can have brackets in it that don't count.
    #[inline]
    pub unsafe fn skip_other(&self, c: u8, nesting: i32) -> bool {
        match c {
            b'"' => self.skip_string_34(),
            b'\'' => self.skip_string_39(),
            b'`' => self.skip_template(nesting),
            b'/' => {
                if self.cursor != self.end && (*self.cursor == b'/' || *self.cursor == b'*') {
                    return self.skip_comment();
                }
                self.is_division(self.cursor.sub(1)) || self.skip_regexp()
            }
            _ => true,
        }
    }

    /// Returns the first of these characters, or 0 at the end of the text.
    #[inline(always)]
    pub unsafe fn skip_to_34(&self) -> u8 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::new(self.cursor).find_126_();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'"' || (c == 92 || (c == b'\n' || c == 13)) {
                return c;
            }
        }
        0
    }

    #[inline(always)]
    pub unsafe fn skip_to_42(&self) -> u8 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::new(self.cursor).find_42();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'*' {
                return c;
            }
        }
        0
    }

    #[inline(always)]
    pub unsafe fn skip_to_47(&self) -> u8 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::new(self.cursor).find_47();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'/' || (c == b'[' || (c == b']' || (c == 92 || (c == b'\n' || c == 13)))) {
                return c;
            }
        }
        0
    }

    #[inline(always)]
    pub unsafe fn skip_to_39(&self) -> u8 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::new(self.cursor).find_39();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == 39 || (c == 92 || (c == b'\n' || c == 13)) {
                return c;
            }
        }
        0
    }

    #[inline(always)]
    pub unsafe fn skip_to_10(&self) -> u8 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::new(self.cursor).find_10();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'\n' || c == 13 {
                return c;
            }
        }
        0
    }

    #[inline(always)]
    pub unsafe fn skip_to_96(&self) -> u8 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::new(self.cursor).find_96();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'`' || (c == 92 || c == b'$') {
                return c;
            }
        }
        0
    }

    #[inline]
    pub unsafe fn skip_string_34(&self) -> bool {
        loop {
            let c = self.skip_to_34();
            if c == b'"' {
                return true;
            }
            if c != 92 || !self.skip_escape() {
                return false;
            }
        }
    }

    #[inline]
    pub unsafe fn skip_string_39(&self) -> bool {
        loop {
            let c = self.skip_to_39();
            if c == 39 {
                return true;
            }
            if c != 92 || !self.skip_escape() {
                return false;
            }
        }
    }

    #[inline]
    pub unsafe fn skip_template(&self, nesting: i32) -> bool {
        loop {
            let c = self.skip_to_96();
            if c == b'`' {
                return true;
            }
            if c == 92 {
                if !self.skip_escape() {
                    return false;
                }
            } else if c != b'$' || self.cursor == self.end {
                return false;
            } else if *self.cursor == b'{' {
                self.m().cursor = self.cursor.add(1);
                if nesting == MAX_NESTING {
                    return false;
                }
                if !self.skip_brackets_123(nesting.wrapping_add(1)) {
                    return false;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn skip_comment(&self) -> bool {
        if self.cursor == self.end {
            return false;
        }
        let v = self.cursor;
        self.m().cursor = v.add(1);
        let c = *v;
        if c == b'/' {
            return self.skip_to_10() != 0;
        }
        if c != b'*' {
            return false;
        }
        while self.skip_to_42() != 0 {
            if self.cursor == self.end {
                return false;
            }
            if *self.cursor == b'/' {
                self.m().cursor = self.cursor.add(1);
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn skip_regexp(&self) -> bool {
        let mut in_class = false;
        loop {
            match self.skip_to_47() {
                b'/' => {
                    if !in_class {
                        return true;
                    }
                }
                b'[' => {
                    in_class = true;
                }
                b']' => {
                    in_class = false;
                }
                b'\\' => {
                    if !self.skip_escape() {
                        return false;
                    }
                }
                _ => return false,
            }
        }
    }

    /// Whether what is in front of the slash is most likely a value.
    #[inline]
    pub unsafe fn is_division(&self, slash: Ptr<u8>) -> bool {
        let mut p = slash.sub(1);
        while Self::is_space(*p) {
            p = p.sub(1);
        }
        if Self::is_name_character(*p) {
            return !self.is_keyword_before_expression(p);
        }
        match *p {
            b')' => !self.is_end_of_head(p),
            b']' | b'"' | b'\'' | b'`' | b'.' => true,
            b'+' | b'-' => {
                // After ++ and --. The end of a block is in front of an expression
                // more often than the end of an object is in front of a division.
                *p.offset(-1) == *p
            }
            _ => false,
        }
    }

    /// The word that ends at {last}.
    #[inline]
    pub unsafe fn word_at(&self, last: Ptr<u8>, buffer: Ptr<[i8; 12]>) -> string_view {
        let mut first = last;
        while Self::is_name_character(*first.offset(-1)) {
            first = first.sub(1);
        }
        let length = rt::ptr_diff(last, first).wrapping_add(1) as usize;
        // A property can have any name.
        if length > rt::len(buffer) || *first.offset(-1) == b'.' {
            return string_view::new();
        }
        for i in 0..length {
            *buffer.cast::<i8>().add(i).m() = if *first.add(i) <= 0x7F { *first.add(i) as i8 } else { b' ' as i8 };
        }
        string_view::with_value(buffer.cast(), length)
    }

    /// Whether the parenthesis at {close} ends the head of a statement.
    #[inline]
    pub unsafe fn is_end_of_head(&self, close: Ptr<u8>) -> bool {
        let mut depth: i32 = 1;
        let mut p = close.sub(1);
        let limit = p.offset(rt::ptr_diff(p, self.begin).min(256).wrapping_neg());
        loop {
            if p == limit {
                return false;
            }
            if *p == b')' {
                depth = depth.wrapping_add(1);
            }
            if *p == b'(' && {
                depth = depth.wrapping_sub(1);
                depth
            } == 0
            {
                break;
            }
            p = p.sub(1);
        }
        p = p.sub(1);
        while Self::is_space(*p) {
            p = p.sub(1);
        }
        if !Self::is_name_character(*p) {
            return false;
        }
        rt::local!(buffer, [i8; 12]);
        let word = self.word_at(p, buffer);
        eq(word, string_view::of(c"if"))
            || eq(word, string_view::of(c"while"))
            || eq(word, string_view::of(c"for"))
            || eq(word, string_view::of(c"with"))
    }
}

impl FunctionEndFinder<u16> {
    #[inline]
    pub unsafe fn find(&self) -> i32 {
        if *self.cursor == b'(' as u16 {
            self.m().cursor = self.cursor.add(1);
            if !self.skip_brackets_40(0) {
                return 0;
            }
            while self.cursor != self.end && *self.cursor != b'{' as u16 {
                let v = self.cursor;
                self.m().cursor = v.add(1);
                let c = *v;
                if if c == b'/' as u16 { !self.skip_comment() } else { !Self::is_space(c) } {
                    return 0;
                }
            }
            if self.cursor == self.end {
                return 0;
            }
        }
        // DCHECK_EQ('{', *cursor);
        self.m().cursor = self.cursor.add(1);
        if !self.skip_brackets_123(0) {
            return 0;
        }
        rt::ptr_diff(self.cursor, self.begin) as i32
    }

    #[inline]
    pub unsafe fn is_space(c: u16) -> bool { c == b' ' as u16 || is_in_range_u16(c, 9, 13) }

    #[inline]
    pub unsafe fn is_name_character(c: u16) -> bool { is_ascii_identifier(c as u32) || c > 0x7F || c == 92 }

    #[inline]
    pub unsafe fn skip_brackets_40(&self, nesting: i32) -> bool {
        let mut depth: i32 = 1;
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            let block = TextBlock::from_u16(self.cursor);
            let others = block.find_73_();
            let opening = block.find_40();
            let closing = block.find_41();
            if others == 0 {
                let closed = count_population_u32(closing) as i32;
                if depth > closed {
                    depth = depth.wrapping_add((count_population_u32(opening) as i32).wrapping_sub(closed));
                    self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
                    continue;
                }
            }
            // One bracket after the other, up to the first of the others.
            let mut brackets = (opening | closing) & (others.wrapping_sub(1) & !others);
            while brackets != 0 {
                let index = count_trailing_zeros_non_zero_u32(brackets) as i32;
                if (closing.wrapping_shr(index as u32) & 1) == 0 {
                    depth = depth.wrapping_add(1);
                } else {
                    depth = depth.wrapping_sub(1);
                    if depth == 0 {
                        self.m().cursor = self.cursor.offset(index.wrapping_add(1) as isize);
                        return true;
                    }
                }
                brackets &= brackets.wrapping_sub(1);
            }
            if others == 0 {
                self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
                continue;
            }
            self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(others).wrapping_add(1) as isize);
            if !self.skip_other(*self.cursor.offset(-1), nesting) {
                return false;
            }
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'(' as u16 {
                depth = depth.wrapping_add(1);
            } else if c == b')' as u16 {
                depth = depth.wrapping_sub(1);
                if depth == 0 {
                    return true;
                }
            } else if !self.skip_other(c, nesting) {
                return false;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn skip_brackets_123(&self, nesting: i32) -> bool {
        let mut depth: i32 = 1;
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            let block = TextBlock::from_u16(self.cursor);
            let others = block.find_73_();
            let opening = block.find_123();
            let closing = block.find_125();
            if others == 0 {
                let closed = count_population_u32(closing) as i32;
                if depth > closed {
                    depth = depth.wrapping_add((count_population_u32(opening) as i32).wrapping_sub(closed));
                    self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
                    continue;
                }
            }
            // One bracket after the other, up to the first of the others.
            let mut brackets = (opening | closing) & (others.wrapping_sub(1) & !others);
            while brackets != 0 {
                let index = count_trailing_zeros_non_zero_u32(brackets) as i32;
                if (closing.wrapping_shr(index as u32) & 1) == 0 {
                    depth = depth.wrapping_add(1);
                } else {
                    depth = depth.wrapping_sub(1);
                    if depth == 0 {
                        self.m().cursor = self.cursor.offset(index.wrapping_add(1) as isize);
                        return true;
                    }
                }
                brackets &= brackets.wrapping_sub(1);
            }
            if others == 0 {
                self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
                continue;
            }
            self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(others).wrapping_add(1) as isize);
            if !self.skip_other(*self.cursor.offset(-1), nesting) {
                return false;
            }
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'{' as u16 {
                depth = depth.wrapping_add(1);
            } else if c == b'}' as u16 {
                depth = depth.wrapping_sub(1);
                if depth == 0 {
                    return true;
                }
            } else if !self.skip_other(c, nesting) {
                return false;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn skip_other(&self, c: u16, nesting: i32) -> bool {
        match c {
            34 /* '"' */ => self.skip_string_34(),
            39 /* '\'' */ => self.skip_string_39(),
            96 /* '`' */ => self.skip_template(nesting),
            47 /* '/' */ => {
                if self.cursor != self.end && (*self.cursor == b'/' as u16 || *self.cursor == b'*' as u16) {
                    return self.skip_comment();
                }
                self.is_division(self.cursor.sub(1)) || self.skip_regexp()
            }
            _ => true,
        }
    }

    #[inline(always)]
    pub unsafe fn skip_to_34(&self) -> u16 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::from_u16(self.cursor).find_126_();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'"' as u16 || (c == 92 || (c == b'\n' as u16 || c == 13)) {
                return c;
            }
        }
        0
    }

    #[inline(always)]
    pub unsafe fn skip_to_42(&self) -> u16 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::from_u16(self.cursor).find_42();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'*' as u16 {
                return c;
            }
        }
        0
    }

    #[inline(always)]
    pub unsafe fn skip_to_47(&self) -> u16 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::from_u16(self.cursor).find_47();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'/' as u16
                || (c == b'[' as u16 || (c == b']' as u16 || (c == 92 || (c == b'\n' as u16 || c == 13))))
            {
                return c;
            }
        }
        0
    }

    #[inline(always)]
    pub unsafe fn skip_to_39(&self) -> u16 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::from_u16(self.cursor).find_39();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == 39 || (c == 92 || (c == b'\n' as u16 || c == 13)) {
                return c;
            }
        }
        0
    }

    #[inline(always)]
    pub unsafe fn skip_to_10(&self) -> u16 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::from_u16(self.cursor).find_10();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'\n' as u16 || c == 13 {
                return c;
            }
        }
        0
    }

    #[inline(always)]
    pub unsafe fn skip_to_96(&self) -> u16 {
        while rt::ptr_diff(self.end, self.cursor) >= TextBlock::SIZE as isize {
            'next: {
                let found = TextBlock::from_u16(self.cursor).find_96();
                if found == 0 {
                    break 'next;
                }
                self.m().cursor = self.cursor.offset(count_trailing_zeros_non_zero_u32(found).wrapping_add(1) as isize);
                return *self.cursor.offset(-1);
            }
            self.m().cursor = self.cursor.offset(TextBlock::SIZE as isize);
        }
        while self.cursor != self.end {
            let v = self.cursor;
            self.m().cursor = v.add(1);
            let c = *v;
            if c == b'`' as u16 || (c == 92 || c == b'$' as u16) {
                return c;
            }
        }
        0
    }

    #[inline]
    pub unsafe fn skip_string_34(&self) -> bool {
        loop {
            let c = self.skip_to_34();
            if c == b'"' as u16 {
                return true;
            }
            if c != 92 || !self.skip_escape() {
                return false;
            }
        }
    }

    #[inline]
    pub unsafe fn skip_string_39(&self) -> bool {
        loop {
            let c = self.skip_to_39();
            if c == 39 {
                return true;
            }
            if c != 92 || !self.skip_escape() {
                return false;
            }
        }
    }

    #[inline]
    pub unsafe fn skip_template(&self, nesting: i32) -> bool {
        loop {
            let c = self.skip_to_96();
            if c == b'`' as u16 {
                return true;
            }
            if c == 92 {
                if !self.skip_escape() {
                    return false;
                }
            } else if c != b'$' as u16 || self.cursor == self.end {
                return false;
            } else if *self.cursor == b'{' as u16 {
                self.m().cursor = self.cursor.add(1);
                if nesting == MAX_NESTING {
                    return false;
                }
                if !self.skip_brackets_123(nesting.wrapping_add(1)) {
                    return false;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn skip_comment(&self) -> bool {
        if self.cursor == self.end {
            return false;
        }
        let v = self.cursor;
        self.m().cursor = v.add(1);
        let c = *v;
        if c == b'/' as u16 {
            return self.skip_to_10() != 0;
        }
        if c != b'*' as u16 {
            return false;
        }
        while self.skip_to_42() != 0 {
            if self.cursor == self.end {
                return false;
            }
            if *self.cursor == b'/' as u16 {
                self.m().cursor = self.cursor.add(1);
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn skip_regexp(&self) -> bool {
        let mut in_class = false;
        loop {
            match self.skip_to_47() {
                47 /* '/' */ => {
                    if !in_class {
                        return true;
                    }
                }
                91 /* '[' */ => {
                    in_class = true;
                }
                93 /* ']' */ => {
                    in_class = false;
                }
                92 /* '\\' */ => {
                    if !self.skip_escape() {
                        return false;
                    }
                }
                _ => return false,
            }
        }
    }

    #[inline]
    pub unsafe fn is_division(&self, slash: Ptr<u16>) -> bool {
        let mut p = slash.sub(1);
        while Self::is_space(*p) {
            p = p.sub(1);
        }
        if Self::is_name_character(*p) {
            return !self.is_keyword_before_expression(p);
        }
        match *p {
            41 /* ')' */ => !self.is_end_of_head(p),
            93 /* ']' */ | 34 /* '"' */ | 39 /* '\'' */ | 96 /* '`' */ | 46 /* '.' */ => true,
            43 /* '+' */ | 45 /* '-' */ => {
                // After ++ and --. The end of a block is in front of an expression
                // more often than the end of an object is in front of a division.
                *p.offset(-1) == *p
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn word_at(&self, last: Ptr<u16>, buffer: Ptr<[i8; 12]>) -> string_view {
        let mut first = last;
        while Self::is_name_character(*first.offset(-1)) {
            first = first.sub(1);
        }
        let length = rt::ptr_diff(last, first).wrapping_add(1) as usize;
        // A property can have any name.
        if length > rt::len(buffer) || *first.offset(-1) == b'.' as u16 {
            return string_view::new();
        }
        for i in 0..length {
            *buffer.cast::<i8>().add(i).m() = if *first.add(i) <= 0x7F { *first.add(i) as i8 } else { b' ' as i8 };
        }
        string_view::with_value(buffer.cast(), length)
    }

    #[inline]
    pub unsafe fn is_end_of_head(&self, close: Ptr<u16>) -> bool {
        let mut depth: i32 = 1;
        let mut p = close.sub(1);
        let limit = p.offset(rt::ptr_diff(p, self.begin).min(256).wrapping_neg());
        loop {
            if p == limit {
                return false;
            }
            if *p == b')' as u16 {
                depth = depth.wrapping_add(1);
            }
            if *p == b'(' as u16 && {
                depth = depth.wrapping_sub(1);
                depth
            } == 0
            {
                break;
            }
            p = p.sub(1);
        }
        p = p.sub(1);
        while Self::is_space(*p) {
            p = p.sub(1);
        }
        if !Self::is_name_character(*p) {
            return false;
        }
        rt::local!(buffer, [i8; 12]);
        let word = self.word_at(p, buffer);
        eq(word, string_view::of(c"if"))
            || eq(word, string_view::of(c"while"))
            || eq(word, string_view::of(c"for"))
            || eq(word, string_view::of(c"with"))
    }
}

/// Functions with deeper nested templates aren't worth a stack check.
pub const MAX_NESTING: i32 = 8;

rt::forward!(FunctionEndFinder<u8> as Find: find(&self) -> i32 = Self::find);
rt::forward!(FunctionEndFinder<u16> as Find: find(&self) -> i32 = Self::find);
rt::forward!(FunctionEndFinder<u8> as WordAt<u8>: word_at(&self, last: Ptr<u8>, buffer: Ptr<[i8; 12]>) -> string_view = Self::word_at);
rt::forward!(FunctionEndFinder<u16> as WordAt<u16>: word_at(&self, last: Ptr<u16>, buffer: Ptr<[i8; 12]>) -> string_view = Self::word_at);

pub trait WordAt<Char>: Sized {
    unsafe fn word_at(&self, last: Ptr<Char>, buffer: Ptr<[i8; 12]>) -> string_view;
}

pub unsafe fn static_kind_for(kind: FunctionKind) -> FunctionKind {
    match kind {
        FunctionKind::ConciseMethod => FunctionKind::StaticConciseMethod,
        FunctionKind::AsyncConciseMethod => FunctionKind::StaticAsyncConciseMethod,
        FunctionKind::GetterFunction => FunctionKind::StaticGetterFunction,
        FunctionKind::SetterFunction => FunctionKind::StaticSetterFunction,
        _ => unreachable!(),
    }
}

pub unsafe fn read_method_head_u8(source: Vector<u8>, position: i32) -> optional_3<MethodHead> {
    let mut cursor = source.begin().offset(position as isize);
    let end = source.end();
    while cursor != end && (is_in_range_u8_i8(*cursor, 9, 13) || *cursor == b' ' || *cursor == b';') {
        cursor = cursor.add(1);
    }
    let mut kind = FunctionKind::ConciseMethod;
    let mut is_static = false;
    loop {
        let word = cursor;
        while cursor != end && is_ascii_identifier(*cursor as u32) {
            cursor = cursor.add(1);
        }
        let length = rt::ptr_diff(cursor, word) as usize;
        while cursor != end && *cursor == b' ' {
            cursor = cursor.add(1);
        }
        if cursor == end || length == 0 || is_decimal_digit(*word as u32) {
            return optional_3::new();
        }
        let is = move |other: string_view| equal_with_last2_str(word, word.add(length), other.begin(), other.end());
        if *cursor == b'(' {
            if is_static {
                if is(string_view::of(c"prototype")) {
                    return optional_3::new();
                }
                kind = static_kind_for(kind);
            }
            return optional_3::from_value(MethodHead {
                position: rt::ptr_diff(cursor, source.begin()) as i32,
                kind,
                is_constructor: !is_static && is(string_view::of(c"constructor")),
            });
        }
        // These can be in front of the name. If the next character doesn't belong
        // to a word, the word is the name of a field.
        if !matches!(kind, FunctionKind::ConciseMethod) || word.add(length) == cursor {
            return optional_3::new();
        }
        if is(string_view::of(c"static")) && !is_static {
            is_static = true;
        } else if is(string_view::of(c"get")) {
            kind = FunctionKind::GetterFunction;
        } else if is(string_view::of(c"set")) {
            kind = FunctionKind::SetterFunction;
        } else if is(string_view::of(c"async")) {
            kind = FunctionKind::AsyncConciseMethod;
        } else {
            return optional_3::new();
        }
    }
}

pub unsafe fn read_method_head_u16(source: Vector<u16>, position: i32) -> optional_3<MethodHead> {
    let mut cursor = source.begin().offset(position as isize);
    let end = source.end();
    while cursor != end && (is_in_range_u16(*cursor, 9, 13) || *cursor == b' ' as u16 || *cursor == b';' as u16) {
        cursor = cursor.add(1);
    }
    let mut kind = FunctionKind::ConciseMethod;
    let mut is_static = false;
    loop {
        let word = cursor;
        while cursor != end && is_ascii_identifier(*cursor as u32) {
            cursor = cursor.add(1);
        }
        let length = rt::ptr_diff(cursor, word) as usize;
        while cursor != end && *cursor == b' ' as u16 {
            cursor = cursor.add(1);
        }
        if cursor == end || length == 0 || is_decimal_digit(*word as u32) {
            return optional_3::new();
        }
        let is = move |other: string_view| equal_with_last2_str(word, word.add(length), other.begin(), other.end());
        if *cursor == b'(' as u16 {
            if is_static {
                if is(string_view::of(c"prototype")) {
                    return optional_3::new();
                }
                kind = static_kind_for(kind);
            }
            return optional_3::from_value(MethodHead {
                position: rt::ptr_diff(cursor, source.begin()) as i32,
                kind,
                is_constructor: !is_static && is(string_view::of(c"constructor")),
            });
        }
        // These can be in front of the name. If the next character doesn't belong
        // to a word, the word is the name of a field.
        if !matches!(kind, FunctionKind::ConciseMethod) || word.add(length) == cursor {
            return optional_3::new();
        }
        if is(string_view::of(c"static")) && !is_static {
            is_static = true;
        } else if is(string_view::of(c"get")) {
            kind = FunctionKind::GetterFunction;
        } else if is(string_view::of(c"set")) {
            kind = FunctionKind::SetterFunction;
        } else if is(string_view::of(c"async")) {
            kind = FunctionKind::AsyncConciseMethod;
        } else {
            return optional_3::new();
        }
    }
}

impl PreparsedFunction {
    /// Whether this is all that has to be known about the function if it's right
    /// inside of {outer_scope}.
    pub unsafe fn fits_into(&self, outer_scope: Ptr<Scope>) -> bool {
        // The name `arguments` can be an error in an arrow function in there.
        if is_arrow_function(self.start.kind) && outer_scope.should_ban_arguments() {
            return false;
        }
        if !self.private_names.empty() {
            rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(outer_scope));
            if private_name_scope_iter.done() || private_name_scope_iter.skipped_any_scopes() {
                return false;
            }
        }
        // Private names in the heritage of a class are looked up in another way, and
        // that's saved about the function even if it has none.
        if outer_scope.is_class_scope() && outer_scope.as_class_scope_mut().is_parsing_heritage() {
            return false;
        }
        let mut scope = outer_scope;
        while !scope.is_null() && !scope.is_function_scope() {
            if scope.private_name_lookup_skips_outer_class() {
                return false;
            }
            scope = scope.outer_scope();
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelPreparserJob {
    pub base: JobTask,
    pub owner: Ptr<ParallelPreparser>,
}

rt::derives!(ParallelPreparserJob, base: JobTask);

impl ParallelPreparserJob {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ParallelPreparserJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[inline]
    pub unsafe fn new(owner: Ptr<ParallelPreparser>) -> Self {
        let mut this = Self { base: JobTask::new(), owner };
        this.vptr = Ptr::new(rt::table!(PARALLEL_PREPARSER_JOB_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) { self.owner.work(delegate); }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        worker_count
            .wrapping_add(self.owner.expected_workers.load(MEMORY_ORDER_RELAXED) as usize)
            .min(ParallelPreparser::MAX_WORKERS)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelPreparserJobVtable {
    pub destroy: unsafe fn(*mut ParallelPreparserJob),
    pub delete: unsafe fn(*mut ParallelPreparserJob),
    pub run: unsafe fn(*mut ParallelPreparserJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ParallelPreparserJob, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static PARALLEL_PREPARSER_JOB_VTABLE: rt::Const<(rt::VTable<ParallelPreparserJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParallelPreparserJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
        },
    },));

/// What a thread needs to preparse.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelPreparserWorker {
    pub owner: Ptr<ParallelPreparser>,
    /// For the names and for the results.
    pub result_zone: Ptr<Zone>,
    /// For all else, up to the end of each function.
    pub zone: Zone,
    pub ast_value_factory: AstValueFactory,
    pub stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub scanner: Scanner,
    pub stack_limit: usize,
    pub pending_error_handler: OptionalPendingCompilationErrorHandler,
    pub preparser: OptionalPreParser,
}

impl ParallelPreparserWorker {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.preparser.destroy();
        self.pending_error_handler.destroy();
        self.scanner.destroy();
        self.stream.destroy::<(), (), (), ()>();
        self.ast_value_factory.destroy();
        self.zone.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, owner: Ptr<ParallelPreparser>, result_zone: Ptr<Zone>) {
        self.m().owner = owner;
        self.m().result_zone = result_zone;
        self.zone.construct(owner.allocator, c"parallel-preparser-zone".p());
        self.ast_value_factory.construct(result_zone, owner.ast_string_constants, owner.hash_seed);
        self.m().stream = Self::new_stream(owner);
        self.scanner.construct(self.stream.get(), owner.flags);
        self.m().stack_limit = 0;
        self.m().pending_error_handler = OptionalPendingCompilationErrorHandler::new();
        self.preparser.construct();
        self.scanner.initialize();
        self.new_pre_parser();
    }

    #[inline]
    pub unsafe fn set_stack_limit(&self, stack_limit: usize) {
        self.m().stack_limit = stack_limit;
        self.preparser.arrow_mut().set_stack_limit(stack_limit);
    }

    /// Has to be the first thing that this does.
    #[inline]
    pub unsafe fn find_functions(&self, delegate: Ptr<JobDelegate>) {
        {
            rt::scoped!(FunctionScout, scout = FunctionScout::new(self.owner, self.result_zone, delegate));
            self.preparser.arrow_mut().find_functions(scout.p(), self.owner.language_mode);
        }
        // It may have stopped at an error, which is none if the main thread doesn't
        // find it, too.
        self.zone.reset();
        self.new_pre_parser();
    }

    #[inline]
    pub unsafe fn preparse(&self, function: Ptr<PreparsedFunction>) {
        let success = self.preparser.arrow_mut().pre_parse_function(function);
        self.zone.reset();
        if !success {
            self.new_pre_parser();
        }
        AtomicBaseFalse::<PreparsedFunctionState, __cxx_atomic_base_impl<PreparsedFunctionState>>::store(
            &function.state,
            if success { PreparsedFunctionState::Done } else { PreparsedFunctionState::Failed },
            MEMORY_ORDER_RELEASE,
        );
    }

    #[inline]
    pub unsafe fn new_stream(
        owner: Ptr<ParallelPreparser>,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        if !owner.two_byte_source.empty() {
            return ScannerStream::for_shared_source_u16(owner.two_byte_source, owner.stop.p());
        }
        ScannerStream::for_shared_source(owner.one_byte_source, owner.stop.p())
    }

    /// Without the errors of the last one.
    #[inline]
    pub unsafe fn new_pre_parser(&self) {
        self.scanner.reset_parser_error_flag();
        self.pending_error_handler.emplace_0_2();
        self.preparser.emplace(
            Ptr::to(&mut self.zone.p()),
            Ptr::to(&mut self.scanner.p()),
            self.stack_limit.p(),
            Ptr::to(&mut self.ast_value_factory.p()),
            Ptr::to(&mut self.pending_error_handler.deref_mut_2()),
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut Ptr::null()),
            self.owner.flags.p(),
            Ptr::to(&mut false),
        );
        if self.owner.has_module_in_scope_chain {
            self.preparser.arrow_mut().set_has_module_in_scope_chain();
        }
    }
}

impl ParallelPreparser {
    #[cfg(not(feature = "libv8.so"))]
    /// Returns nullptr if there is nothing to gain, or if it isn't possible. There
    /// must not be a garbage collection until stop() is called, because the other
    /// threads read the source where it is.
    pub unsafe fn start(
        info: Ptr<ParseInfo>,
        source: Tagged<String>,
        has_module_in_scope_chain: bool,
    ) -> unique_ptr<Self, default_delete<Self>> {
        if !V8_FLAGS.parallel_preparse.to_value() {
            return unique_ptr::new();
        }
        if source.length() < V8_FLAGS.parallel_preparse_min_size.to_value().wrapping_mul(KB as u32) {
            return unique_ptr::new();
        }
        // Others would have nothing to do.
        let flags = info.flags();
        if !flags.allow_lazy_compile() || !flags.allow_lazy_parsing() || flags.is_eager() {
            return unique_ptr::new();
        }
        // The text of the script isn't a program, or the PreParser would have to know
        // more about its surroundings.
        if info.is_wrapped_as_function()
            || !info.extension().is_null()
            || flags.is_repl_mode()
            || matches!(flags.parsing_while_debugging(), ParsingWhileDebugging::Yes)
        {
            return unique_ptr::new();
        }
        // These want to see what the main thread does with each function.
        if V8_FLAGS.log_function_events.to_value() {
            return unique_ptr::new();
        }
        if V8::get_current_platform().number_of_worker_threads() < 2 {
            return unique_ptr::new();
        }
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(info, has_module_in_scope_chain);
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, result = unique_ptr::<Self, default_delete<Self>>::with_ptr(p));
        {
            rt::local!(FlatContent, mut content = source.get_flat_content(result.no_gc.deref_mut_2()));
            if !content.is_flat() {
                return unique_ptr::new();
            }
            if content.is_one_byte() {
                result.m().one_byte_source = content.to_one_byte_vector();
            } else {
                result.m().two_byte_source = content.to_uc16_vector();
            }
        }
        result.m().max_helpers =
            rt::clamp(source.length() as usize / Self::MIN_SIZE_FOR_HELPER, 1usize, Self::MAX_WORKERS) as i32;
        {
            rt::temp!(t, unique_ptr<ParallelPreparserJob, default_delete<ParallelPreparserJob>>);
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, t_2 = V8::get_current_platform().post_job(TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<ParallelPreparserJob>({
                *t.p().m() = make_unique(ParallelPreparserJob::new(result.get()));
                t.live()
            }), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_765_VALUE.p() })));
            result.job.assign_move::<(), (), ()>(t_2.p());
        }
        unique_ptr::new_move(result.p())
    }

    pub unsafe fn construct(&self, info: Ptr<ParseInfo>, has_module_in_scope_chain: bool) {
        self.m().flags = *info.flags();
        self.m().language_mode = info.language_mode();
        self.m().has_module_in_scope_chain = has_module_in_scope_chain;
        self.m().hash_seed = info.hash_seed();
        self.m().allocator = info.allocator();
        self.m().ast_string_constants = info.ast_string_constants();
        self.m().one_byte_source = Vector::<u8>::new();
        self.m().two_byte_source = Vector::<u16>::new();
        self.m().no_gc = optional_3::<DisallowGarbageCollection>::new();
        self.m().job = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.m().stop = AtomicBool::from_value(false);
        self.m().has_scout = AtomicBool::from_value(false);
        self.m().scout_is_done = AtomicBool::from_value(false);
        rt::construct_array(
            self.workers.p().cast::<unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>>(),
            rt::len(self.workers.p()),
            |e_1| *e_1.m() = unique_ptr::<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>::new(),
        );
        self.m().zones = VectorZone::new();
        self.m().first_batch = ParallelPreparserBatch::new();
        self.m().batch = self.first_batch.p();
        self.m().next = Ptr::null();
        self.m().reserved = Ptr::null();
        self.mutex.construct();
        self.m().last_batch = self.first_batch.p();
        self.m().next_batch_for_worker = Ptr::null();
        self.m().batches_for_workers = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.m().max_helpers = 0;
        self.m().helpers = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.m().expected_workers = atomic::<i32, __atomic_base<i32>>::from_value(2);
        self.no_gc.emplace_2();
    }

    pub unsafe fn destroy(&self) {
        self.stop();
        self.mutex.destroy();
        self.zones.destroy_2();
        rt::destroy_array(
            self.workers.p().cast::<unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>>(),
            rt::len(self.workers.p()),
        );
        self.job.destroy::<(), (), (), ()>();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Waits until no other thread works for this any more. Of the results, only
    /// the preparse data stays valid.
    pub unsafe fn stop(&self) {
        if eq_unique_ptr(self.job, Ptr::null()) {
            return;
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.stop, true, MEMORY_ORDER_RELAXED);
        self.job.cancel();
        self.job.reset::<(), (), (), ()>(Ptr::null());
        for worker in rt::each_in(self.workers.p()) {
            worker.reset::<(), (), (), ()>(Ptr::null());
        }
        self.no_gc.base.reset();
    }

    pub unsafe fn get(&self, function: Ptr<PreparsedFunction>) -> Ptr<PreparsedFunction> {
        if !V8_FLAGS.stress_parallel_preparse.to_value() {
            if function == self.reserved || function.try_claim() {
                return Ptr::null();
            }
            if matches!(
                AtomicBaseFalse::<PreparsedFunctionState, __cxx_atomic_base_impl<PreparsedFunctionState>>::load(
                    &function.state,
                    MEMORY_ORDER_ACQUIRE
                ),
                PreparsedFunctionState::InWork
            ) {
                // The other thread will be done with this one when it's needed here, and
                // then again with the next one, so both would be as fast as one. Take
                // the next one from it, so that each does every second one.
                let next = function.add(1);
                if next != self.batch.end && next.try_claim() {
                    self.m().reserved = next;
                }
            }
            // Wait for the other thread, but not longer than it would take to begin
            // here again: a pause lasts for about as long as one or two characters.
            let mut patience = function.expected_end_position.wrapping_sub(function.start.position);
            while matches!(
                AtomicBaseFalse::<PreparsedFunctionState, __cxx_atomic_base_impl<PreparsedFunctionState>>::load(
                    &function.state,
                    MEMORY_ORDER_ACQUIRE
                ),
                PreparsedFunctionState::InWork
            ) && {
                let v = patience;
                patience = v.wrapping_sub(1);
                v
            } > 0
            {
                rt::pause();
            }
        } else {
            while (AtomicBaseFalse::<PreparsedFunctionState, __cxx_atomic_base_impl<PreparsedFunctionState>>::load(
                &function.state,
                MEMORY_ORDER_ACQUIRE,
            ) as u8)
                < PreparsedFunctionState::Done as u8
            {
                rt::pause();
            }
        }
        if matches!(
            AtomicBaseFalse::<PreparsedFunctionState, __cxx_atomic_base_impl<PreparsedFunctionState>>::load(
                &function.state,
                MEMORY_ORDER_ACQUIRE
            ),
            PreparsedFunctionState::Done
        ) {
            function
        } else {
            Ptr::null()
        }
    }

    /// Reads the next method of a class without the scanner. {position} is between
    /// two members of the class. Only for plain methods, getters, setters and
    /// async methods whose names are ASCII identifiers. Returns nothing for all
    /// other members, and if there is a comment, or an error in the head.
    pub unsafe fn read_method_head(&self, position: i32) -> optional_3<MethodHead> {
        if self.two_byte_source.empty() {
            read_method_head_u8(self.one_byte_source, position)
        } else {
            read_method_head_u16(self.two_byte_source, position)
        }
    }

    pub unsafe fn wait_for_batch(&self) -> Ptr<ParallelPreparserBatch> {
        while !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.scout_is_done, MEMORY_ORDER_ACQUIRE) {
            let batch = self.batch.next.load(MEMORY_ORDER_ACQUIRE);
            if !batch.is_null() {
                return batch;
            }
            rt::pause();
        }
        self.batch.next.load(MEMORY_ORDER_ACQUIRE)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// The other threads.
    pub unsafe fn work(&self, delegate: Ptr<JobDelegate>) {
        let id = delegate.get_task_id() as usize;
        let _cmp = id < Self::MAX_WORKERS;
        rt::check!(_cmp, v8_fatal, c"id < kMaxWorkers");
        if eq_unique_ptr(
            *self
                .workers
                .p()
                .cast::<unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>>()
                .add(id),
            Ptr::null(),
        ) {
            rt::scoped!(unique_ptr<Zone, default_delete<Zone>>, zone = make_unique_zone(self.allocator, c"parallel-preparser-results".p()));
            self.workers
                .p()
                .cast::<unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>>()
                .add(id)
                .assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(make_unique_parallel_preparser_worker(self.p(), zone.get())).0,
                ));
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            self.zones.push_back(zone.p());
        }
        let worker = self
            .workers
            .p()
            .cast::<unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>>()
            .add(id)
            .get();
        worker.set_stack_limit(
            get_current_stack_position().wrapping_sub(V8_FLAGS.stack_size.to_value().wrapping_mul(KB) as usize),
        );
        // Nobody waits for this one any more. More may have come than were expected.
        let mut expected = self.expected_workers.load(MEMORY_ORDER_RELAXED);
        while expected > 0
            && !self.expected_workers.compare_exchange_weak(
                expected.p(),
                expected.wrapping_sub(1),
                MEMORY_ORDER_RELAXED,
            )
        {}
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(&self.has_scout, true, MEMORY_ORDER_RELAXED)
        {
            worker.find_functions(delegate);
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                &self.scout_is_done,
                true,
                MEMORY_ORDER_RELEASE,
            );
        }
        self.helpers.fetch_add(1, MEMORY_ORDER_RELAXED);
        loop {
            let batch = self.wait_for_batch_for_worker();
            if batch.is_null() {
                break;
            }
            let mut it = batch.begin;
            while it != batch.end {
                if self.is_stopped() {
                    break;
                }
                // If there is more to do than this, the next one has to come. That's not
                // left to the thread that finds the functions, since others wait for it,
                // and waking up a thread takes as long as to preparse a few functions.
                if self.batches_for_workers.load(MEMORY_ORDER_RELAXED)
                    > self.expected_workers.load(MEMORY_ORDER_RELAXED)
                {
                    self.wake_worker(delegate);
                }
                if it.try_claim() {
                    worker.preparse(it);
                }
                it = it.add(1);
            }
        }
        self.helpers.fetch_sub(1, MEMORY_ORDER_RELAXED);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wake_worker(&self, delegate: Ptr<JobDelegate>) {
        if self.helpers.load(MEMORY_ORDER_RELAXED).wrapping_add(self.expected_workers.load(MEMORY_ORDER_RELAXED))
            >= self.max_helpers
        {
            return;
        }
        self.expected_workers.fetch_add(1, MEMORY_ORDER_RELAXED);
        delegate.notify_concurrency_increase();
    }

    pub unsafe fn wait_for_batch_for_worker(&self) -> Ptr<ParallelPreparserBatch> {
        let mut deadline = TimeTicks::new();
        let mut i: i32 = 0;
        'outer: while !self.is_stopped() {
            'next: {
                let batch = self.next_batch_for_worker();
                if !batch.is_null() {
                    return batch;
                }
                if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
                    &self.scout_is_done,
                    MEMORY_ORDER_ACQUIRE,
                ) {
                    return self.next_batch_for_worker();
                }
                rt::pause();
                if i % 64 != 0 {
                    break 'next;
                }
                let now = TimeTicks::now();
                if i == 0 {
                    deadline = now.add(TimeDelta::from_microseconds(Self::MAX_IDLE_TIME_IN_US as isize));
                } else if gt_strong_ordering_2(now.cmp(deadline.base), CmpUnspecifiedParam { _empty: 0 }) {
                    break 'outer;
                }
            }
            i = i.wrapping_add(1);
        }
        Ptr::null()
    }

    pub unsafe fn add_batch(&self, batch: Ptr<ParallelPreparserBatch>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.last_batch.next.store(batch, MEMORY_ORDER_RELEASE);
        self.m().last_batch = batch;
        if self.next_batch_for_worker.is_null() {
            self.m().next_batch_for_worker = batch;
        }
        self.batches_for_workers.fetch_add(1, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn next_batch_for_worker(&self) -> Ptr<ParallelPreparserBatch> {
        if self.batches_for_workers.load(MEMORY_ORDER_RELAXED) == 0 {
            return Ptr::null();
        }
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let batch = self.next_batch_for_worker;
        if batch.is_null() {
            return Ptr::null();
        }
        self.m().next_batch_for_worker = batch.next.load(MEMORY_ORDER_RELAXED);
        self.batches_for_workers.fetch_sub(1, MEMORY_ORDER_RELAXED);
        batch
    }
}

pub trait Find: Sized {
    unsafe fn find(&self) -> i32;
}

impl FunctionScout {
    /// The length of what is at {position}, or 0.
    pub unsafe fn find_end<Char: Copy>(source: Vector<Char>, position: i32) -> i32
    where
        FunctionEndFinder<Char>: Find,
    {
        let limit = source.size().min((position as usize).wrapping_add(Self::max_function_size(position) as usize));
        <FunctionEndFinder<Char> as Find>::find(&Ptr::to(&mut FunctionEndFinder::new(
            source.sub_vector(position as usize, limit),
        )))
    }

    /// Leaves the function to other threads and returns the position after its
    /// end. Returns 0 if it's too large for that, or if its end isn't clear.
    /// {position} is that of the parenthesis in front of the parameters, or if
    /// these are parsed already, that of the brace in front of the body.
    pub unsafe fn leave(&self, start: Ptr<PreparsedFunctionStart>, name: Ptr<AstRawString>, position: i32) -> i32 {
        if self.owner.is_stopped() {
            return 0;
        }
        // Otherwise only functions inside of large ones would come to the main
        // thread's preparser, and tests are small.
        if V8_FLAGS.stress_parallel_preparse.to_value() && start.position % 2 != 0 {
            return 0;
        }
        let length: i32 = if self.owner.two_byte_source.empty() {
            Self::find_end(self.owner.one_byte_source, position)
        } else {
            Self::find_end(self.owner.two_byte_source, position)
        };
        if length == 0 {
            return 0;
        }
        let end_position = position.wrapping_add(length);
        let has_name = matches!(start.syntax_kind, FunctionSyntaxKind::NamedExpression);
        self.functions.push_back(Ptr::to(&mut FunctionScoutFunction {
            start: *start,
            name: if has_name { name } else { Ptr::null() },
            end_position,
        }));
        self.m().size = self.size.wrapping_add(end_position.wrapping_sub(start.position));
        if self.size >= Self::MIN_BATCH_SIZE || V8_FLAGS.stress_parallel_preparse.to_value() {
            self.publish();
        }
        end_position
    }

    /// Leaves the next methods of a class, as long as ParallelPreparser can read
    /// their heads. {position} is between two members. Returns the end of the last
    /// of them, or {position}.
    pub unsafe fn leave_methods(&self, mut position: i32, has_extends: bool) -> i32 {
        loop {
            let head = self.owner.read_method_head(position);
            if !head.to_bool() {
                break;
            }
            let mut kind = head.arrow_mut().kind;
            if head.arrow_mut().is_constructor {
                kind = if has_extends { FunctionKind::DerivedConstructor } else { FunctionKind::BaseConstructor };
            }
            let end_position = self.leave(
                Ptr::to(&mut PreparsedFunctionStart {
                    position: head.arrow_mut().position,
                    kind,
                    syntax_kind: FunctionSyntaxKind::AccessorOrMethod,
                    language_mode: LanguageMode::Strict,
                }),
                Ptr::null(),
                head.arrow_mut().position,
            );
            if end_position == 0 {
                break;
            }
            position = end_position;
        }
        position
    }

    pub unsafe fn publish(&self) {
        if self.functions.empty() {
            return;
        }
        let count = self.functions.size();
        let batch = self.zone.make(ParallelPreparserBatch::new());
        batch.m().begin = self.zone.allocate_array::<PreparsedFunction>(count);
        batch.m().end = batch.begin;
        for function in rt::each(self.functions.begin_mut().__i, self.functions.end_mut().__i) {
            let v = batch.end;
            batch.m().end = v.add(1);
            rt::new_at(v, PreparsedFunction::new(function.start, function.name, function.end_position));
        }
        self.functions.clear();
        self.m().size = 0;
        self.owner.add_batch(batch);
        if self.owner.helpers.load(MEMORY_ORDER_RELAXED) == 0
            && self.owner.expected_workers.load(MEMORY_ORDER_RELAXED) == 0
        {
            self.owner.wake_worker(self.delegate);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/parsing/parallel_preparser.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
