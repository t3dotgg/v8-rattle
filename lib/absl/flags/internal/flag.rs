//
// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/flags/internal/flag.h

use std::marker::PhantomData;
use crate::imports::{flag_impl_vtable, name, read, read_one_bool, read_one_word, register_command_line_flag, set_callback};
use crate::lib::absl::base::call_once::once_flag;
use crate::lib::absl::base::fast_type_id::{
    fast_type_id_bool, fast_type_id_bool_optional, fast_type_id_duration, fast_type_id_string_basic_string,
    fast_type_id_string_optional, fast_type_id_time_budget_type, fast_type_id_usize, fast_type_id_usize_optional,
};
use crate::lib::absl::flags::commandlineflag::CommandLineFlag;
use crate::lib::absl::flags::internal::sequence_lock::SequenceLock;
use crate::lib::absl::flags::marshalling::{
    parse_flag, unparse_flag, unparse_flag_bool, unparse_flag_string, unparse_flag_usize,
};
use crate::lib::absl::synchronization::mutex::Mutex;
use crate::lib::absl::time::time::Duration;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicMaskedPointer, MEMORY_ORDER_ACQUIRE, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::bit::bit_cast;
use crate::lib::memory::{AllocatorTraitsAlignedSpace, allocator, allocator_traits};
use crate::lib::optional::{OptionalStringBasicString, optional_2};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::typeinfo::type_info;
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{
    AbslFlagDefaultGenForcontinueAfterCrash, AbslFlagDefaultGenForcorpusDatabase, AbslFlagDefaultGenForexecutionId,
    AbslFlagDefaultGenForfuzz, AbslFlagDefaultGenForfuzzFor, AbslFlagDefaultGenForinternalCentipedeCommand,
    AbslFlagDefaultGenForinternalCrashingInputToReproduce, AbslFlagDefaultGenForinternalOverrideFuzzTest,
    AbslFlagDefaultGenForinternalOverrideTotalTimeLimit, AbslFlagDefaultGenForjobs, AbslFlagDefaultGenForlistFuzzTests,
    AbslFlagDefaultGenForprintSubprocessLog, AbslFlagDefaultGenForreplayCorpus, AbslFlagDefaultGenForreplayCorpusFor,
    AbslFlagDefaultGenForreplayCrashAttempts, AbslFlagDefaultGenForreproduceFindingsAsSeparateTests,
    AbslFlagDefaultGenForrssLimitMb, AbslFlagDefaultGenForstackLimitKb, AbslFlagDefaultGenForsubprocessCleanupTimeout,
    AbslFlagDefaultGenFortimeBudgetType, AbslFlagDefaultGenFortimeLimitPerInput, AbslFlagDefaultGenForunguided,
    AbslFlagDefaultGenForupdateCorpusDatabase,
};
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;
use rt::{Place as _, Ptr, Text as _};

//
// Flag value type operations, eg., parsing, copying, etc. are provided
// by function specific to that type with a signature matching FlagOpFn.

pub type FlagOp = i32;
pub mod flag_op {
    pub const ALLOC: i32 = 0;
    pub const DELETE: i32 = 1;
    pub const COPY: i32 = 2;
    pub const COPY_CONSTRUCT: i32 = 3;
    pub const SIZEOF: i32 = 4;
    pub const FAST_TYPE_ID: i32 = 5;
    pub const RUNTIME_TYPE_ID: i32 = 6;
    pub const PARSE: i32 = 7;
    pub const UNPARSE: i32 = 8;
    pub const VALUE_OFFSET: i32 = 9;
}

/// Returns an address of RTTI's typeid(T).
#[inline]
pub unsafe fn gen_runtime_type_id() -> Ptr<type_info> { Ptr::null() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray<const N: usize> {
    pub value: [i8; N],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpMsg {
    pub literal: Ptr<i8>,
}

impl FlagHelpMsg {
    #[inline(always)]
    pub unsafe fn gen_func(&self) -> Ptr<Option<unsafe extern "C" fn(*mut string)>> {
        Ptr::new(&raw const self.literal as *mut Option<unsafe extern "C" fn(*mut string)>)
    }
}

impl FlagHelpMsg {
    #[inline]
    pub unsafe fn new(help_msg: Ptr<i8>) -> Self { Self { literal: help_msg } }
}

pub type FlagHelpKind = u8;
pub mod flag_help_kind {
    pub const LITERAL: u8 = 0;
    pub const GEN_FUNC: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpArg {
    pub source: FlagHelpMsg,
    pub kind: FlagHelpKind,
}

/// These two help_arg overloads allows us to select at compile time one of two
/// way to pass Help argument to absl::Flag. We'll be passing
/// AbslFlagHelpGenFor##name as Gen and integer 0 as a single argument to prefer
/// first overload if possible. If help message is evaluatable on constexpr
/// context We'll be able to make FixedCharArray out of it and we'll choose first
/// overload. In this case the help message expression is immediately evaluated
/// and is used to construct the absl::Flag. No additional code is generated by
/// ABSL_FLAG Otherwise SFINAE kicks in and first overload is dropped from the
/// consideration, in which case the second overload will be used. The second
/// overload does not attempt to evaluate the help message expression
/// immediately and instead delays the evaluation by returning the function
/// pointer (&T::NonConst) generating the help message when necessary. This is
/// evaluatable in constexpr context, but the cost is an extra function being
/// generated in the ABSL_FLAG code.
#[inline]
pub unsafe fn help_arg<const N: usize>(value: Ptr<FixedCharArray<N>>) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(value.value.p().cast()), kind: flag_help_kind::LITERAL }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefaultSrc {
    pub long_value: isize,
}

impl FlagDefaultSrc {
    #[inline(always)]
    pub unsafe fn bool_value(&self) -> Ptr<bool> { Ptr::new(&raw const self.long_value as *mut bool) }

    #[inline(always)]
    pub unsafe fn short_value(&self) -> Ptr<i16> { Ptr::new(&raw const self.long_value as *mut i16) }

    #[inline(always)]
    pub unsafe fn unsigned_short_value(&self) -> Ptr<u16> { Ptr::new(&raw const self.long_value as *mut u16) }

    #[inline(always)]
    pub unsafe fn int_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.long_value as *mut i32) }

    #[inline(always)]
    pub unsafe fn unsigned_int_value(&self) -> Ptr<u32> { Ptr::new(&raw const self.long_value as *mut u32) }

    #[inline(always)]
    pub unsafe fn unsigned_long_value(&self) -> Ptr<usize> { Ptr::new(&raw const self.long_value as *mut usize) }

    #[inline(always)]
    pub unsafe fn long_long_value(&self) -> Ptr<i64> { Ptr::new(&raw const self.long_value as *mut i64) }

    #[inline(always)]
    pub unsafe fn unsigned_long_long_value(&self) -> Ptr<u64> { Ptr::new(&raw const self.long_value as *mut u64) }

    #[inline(always)]
    pub unsafe fn double_value(&self) -> Ptr<f64> { Ptr::new(&raw const self.long_value as *mut f64) }

    #[inline(always)]
    pub unsafe fn float_value(&self) -> Ptr<f32> { Ptr::new(&raw const self.long_value as *mut f32) }

    #[inline(always)]
    pub unsafe fn dynamic_value(&self) -> Ptr<Ptr<rt::c_void>> {
        Ptr::new(&raw const self.long_value as *mut Ptr<rt::c_void>)
    }

    #[inline(always)]
    pub unsafe fn gen_func(&self) -> Ptr<Option<unsafe extern "C" fn(*mut rt::c_void)>> {
        Ptr::new(&raw const self.long_value as *mut Option<unsafe extern "C" fn(*mut rt::c_void)>)
    }
}

impl FlagDefaultSrc {
    #[inline]
    pub unsafe fn new(gen_func_arg: Option<unsafe fn(*mut rt::c_void)>) -> Self {
        let this = Self { long_value: 0 };
        *this.gen_func().m() = rt::c_callback(gen_func_arg);
        this
    }

    #[inline]
    pub unsafe fn from_bool(value: bool) -> Self {
        let this = Self { long_value: 0 };
        *this.bool_value().m() = value;
        this
    }

    #[inline]
    pub unsafe fn from_usize(value: usize) -> Self {
        let this = Self { long_value: 0 };
        *this.unsigned_long_value().m() = value;
        this
    }
}

pub type FlagDefaultKind = u8;
pub mod flag_default_kind {
    pub const DYNAMIC_VALUE: u8 = 0;
    pub const GEN_FUNC: u8 = 1;
    /// for default values UP to one word in size
    pub const ONE_WORD: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefaultArg {
    pub source: FlagDefaultSrc,
    pub kind: FlagDefaultKind,
}

#[inline]
pub unsafe fn init_default_value<T: Copy>(t: T) -> T { t }

#[inline]
pub unsafe fn init_default_value_optional(ret: Ptr<OptionalStringBasicString>, t: Ptr<OptionalStringBasicString>) {
    ret.construct_move(t);
}

#[inline]
pub unsafe fn init_default_value_basic_string(ret: Ptr<string>, t: Ptr<string>) { *ret.m() = string::new_move(t); }

#[inline]
pub unsafe fn default_arg_absl_flag_default_gen_forcontinue_after_crash(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::from_bool(AbslFlagDefaultGenForcontinueAfterCrash { value: false }.value),
        kind: flag_default_kind::ONE_WORD,
    }
}

#[inline]
pub unsafe fn default_arg_absl_flag_default_gen_forlist_fuzz_tests(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::from_bool(AbslFlagDefaultGenForlistFuzzTests { value: false }.value),
        kind: flag_default_kind::ONE_WORD,
    }
}

#[inline]
pub unsafe fn default_arg_absl_flag_default_gen_forprint_subprocess_log(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::from_bool(AbslFlagDefaultGenForprintSubprocessLog { value: false }.value),
        kind: flag_default_kind::ONE_WORD,
    }
}

#[inline]
pub unsafe fn default_arg_absl_flag_default_gen_forreproduce_findings_as_separate_tests(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::from_bool(AbslFlagDefaultGenForreproduceFindingsAsSeparateTests { value: false }.value),
        kind: flag_default_kind::ONE_WORD,
    }
}

#[inline]
pub unsafe fn default_arg_absl_flag_default_gen_forunguided(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::from_bool(AbslFlagDefaultGenForunguided { value: false }.value),
        kind: flag_default_kind::ONE_WORD,
    }
}

#[inline]
pub unsafe fn default_arg_absl_flag_default_gen_forreplay_crash_attempts(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::from_usize(AbslFlagDefaultGenForreplayCrashAttempts { value: 1 }.value),
        kind: flag_default_kind::ONE_WORD,
    }
}

#[inline]
pub unsafe fn default_arg_absl_flag_default_gen_forrss_limit_mb(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::from_usize(AbslFlagDefaultGenForrssLimitMb { value: 0 }.value),
        kind: flag_default_kind::ONE_WORD,
    }
}

#[inline]
pub unsafe fn default_arg_absl_flag_default_gen_forstack_limit_kb(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::from_usize(AbslFlagDefaultGenForstackLimitKb { value: 128 }.value),
        kind: flag_default_kind::ONE_WORD,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forfuzz_for(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForfuzzFor::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forinternal_override_total_time_limit(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternalOverrideTotalTimeLimit::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forreplay_corpus_for(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForreplayCorpusFor::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forsubprocess_cleanup_timeout(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForsubprocessCleanupTimeout::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_fortime_limit_per_input(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenFortimeLimitPerInput::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_fortime_budget_type(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenFortimeBudgetType::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forupdate_corpus_database(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForupdateCorpusDatabase::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forexecution_id(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForexecutionId::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forinternal_centipede_command(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternalCentipedeCommand::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forinternal_crashing_input_to_reproduce(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternalCrashingInputToReproduce::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forinternal_override_fuzz_test(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternalOverrideFuzzTest::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forjobs(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForjobs::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forcorpus_database(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForcorpusDatabase::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forfuzz(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForfuzz::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forreplay_corpus(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForreplayCorpus::gen_plain)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

pub type FlagValueStorageKind = u8;
pub mod flag_value_storage_kind {
    pub const VALUE_AND_INIT_BIT: u8 = 0;
    pub const ONE_WORD_ATOMIC: u8 = 1;
    pub const SEQUENCE_LOCKED: u8 = 2;
    pub const HEAP_ALLOCATED: u8 = 3;
}

/// This constexpr function returns the storage kind for the given flag value
/// type.
#[inline]
pub unsafe fn storage_kind<const N: u8>() -> FlagValueStorageKind { N }

/// This is a base class for the storage classes used by ONE_WORD_ATOMIC and
/// VALUE_AND_INIT_BIT storage kinds. It literally just stores the one word value
/// as an atomic. By default, it is initialized to a magic value that is unlikely
/// a valid value for the flag value type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagOneWordValue {
    pub value: atomic<isize, __atomic_base<isize>>,
}

impl FlagOneWordValue {
    #[inline]
    pub unsafe fn uninitialized() -> isize { -6076574518398440533 }

    #[inline]
    pub unsafe fn new() -> Self { Self { value: atomic::from_value(Self::uninitialized()) } }

    #[inline]
    pub unsafe fn with_isize(v: isize) -> Self { Self { value: atomic::from_value(v) } }
}

/// This class represents a memory layout used by VALUE_AND_INIT_BIT storage kind.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct FlagValueAndInitBit<T> {
    pub value: T,
    /// Use an int instead of a bool to guarantee that a non-zero value has
    /// a bit set.
    pub init: u8,
}

/// This class implements an aligned pointer with two options stored via masks
/// in unused bits of the pointer value (due to alignment requirement).
///  - IsUnprotectedReadCandidate - indicates that the value can be switched to
///    unprotected read without a lock.
///  - HasBeenRead - indicates that the value has been read at least once.
///  - allows_unprotected_read - combination of the two options above and indicates
///    that the value can now be read without a lock.
/// Further details of these options and their use is covered in the description
/// of the FlagValue<T, FlagValueStorageKind::HEAP_ALLOCATED> specialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskedPointer {
    pub ptr: Ptr<rt::c_void>,
}

impl MaskedPointer {
    #[inline]
    pub unsafe fn new(rhs: Ptr<rt::c_void>) -> Self { Self { ptr: rhs } }

    #[inline(always)]
    pub unsafe fn ptr(self) -> Ptr<rt::c_void> {
        Ptr::new((self.ptr.raw() as usize & Self::PTR_VALUE_MASK) as *mut rt::c_void)
    }

    #[inline(always)]
    pub unsafe fn allows_unprotected_read(self) -> bool {
        (self.ptr.raw() as usize & Self::ALLOWS_UNPROTECTED_READ) == Self::ALLOWS_UNPROTECTED_READ
    }

    /// Masks
    /// Indicates that the flag value either default or originated from command
    /// line.
    pub const UNPROTECTED_READ_CANDIDATE: usize = 1;

    /// Indicates that flag has been read.
    pub const HAS_BEEN_READ: usize = 2;

    pub const ALLOWS_UNPROTECTED_READ: usize = Self::UNPROTECTED_READ_CANDIDATE | Self::HAS_BEEN_READ;

    pub const PTR_VALUE_MASK: usize = !Self::ALLOWS_UNPROTECTED_READ;
}

/// This class implements a type erased storage of the heap allocated flag value.
/// It is used as a base class for the storage class for HEAP_ALLOCATED storage
/// kind. The initial_buffer is expected to have an alignment of at least
/// MaskedPointer::required_alignment(), so that the bits used by the
/// MaskedPointer to store masks are set to 0. This guarantees that value starts
/// in an uninitialized state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagMaskedPointerValue {
    pub value: AtomicMaskedPointer,
}

impl FlagMaskedPointerValue {
    #[inline]
    pub unsafe fn new(initial_buffer: Ptr<rt::c_void>) -> Self {
        Self { value: AtomicMaskedPointer::from_value(MaskedPointer::new(initial_buffer)) }
    }
}

/// This specialization represents the storage of flag values types with the
/// VALUE_AND_INIT_BIT storage kind. It is based on the FlagOneWordValue class
/// and relies on memory layout in FlagValueAndInitBit<T> to indicate that the
/// value has been initialized or not.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValueValueAndInitBit<T> {
    pub base: FlagOneWordValue,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] FlagValueValueAndInitBit<T>, base: FlagOneWordValue);

impl<T: Copy> FlagValueValueAndInitBit<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FlagOneWordValue::with_isize(0), _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn get(&self, p1: Ptr<SequenceLock>, dst: Ptr<T>) -> bool {
        let storage = self.value.load(MEMORY_ORDER_ACQUIRE);
        if storage == 0 {
            // This assert is to ensure that the initialization inside FlagImpl::Init
            // is able to set init member correctly.
            return false;
        }
        *dst.m() = bit_cast::<FlagValueAndInitBit<T>, _>(storage.p()).value;
        true
    }
}

/// This specialization represents the storage of flag values types with the
/// ONE_WORD_ATOMIC storage kind. It is based on the FlagOneWordValue class
/// and relies on the magic uninitialized state of default constructed instead of
/// FlagOneWordValue to indicate that the value has been initialized or not.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValueOneWordAtomic {
    pub base: FlagOneWordValue,
}

rt::derives!(FlagValueOneWordAtomic, base: FlagOneWordValue);

impl FlagValueOneWordAtomic {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FlagOneWordValue::new() } }

    #[inline(always)]
    pub unsafe fn get(&self, p1: Ptr<SequenceLock>, dst: Ptr<usize>) -> bool {
        let one_word_val = self.value.load(MEMORY_ORDER_ACQUIRE);
        if one_word_val == FlagOneWordValue::uninitialized() {
            return false;
        }
        *dst.m() = rt::bit_cast(one_word_val);
        true
    }
}

/// This specialization represents the storage of flag values types with the
/// SEQUENCE_LOCKED storage kind. This storage is used by trivially copyable
/// types with size greater than 8 bytes. This storage relies on uninitialized
/// state of the SequenceLock to indicate that the value has been initialized or
/// not. This storage also provides lock-free read access to the underlying
/// value once it is initialized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValue<T> {
    pub value_words: [atomic<usize, __atomic_base<usize>>; 2],
    pub _of: PhantomData<T>,
}

impl<T: Copy> FlagValue<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { value_words: [rt::zeroed!(atomic<usize, __atomic_base<usize>>); 2], _of: PhantomData };
        rt::construct_array(
            this.value_words.p().cast::<atomic<usize, __atomic_base<usize>>>(),
            rt::len(this.value_words.p()),
            |e_1| *e_1.m() = atomic::<usize, __atomic_base<usize>>::new(),
        );
        this
    }

    #[inline(always)]
    pub unsafe fn get(&self, lock: Ptr<SequenceLock>, dst: Ptr<T>) -> bool {
        lock.try_read(dst.cast(), self.value_words.p().cast(), size_of::<T>())
    }
}

/// This specialization represents the storage of flag values types with the
/// HEAP_ALLOCATED storage kind. This is a storage of last resort and is used
/// if none of other storage kinds are applicable.
///
/// Generally speaking the values with this storage kind can't be accessed
/// atomically and thus can't be read without holding a lock. If we would ever
/// want to avoid the lock, we'd need to leak the old value every time new flag
/// value is being set (since we are in danger of having a race condition
/// otherwise).
///
/// Instead of doing that, this implementation attempts to cater to some common
/// use cases by allowing at most 2 values to be leaked - default value and
/// value set from the command line.
///
/// This specialization provides an initial buffer for the first flag value. This
/// is where the default value is going to be stored. We attempt to reuse this
/// buffer if possible, including storing the value set from the command line
/// there.
///
/// As long as we only read this value, we can access it without a lock (in
/// practice we still use the lock for the very first read to be able set
/// "has been read" option on this flag).
///
/// If flag is specified on the command line we store the parsed value either
/// in the internal buffer (if the default value never been read) or we leak the
/// default value and allocate the new storage for the parse value. This value is
/// also a candidate for an unprotected read. If flag is set programmatically
/// after the command line is parsed, the storage for this value is going to be
/// leaked. Note that in both scenarios we are not going to have a real leak.
/// Instead we'll store the leaked value pointers in the internal freelist to
/// avoid triggering the memory leak checker complains.
///
/// If the flag is ever set programmatically, it stops being the candidate for an
/// unprotected read, and any follow up access to the flag value requires a lock.
/// Note that if the value if set programmatically before the command line is
/// parsed, we can switch back to enabling unprotected reads for that value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValueHeapAllocated<T> {
    pub base: FlagMaskedPointerValue,
    pub buffer: rt::Room<T>,
}

rt::derives!([T: Copy] FlagValueHeapAllocated<T>, base: FlagMaskedPointerValue);

impl<T: Copy> FlagValueHeapAllocated<T> {
    /// We const initialize the value with unmasked pointer to the internal buffer,
    /// making sure it is not a candidate for unprotected read. This way we can
    /// ensure Init is done before any access to the flag value.
    #[inline]
    pub unsafe fn construct<const N: usize>(&self) {
        *self.p().cast::<FlagMaskedPointerValue>().m() =
            FlagMaskedPointerValue::new(self.buffer.p().cast::<[i8; N]>()[0].p().cast());
        *self.buffer.p().cast::<[i8; N]>().m() = [0; N];
    }
}

impl FlagValueHeapAllocated<OptionalStringBasicString> {
    #[inline(always)]
    pub unsafe fn get(&self, p1: Ptr<SequenceLock>, dst: Ptr<OptionalStringBasicString>) -> bool {
        let ptr_value = AtomicBaseFalse::<MaskedPointer, __cxx_atomic_base_impl<MaskedPointer>>::load(
            &self.value,
            MEMORY_ORDER_ACQUIRE,
        );
        if ptr_value.allows_unprotected_read() {
            dst.construct_copy_optional(ptr_value.ptr().cast());
            return true;
        }
        false
    }
}

impl FlagValueHeapAllocated<string> {
    #[inline(always)]
    pub unsafe fn get(&self, p1: Ptr<SequenceLock>, dst: Ptr<string>) -> bool {
        let ptr_value = AtomicBaseFalse::<MaskedPointer, __cxx_atomic_base_impl<MaskedPointer>>::load(
            &self.value,
            MEMORY_ORDER_ACQUIRE,
        );
        if ptr_value.allows_unprotected_read() {
            rt::new_at(dst, string::new_copy(ptr_value.ptr().cast()));
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagCallback {
    pub func: Option<unsafe extern "C" fn()>,
    /// Guard for concurrent callback invocations.
    pub guard: Mutex,
}

// These are only used as constexpr global objects.
// They do not use a virtual destructor to simplify their implementation.
// They are not destroyed except at program exit, so leaks do not matter.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagImpl {
    pub base: CommandLineFlag,
    // Immutable flag's state.
    /// Flags name passed to ABSL_FLAG as second arg.
    pub name: Ptr<i8>,
    /// Flags type passed to ABSL_FLAG as first arg.
    pub type_name: Ptr<i8>,
    /// The file name where ABSL_FLAG resides.
    pub filename: Ptr<i8>,
    /// Type-specific operations vtable.
    pub op:
        Option<unsafe extern "C" fn(FlagOp, *const rt::c_void, *mut rt::c_void, *mut rt::c_void) -> *mut rt::c_void>,
    /// Help message literal or function to generate it.
    pub help: FlagHelpMsg,
    pub bits_48: u8,
    pub bits_49: u8,
    /// Unique tag for absl::call_once call to initialize this flag.
    pub init_control: once_flag,
    /// Sequence lock / mutation counter.
    pub seq_lock: SequenceLock,
    /// Optional flag's callback and absl::Mutex to guard the invocations.
    pub callback: Ptr<FlagCallback>,
    /// Either a pointer to the function generating the default value based on the
    /// value specified in ABSL_FLAG or pointer to the dynamically set default
    /// value via SetCommandLineOptionWithMode. def_kind is used to distinguish
    /// these two cases.
    pub default_value: FlagDefaultSrc,
    /// This is reserved space for an absl::Mutex to guard flag data. It will be
    /// initialized in FlagImpl::Init via placement new.
    /// We can't use "absl::Mutex data_guard", since this class is not literal.
    /// We do not want to use "absl::Mutex* data_guard", since this would require
    /// heap allocation during initialization, which is both slows program startup
    /// and can fail. Using reserved space + placement new allows us to avoid both
    /// problems.
    pub data_guard: rt::Room<Mutex>,
}

impl FlagImpl {
    /// Indicates if help message was supplied as literal or generator func.
    #[inline(always)]
    pub unsafe fn help_source_kind_bit(&self) -> u8 { rt::bits_get(&raw const self.bits_48, 0, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set_help_source_kind(&self, value: u8) {
        rt::bits_set((&raw const self.bits_48).cast_mut(), 0, 1, value as u8)
    }

    /// Kind of storage this flag is using for the flag's value.
    #[inline(always)]
    pub unsafe fn value_storage_kind_bits(&self) -> u8 { rt::bits_get(&raw const self.bits_48, 1, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set_value_storage_kind(&self, value: u8) {
        rt::bits_set((&raw const self.bits_48).cast_mut(), 1, 2, value as u8)
    }

    // Mutable flag's state (guarded by `data_guard`).

    /// def_kind is not guard by DataGuard() since it is accessed in Init without
    /// locks.
    #[inline(always)]
    pub unsafe fn def_kind(&self) -> u8 { rt::bits_get(&raw const self.bits_49, 0, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set_def_kind(&self, value: u8) {
        rt::bits_set((&raw const self.bits_49).cast_mut(), 0, 2, value as u8)
    }

    /// Has this flag's value been modified?
    #[inline(always)]
    pub unsafe fn modified(&self) -> bool { rt::bits_get(&raw const self.bits_49, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_modified(&self, value: bool) {
        rt::bits_set((&raw const self.bits_49).cast_mut(), 2, 1, value as u8)
    }

    /// Has this flag been specified on command line.
    #[inline(always)]
    pub unsafe fn on_command_line(&self) -> bool { rt::bits_get(&raw const self.bits_49, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_on_command_line(&self, value: bool) {
        rt::bits_set((&raw const self.bits_49).cast_mut(), 3, 1, value as u8)
    }
}

rt::derives!(FlagImpl, base: CommandLineFlag);

impl FlagImpl {
    #[inline]
    pub unsafe fn new(
        name: Ptr<i8>,
        type_name: Ptr<i8>,
        filename: Ptr<i8>,
        op: Option<unsafe fn(FlagOp, *const rt::c_void, *mut rt::c_void, *mut rt::c_void) -> *mut rt::c_void>,
        help: FlagHelpArg,
        value_kind: FlagValueStorageKind,
        default_arg: FlagDefaultArg,
    ) -> Self {
        let mut this = Self {
            base: CommandLineFlag::new(),
            name,
            type_name,
            filename,
            op: rt::c_callback(op),
            help: help.source,
            bits_48: 0,
            bits_49: 0,
            init_control: rt::room!(once_flag),
            seq_lock: rt::room!(SequenceLock),
            callback: Ptr::null(),
            default_value: rt::room!(FlagDefaultSrc),
            data_guard: rt::room!(rt::Room<Mutex>),
        };
        this.vptr = flag_impl_vtable.p().cast::<usize>().add(2).cast();
        this.set_help_source_kind(help.kind);
        this.set_value_storage_kind(value_kind);
        this.set_def_kind(default_arg.kind);
        this.init_control = once_flag::new();
        this.seq_lock = SequenceLock::new();
        this.callback = Ptr::null();
        this.default_value = default_arg.source;
        *this.data_guard.p().cast::<[u8; 8]>().m() = [0; size_of::<Mutex>()];
        this
    }

    #[inline]
    pub unsafe fn read(&self, value: Ptr<bool>) { *value.m() = read_one_bool(self.p().raw()); }

    #[inline]
    pub unsafe fn read_usize(&self, value: Ptr<usize>) {
        let v = read_one_word(self.p().raw());
        value.cast::<isize>().write_unaligned(v);
    }

    #[inline]
    pub unsafe fn read_value<T: Copy>(&self, value: Ptr<T>) {
        *value.m() = bit_cast::<FlagValueAndInitBit<T>, _>(Ptr::to(&mut read_one_word(self.p().raw()))).value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag<T, U = FlagValueValueAndInitBit<T>> {
    /// Flag's data
    /// The implementation depends on value field to be placed exactly after the
    /// impl_ field, so that impl_ can figure out the offset to the value and
    /// access it.
    pub impl_: FlagImpl,
    pub value: U,
    pub _of: PhantomData<T>,
}

pub type FlagUsize = Flag<optional_2<usize>, FlagValue<optional_2<usize>>>;

impl Flag<Duration, FlagValue<Duration>> {
    #[inline]
    pub unsafe fn new(
        name: Ptr<i8>,
        type_name: Ptr<i8>,
        filename: Ptr<i8>,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_plain_duration),
                help,
                storage_kind::<{ flag_value_storage_kind::SEQUENCE_LOCKED }>(),
                default_arg,
            ),
            value: FlagValue::new(),
            _of: PhantomData,
        }
    }
}

impl Flag<bool> {
    #[inline]
    pub unsafe fn new(
        name: Ptr<i8>,
        type_name: Ptr<i8>,
        filename: Ptr<i8>,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_plain_bool),
                help,
                storage_kind::<{ flag_value_storage_kind::VALUE_AND_INIT_BIT }>(),
                default_arg,
            ),
            value: FlagValueValueAndInitBit::new(),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn get_bool(&self) -> bool {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = GetU::<bool>::new_bool();
        if !self.value.get(self.impl_.seq_lock.p(), u.value.p()) {
            self.impl_.read(u.value.p());
        }
        u.value
    }
}

impl Flag<TimeBudgetType> {
    #[inline]
    pub unsafe fn new(
        name: Ptr<i8>,
        type_name: Ptr<i8>,
        filename: Ptr<i8>,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_plain_time_budget_type),
                help,
                storage_kind::<{ flag_value_storage_kind::VALUE_AND_INIT_BIT }>(),
                default_arg,
            ),
            value: FlagValueValueAndInitBit::new(),
            _of: PhantomData,
        }
    }
}

impl Flag<optional_2<bool>> {
    #[inline]
    pub unsafe fn new(
        name: Ptr<i8>,
        type_name: Ptr<i8>,
        filename: Ptr<i8>,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_plain_bool_optional),
                help,
                storage_kind::<{ flag_value_storage_kind::VALUE_AND_INIT_BIT }>(),
                default_arg,
            ),
            value: FlagValueValueAndInitBit::new(),
            _of: PhantomData,
        }
    }
}

impl Flag<OptionalStringBasicString, FlagValueHeapAllocated<OptionalStringBasicString>> {
    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<i8>,
        type_name: Ptr<i8>,
        filename: Ptr<i8>,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) {
        self.m().impl_ = FlagImpl::new(
            name,
            type_name,
            filename,
            Some(flag_ops_plain_string_optional),
            help,
            storage_kind::<{ flag_value_storage_kind::HEAP_ALLOCATED }>(),
            default_arg,
        );
        self.value.construct::<32>();
    }

    #[inline(always)]
    pub unsafe fn get(&self, ret: Ptr<OptionalStringBasicString>) {
        // See implementation notes in CommandLineFlag::Get().
        rt::scoped!(GetU<OptionalStringBasicString>, u = GetU::<OptionalStringBasicString>::new());
        if !self.value.get(self.impl_.seq_lock.p(), u.value.p()) {
            read(self.impl_.p().raw(), u.value.p().raw() as *mut rt::c_void);
        }
        ret.construct_move(u.value.p());
    }
}

impl FlagUsize {
    #[inline]
    pub unsafe fn new(
        name: Ptr<i8>,
        type_name: Ptr<i8>,
        filename: Ptr<i8>,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_plain_usize_optional),
                help,
                storage_kind::<{ flag_value_storage_kind::SEQUENCE_LOCKED }>(),
                default_arg,
            ),
            value: FlagValue::new(),
            _of: PhantomData,
        }
    }

    /// CommandLineFlag interface
    #[inline]
    pub unsafe fn name(&self) -> string_view { rt::same_bytes(name(self.impl_.p().raw())) }
}

impl Flag<string, FlagValueHeapAllocated<string>> {
    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<i8>,
        type_name: Ptr<i8>,
        filename: Ptr<i8>,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) {
        self.m().impl_ = FlagImpl::new(
            name,
            type_name,
            filename,
            Some(flag_ops_plain_string_basic_string),
            help,
            storage_kind::<{ flag_value_storage_kind::HEAP_ALLOCATED }>(),
            default_arg,
        );
        self.value.construct::<24>();
    }

    #[inline(always)]
    pub unsafe fn get(&self, ret: Ptr<string>) {
        // See implementation notes in CommandLineFlag::Get().
        rt::scoped!(GetU<string>, u = GetU::<string>::new());
        if !self.value.get(self.impl_.seq_lock.p(), u.value.p()) {
            read(self.impl_.p().raw(), u.value.p().raw() as *mut rt::c_void);
        }
        *ret.m() = string::new_move(u.value.p());
    }
}

impl Flag<usize, FlagValueOneWordAtomic> {
    #[inline]
    pub unsafe fn new(
        name: Ptr<i8>,
        type_name: Ptr<i8>,
        filename: Ptr<i8>,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_plain_usize),
                help,
                storage_kind::<{ flag_value_storage_kind::ONE_WORD_ATOMIC }>(),
                default_arg,
            ),
            value: FlagValueOneWordAtomic::new(),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn get(&self) -> usize {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = GetU::<usize>::new_usize();
        if !self.value.get(self.impl_.seq_lock.p(), u.value.p()) {
            self.impl_.read_usize(u.value.p());
        }
        u.value
    }
}

impl<T: Copy> Flag<T, FlagValue<T>> {
    #[inline(always)]
    pub unsafe fn get(&self) -> T {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = GetU::<T>::new();
        if !self.value.get(self.impl_.seq_lock.p(), u.value.p()) {
            read(self.impl_.p().raw(), u.value.p().raw() as *mut rt::c_void);
        }
        u.value
    }
}

impl<T: Copy> Flag<T> {
    #[inline(always)]
    pub unsafe fn get(&self) -> T
    where
        GetU<T>: New,
    {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = <GetU<T> as New>::new();
        if !self.value.get(self.impl_.seq_lock.p(), u.value.p()) {
            self.impl_.read_value(u.value.p());
        }
        u.value
    }
}

/// See implementation notes in CommandLineFlag::Get().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetU<T> {
    pub value: T,
}

impl<T: Copy> GetU<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room::<T>() } }
}

impl GetU<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { value: false } }
}

impl GetU<TimeBudgetType> {
    #[inline]
    pub unsafe fn new_time_budget_type() -> Self { Self { value: TimeBudgetType::PerTest } }
}

impl GetU<usize> {
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { value: 0 } }
}

impl GetU<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }
}

impl GetU<string> {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }
}

impl rt::Destroy for GetU<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetU<string>) { GetU::<string>::destroy(&*this) }
}

impl rt::Destroy for GetU<OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetU<OptionalStringBasicString>) { GetU::<OptionalStringBasicString>::destroy(&*this) }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl<T: Copy> Get<T> for Flag<T, FlagValue<T>> {
    #[inline(always)]
    unsafe fn get(&self) -> T { Flag::<T, FlagValue<T>>::get(self) }
}

impl<T: Copy> Get<T> for Flag<T>
where
    GetU<T>: New,
{
    #[inline(always)]
    unsafe fn get(&self) -> T { <Flag<T>>::get(self) }
}

rt::forward!(Flag<OptionalStringBasicString, FlagValueHeapAllocated<OptionalStringBasicString>> as Get_2<OptionalStringBasicString>: get(&self, ret: Ptr<OptionalStringBasicString>) = Self::get);
rt::forward!(Flag<string, FlagValueHeapAllocated<string>> as Get_2<string>: get(&self, ret: Ptr<string>) = Self::get);
rt::forward!(Flag<usize, FlagValueOneWordAtomic> as Get<usize>: get(&self) -> usize = Self::get);
rt::forward!(GetU<Duration> as New: new() -> Self = Self::new);

impl<T: Copy> New for GetU<optional_2<T>> {
    #[inline(always)]
    unsafe fn new() -> Self { GetU::<optional_2<T>>::new() }
}

rt::forward!(GetU<OptionalStringBasicString> as New: new() -> Self = Self::new);
rt::forward!(GetU<string> as New: new() -> Self = Self::new);
rt::forward!(GetU<TimeBudgetType> as New: new() -> Self = Self::new_time_budget_type);

//
// Trampoline for friend access

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagImplPeer {
    pub _empty: u8,
}

impl FlagImplPeer {
    #[inline(always)]
    pub unsafe fn invoke_get<T: Copy, U: Copy>(flag: Ptr<Flag<T, U>>) -> T
    where
        Flag<T, U>: Get<T>,
    {
        <Flag<T, U> as Get<T>>::get(&flag)
    }

    #[inline(always)]
    pub unsafe fn invoke_get_2<T: Copy>(ret: Ptr<T>, flag: Ptr<Flag<T, FlagValueHeapAllocated<T>>>)
    where
        Flag<T, FlagValueHeapAllocated<T>>: Get_2<T>,
    {
        <Flag<T, FlagValueHeapAllocated<T>> as Get_2<T>>::get(&flag, ret);
    }

    #[inline(always)]
    pub unsafe fn invoke_get_bool(flag: Ptr<Flag<bool>>) -> bool { flag.get_bool() }
}

pub trait Get<T>: Sized {
    unsafe fn get(&self) -> T;
}

pub trait Get_2<T>: Sized {
    unsafe fn get(&self, ret: Ptr<T>);
}

/// Forward declaration for Flag value specific operations.
///
/// Implementation of Flag value specific operations routine.
pub unsafe fn flag_ops_duration(
    op: FlagOp,
    v1: Ptr<rt::c_void>,
    v2: Ptr<rt::c_void>,
    v3: Ptr<rt::c_void>,
) -> Ptr<rt::c_void> {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<Duration>>);
            return allocator_traits::<allocator<AlignedSpace<Duration>>>::allocate(alloc_.p(), 1).cast();
        }
        flag_op::DELETE => {
            let p = v2.cast::<Duration>();
            rt::local!(allocator<AlignedSpace<Duration>>, mut alloc_ = allocator_traits::<allocator<AlignedSpace<Duration>>>::deallocate(p.cast(), 1));
            return Ptr::null();
        }
        flag_op::COPY => {
            *v2.cast::<Duration>().m() = *v1.cast::<Duration>();
            return Ptr::null();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2.cast::<Duration>(), *v1.cast::<Duration>());
            return Ptr::null();
        }
        flag_op::SIZEOF => return Ptr::new(size_of::<Duration>() as *mut rt::c_void),
        flag_op::FAST_TYPE_ID => return bit_cast(Ptr::to(&mut fast_type_id_duration())),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id().cast(),
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *v2.cast::<Duration>();
            if !parse_flag(*v1.cast::<string_view>(), temp.p(), v3.cast()) {
                return Ptr::null();
            }
            *v2.cast::<Duration>().m() = temp;
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::object!(string, t = unparse_flag::<Duration, Duration, ()>(*v1.cast::<Duration>()));
                v2.cast::<string>().assign_move(t);
            }
            return Ptr::null();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue<Duration>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return Ptr::new(offset as *mut rt::c_void);
        }
        _ => {}
    }
    Ptr::null()
}

pub unsafe fn flag_ops_plain_duration(
    p0: FlagOp,
    p1: *const rt::c_void,
    p2: *mut rt::c_void,
    p3: *mut rt::c_void,
) -> *mut rt::c_void {
    flag_ops_duration(p0, Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)).raw()
}

pub unsafe fn flag_ops_bool(
    op: FlagOp,
    v1: Ptr<rt::c_void>,
    v2: Ptr<rt::c_void>,
    v3: Ptr<rt::c_void>,
) -> Ptr<rt::c_void> {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace_2<bool, 1>>);
            return allocator_traits::<allocator<AlignedSpace_2<bool, 1>>>::allocate(alloc_.p(), 1).cast();
        }
        flag_op::DELETE => {
            let p = v2.cast::<bool>();
            rt::local!(allocator<AlignedSpace_2<bool, 1>>, mut alloc_ = allocator_traits::<allocator<AlignedSpace_2<bool, 1>>>::deallocate(p.cast(), 1));
            return Ptr::null();
        }
        flag_op::COPY => {
            *v2.cast::<bool>().m() = *v1.cast::<bool>();
            return Ptr::null();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2.cast::<bool>(), *v1.cast::<bool>());
            return Ptr::null();
        }
        flag_op::SIZEOF => return Ptr::new(size_of::<bool>() as *mut rt::c_void),
        flag_op::FAST_TYPE_ID => return bit_cast(Ptr::to(&mut fast_type_id_bool())),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id().cast(),
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *v2.cast::<bool>();
            if !parse_flag(*v1.cast::<string_view>(), temp.p(), v3.cast()) {
                return Ptr::null();
            }
            *v2.cast::<bool>().m() = temp;
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::object!(string, t = unparse_flag_bool(*v1.cast::<bool>()));
                v2.cast::<string>().assign_move(t);
            }
            return Ptr::null();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueValueAndInitBit<bool>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return Ptr::new(offset as *mut rt::c_void);
        }
        _ => {}
    }
    Ptr::null()
}

pub unsafe fn flag_ops_plain_bool(
    p0: FlagOp,
    p1: *const rt::c_void,
    p2: *mut rt::c_void,
    p3: *mut rt::c_void,
) -> *mut rt::c_void {
    flag_ops_bool(p0, Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)).raw()
}

pub unsafe fn flag_ops_time_budget_type(
    op: FlagOp,
    v1: Ptr<rt::c_void>,
    v2: Ptr<rt::c_void>,
    v3: Ptr<rt::c_void>,
) -> Ptr<rt::c_void> {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<TimeBudgetType>>);
            return allocator_traits::<allocator<AlignedSpace<TimeBudgetType>>>::allocate(alloc_.p(), 1).cast();
        }
        flag_op::DELETE => {
            let p = v2.cast::<TimeBudgetType>();
            rt::local!(allocator<AlignedSpace<TimeBudgetType>>, mut alloc_ = allocator_traits::<allocator<AlignedSpace<TimeBudgetType>>>::deallocate(p.cast(), 1));
            return Ptr::null();
        }
        flag_op::COPY => {
            *v2.cast::<TimeBudgetType>().m() = *v1.cast::<TimeBudgetType>();
            return Ptr::null();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2.cast::<TimeBudgetType>(), *v1.cast::<TimeBudgetType>());
            return Ptr::null();
        }
        flag_op::SIZEOF => return Ptr::new(size_of::<TimeBudgetType>() as *mut rt::c_void),
        flag_op::FAST_TYPE_ID => return bit_cast(Ptr::to(&mut fast_type_id_time_budget_type())),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id().cast(),
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *v2.cast::<TimeBudgetType>();
            if !parse_flag(*v1.cast::<string_view>(), temp.p(), v3.cast()) {
                return Ptr::null();
            }
            *v2.cast::<TimeBudgetType>().m() = temp;
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::object!(
                    string,
                    t = unparse_flag::<TimeBudgetType, TimeBudgetType, ()>(*v1.cast::<TimeBudgetType>())
                );
                v2.cast::<string>().assign_move(t);
            }
            return Ptr::null();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueValueAndInitBit<TimeBudgetType>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return Ptr::new(offset as *mut rt::c_void);
        }
        _ => {}
    }
    Ptr::null()
}

pub unsafe fn flag_ops_plain_time_budget_type(
    p0: FlagOp,
    p1: *const rt::c_void,
    p2: *mut rt::c_void,
    p3: *mut rt::c_void,
) -> *mut rt::c_void {
    flag_ops_time_budget_type(p0, Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)).raw()
}

pub unsafe fn flag_ops_bool_optional(
    op: FlagOp,
    v1: Ptr<rt::c_void>,
    v2: Ptr<rt::c_void>,
    v3: Ptr<rt::c_void>,
) -> Ptr<rt::c_void> {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace_2<optional_2<bool>, 2>>);
            return AllocatorTraitsAlignedSpace::allocate(alloc_.p(), 1).cast();
        }
        flag_op::DELETE => {
            let p = v2.cast::<optional_2<bool>>();
            rt::local!(allocator<AlignedSpace_2<optional_2<bool>, 2>>, mut alloc_ = AllocatorTraitsAlignedSpace::deallocate(p.cast(), 1));
            return Ptr::null();
        }
        flag_op::COPY => {
            *v2.cast::<optional_2<bool>>().m() = *v1.cast::<optional_2<bool>>();
            return Ptr::null();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2.cast::<optional_2<bool>>(), *v1.cast::<optional_2<bool>>());
            return Ptr::null();
        }
        flag_op::SIZEOF => return Ptr::new(size_of::<optional_2<bool>>() as *mut rt::c_void),
        flag_op::FAST_TYPE_ID => return bit_cast(Ptr::to(&mut fast_type_id_bool_optional())),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id().cast(),
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *v2.cast::<optional_2<bool>>();
            if !parse_flag(*v1.cast::<string_view>(), temp.p(), v3.cast()) {
                return Ptr::null();
            }
            *v2.cast::<optional_2<bool>>().m() = temp;
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::object!(string, t = unparse_flag::<optional_2<bool>, Ptr<optional_2<bool>>, bool>(v1.cast()));
                v2.cast::<string>().assign_move(t);
            }
            return Ptr::null();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueValueAndInitBit<optional_2<bool>>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return Ptr::new(offset as *mut rt::c_void);
        }
        _ => {}
    }
    Ptr::null()
}

pub unsafe fn flag_ops_plain_bool_optional(
    p0: FlagOp,
    p1: *const rt::c_void,
    p2: *mut rt::c_void,
    p3: *mut rt::c_void,
) -> *mut rt::c_void {
    flag_ops_bool_optional(p0, Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)).raw()
}

pub unsafe fn flag_ops_string_optional(
    op: FlagOp,
    v1: Ptr<rt::c_void>,
    v2: Ptr<rt::c_void>,
    v3: Ptr<rt::c_void>,
) -> Ptr<rt::c_void> {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<OptionalStringBasicString>>);
            return allocator_traits::<allocator<AlignedSpace<OptionalStringBasicString>>>::allocate(alloc_.p(), 1)
                .cast();
        }
        flag_op::DELETE => {
            let p = v2.cast::<OptionalStringBasicString>();
            p.destroy();
            rt::local!(allocator<AlignedSpace<OptionalStringBasicString>>, mut alloc_ = allocator_traits::<allocator<AlignedSpace<OptionalStringBasicString>>>::deallocate(p.cast(), 1));
            return Ptr::null();
        }
        flag_op::COPY => {
            v2.cast::<OptionalStringBasicString>().assign_optional_string(v1.cast());
            return Ptr::null();
        }
        flag_op::COPY_CONSTRUCT => {
            v2.cast::<OptionalStringBasicString>().construct_copy_optional(v1.cast());
            return Ptr::null();
        }
        flag_op::SIZEOF => return Ptr::new(size_of::<OptionalStringBasicString>() as *mut rt::c_void),
        flag_op::FAST_TYPE_ID => return bit_cast(Ptr::to(&mut fast_type_id_string_optional())),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id().cast(),
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            rt::object!(temp = OptionalStringBasicString::construct_copy_optional(v2.cast()));
            if !parse_flag(*v1.cast::<string_view>(), temp, v3.cast()) {
                return Ptr::null();
            }
            v2.cast::<OptionalStringBasicString>().assign_move_string(temp);
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::object!(
                    string,
                    t = unparse_flag::<OptionalStringBasicString, Ptr<OptionalStringBasicString>, string>(v1.cast())
                );
                v2.cast::<string>().assign_move(t);
            }
            return Ptr::null();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueHeapAllocated<OptionalStringBasicString>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return Ptr::new(offset as *mut rt::c_void);
        }
        _ => {}
    }
    Ptr::null()
}

pub unsafe fn flag_ops_plain_string_optional(
    p0: FlagOp,
    p1: *const rt::c_void,
    p2: *mut rt::c_void,
    p3: *mut rt::c_void,
) -> *mut rt::c_void {
    flag_ops_string_optional(p0, Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)).raw()
}

pub unsafe fn flag_ops_usize_optional(
    op: FlagOp,
    v1: Ptr<rt::c_void>,
    v2: Ptr<rt::c_void>,
    v3: Ptr<rt::c_void>,
) -> Ptr<rt::c_void> {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<optional_2<usize>>>);
            return allocator_traits::<allocator<AlignedSpace<optional_2<usize>>>>::allocate(alloc_.p(), 1).cast();
        }
        flag_op::DELETE => {
            let p = v2.cast::<optional_2<usize>>();
            rt::local!(allocator<AlignedSpace<optional_2<usize>>>, mut alloc_ = allocator_traits::<allocator<AlignedSpace<optional_2<usize>>>>::deallocate(p.cast(), 1));
            return Ptr::null();
        }
        flag_op::COPY => {
            v2.cast::<optional_2<usize>>().assign_optional(v1.cast());
            return Ptr::null();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2.cast::<optional_2<usize>>(), *v1.cast::<optional_2<usize>>());
            return Ptr::null();
        }
        flag_op::SIZEOF => return Ptr::new(size_of::<optional_2<usize>>() as *mut rt::c_void),
        flag_op::FAST_TYPE_ID => return bit_cast(Ptr::to(&mut fast_type_id_usize_optional())),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id().cast(),
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *v2.cast::<optional_2<usize>>();
            if !parse_flag(*v1.cast::<string_view>(), temp.p(), v3.cast()) {
                return Ptr::null();
            }
            v2.cast::<optional_2<usize>>().assign_move(temp.p());
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::object!(string, t = unparse_flag::<optional_2<usize>, Ptr<optional_2<usize>>, usize>(v1.cast()));
                v2.cast::<string>().assign_move(t);
            }
            return Ptr::null();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue<optional_2<usize>>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return Ptr::new(offset as *mut rt::c_void);
        }
        _ => {}
    }
    Ptr::null()
}

pub unsafe fn flag_ops_plain_usize_optional(
    p0: FlagOp,
    p1: *const rt::c_void,
    p2: *mut rt::c_void,
    p3: *mut rt::c_void,
) -> *mut rt::c_void {
    flag_ops_usize_optional(p0, Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)).raw()
}

pub unsafe fn flag_ops_string_basic_string(
    op: FlagOp,
    v1: Ptr<rt::c_void>,
    v2: Ptr<rt::c_void>,
    v3: Ptr<rt::c_void>,
) -> Ptr<rt::c_void> {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<string>>);
            return allocator_traits::<allocator<AlignedSpace<string>>>::allocate(alloc_.p(), 1).cast();
        }
        flag_op::DELETE => {
            let p = v2.cast::<string>();
            p.destroy();
            rt::local!(allocator<AlignedSpace<string>>, mut alloc_ = allocator_traits::<allocator<AlignedSpace<string>>>::deallocate(p.cast(), 1));
            return Ptr::null();
        }
        flag_op::COPY => {
            v2.cast::<string>().assign_str_str_2(v1.cast());
            return Ptr::null();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2.cast::<string>(), string::new_copy(v1.cast()));
            return Ptr::null();
        }
        flag_op::SIZEOF => return Ptr::new(size_of::<string>() as *mut rt::c_void),
        flag_op::FAST_TYPE_ID => return bit_cast(Ptr::to(&mut fast_type_id_string_basic_string())),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id().cast(),
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            rt::scoped!(string, temp = string::new_copy(v2.cast()));
            if !parse_flag(*v1.cast::<string_view>(), temp.p(), v3.cast()) {
                return Ptr::null();
            }
            v2.cast::<string>().assign_move(temp.p());
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::object!(string, t = unparse_flag_string(v1.cast()));
                v2.cast::<string>().assign_move(t);
            }
            return Ptr::null();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueHeapAllocated<string>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return Ptr::new(offset as *mut rt::c_void);
        }
        _ => {}
    }
    Ptr::null()
}

pub unsafe fn flag_ops_plain_string_basic_string(
    p0: FlagOp,
    p1: *const rt::c_void,
    p2: *mut rt::c_void,
    p3: *mut rt::c_void,
) -> *mut rt::c_void {
    flag_ops_string_basic_string(p0, Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)).raw()
}

pub unsafe fn flag_ops_usize(
    op: FlagOp,
    v1: Ptr<rt::c_void>,
    v2: Ptr<rt::c_void>,
    v3: Ptr<rt::c_void>,
) -> Ptr<rt::c_void> {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<usize>>);
            return allocator_traits::<allocator<AlignedSpace<usize>>>::allocate(alloc_.p(), 1).cast();
        }
        flag_op::DELETE => {
            let p = v2.cast::<usize>();
            rt::local!(allocator<AlignedSpace<usize>>, mut alloc_ = allocator_traits::<allocator<AlignedSpace<usize>>>::deallocate(p.cast(), 1));
            return Ptr::null();
        }
        flag_op::COPY => {
            *v2.cast::<usize>().m() = *v1.cast::<usize>();
            return Ptr::null();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2.cast::<usize>(), *v1.cast::<usize>());
            return Ptr::null();
        }
        flag_op::SIZEOF => return Ptr::new(size_of::<usize>() as *mut rt::c_void),
        flag_op::FAST_TYPE_ID => return bit_cast(Ptr::to(&mut fast_type_id_usize())),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id().cast(),
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *v2.cast::<usize>();
            if !parse_flag(*v1.cast::<string_view>(), temp.p(), v3.cast()) {
                return Ptr::null();
            }
            *v2.cast::<usize>().m() = temp;
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::object!(string, t = unparse_flag_usize(*v1.cast::<usize>()));
                v2.cast::<string>().assign_move(t);
            }
            return Ptr::null();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueOneWordAtomic>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return Ptr::new(offset as *mut rt::c_void);
        }
        _ => {}
    }
    Ptr::null()
}

pub unsafe fn flag_ops_plain_usize(
    p0: FlagOp,
    p1: *const rt::c_void,
    p2: *mut rt::c_void,
    p3: *mut rt::c_void,
) -> *mut rt::c_void {
    flag_ops_usize(p0, Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)).raw()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedSpace<T> {
    pub buf: rt::Room<T>,
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct AlignedSpace_2<T, const N: usize> {
    pub buf: [u8; N],
    pub _of: PhantomData<T>,
}

///
/// This class facilitates Flag object registration and tail expression-based
/// flag definition, for example:
/// ABSL_FLAG(int, foo, 42, "Foo help").on_update(NotifyFooWatcher);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrarEmpty {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrar<T, U = FlagValueValueAndInitBit<T>> {
    /// Flag being registered (not owned).
    pub flag: Ptr<Flag<T, U>>,
    pub _of: PhantomData<T>,
}

pub type FlagRegistrarUsize = FlagRegistrar<optional_2<usize>, FlagValue<optional_2<usize>>>;

impl<T: Copy, U: Copy> FlagRegistrar<T, U> {
    #[inline]
    pub unsafe fn construct(&self, flag: Ptr<Flag<T, U>>, filename: Ptr<i8>) {
        self.m().flag = flag;
        register_command_line_flag(self.flag.impl_.base.p().raw(), filename.raw());
    }

    #[inline]
    pub unsafe fn on_update(&self, cb: Option<unsafe fn()>) -> Self {
        set_callback(self.flag.impl_.p().raw(), rt::c_callback(cb));
        *self
    }

    /// Makes the registrar die gracefully as an empty struct on a line where
    /// registration happens. Registrar objects are intended to live only as
    /// temporary.
    /// NOLINT
    #[inline]
    pub unsafe fn to_flag_registrar_empty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}
