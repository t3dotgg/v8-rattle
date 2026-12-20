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

use crate::imports::{flag_impl_vtable, name, read, read_one_bool, read_one_word, register_command_line_flag, set_callback};
use crate::include::v8_maybe::Destroy;
use crate::lib::absl::base::call_once::once_flag;
use crate::lib::absl::base::fast_type_id::{
    FastTypeIdType, fast_type_id_bool, fast_type_id_bool_optional, fast_type_id_duration,
    fast_type_id_string_basic_string, fast_type_id_string_optional, fast_type_id_time_budget_type, fast_type_id_usize,
    fast_type_id_usize_optional,
};
use crate::lib::absl::flags::commandlineflag::CommandLineFlag;
use crate::lib::absl::flags::internal::sequence_lock::SequenceLock;
use crate::lib::absl::flags::marshalling::{
    parse_flag, parse_flag_bool, parse_flag_duration, parse_flag_string, parse_flag_time_budget_type, parse_flag_usize,
    unparse_flag, unparse_flag_bool, unparse_flag_string, unparse_flag_usize,
};
use crate::lib::absl::synchronization::mutex::Mutex;
use crate::lib::absl::time::time::Duration;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicMaskedPointer, MEMORY_ORDER_ACQUIRE, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::bit::bit_cast;
use crate::lib::memory::{AllocatorTraitsAlignedSpace, allocator, allocator_traits};
use crate::lib::optional::{OptionalStringBasicString, optional};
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
pub unsafe fn gen_runtime_type_id() -> *const type_info { std::ptr::null::<type_info>() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray<const N: usize> {
    pub value: [i8; N],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpMsg {
    pub literal: *const i8,
}

impl FlagHelpMsg {
    #[inline(always)]
    pub unsafe fn gen_func(&self) -> *mut Option<unsafe extern "C" fn(*mut string)> {
        &raw const self.literal as *mut Option<unsafe extern "C" fn(*mut string)>
    }
}

impl FlagHelpMsg {
    #[inline]
    pub unsafe fn new(help_msg: *const i8) -> Self { Self { literal: help_msg } }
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
pub unsafe fn help_arg<const N: usize>(value: *const FixedCharArray<N>) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::LITERAL }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefaultSrc {
    pub long_value: isize,
}

impl FlagDefaultSrc {
    #[inline(always)]
    pub unsafe fn bool_value(&self) -> *mut bool { &raw const self.long_value as *mut bool }

    #[inline(always)]
    pub unsafe fn short_value(&self) -> *mut i16 { &raw const self.long_value as *mut i16 }

    #[inline(always)]
    pub unsafe fn unsigned_short_value(&self) -> *mut u16 { &raw const self.long_value as *mut u16 }

    #[inline(always)]
    pub unsafe fn int_value(&self) -> *mut i32 { &raw const self.long_value as *mut i32 }

    #[inline(always)]
    pub unsafe fn unsigned_int_value(&self) -> *mut u32 { &raw const self.long_value as *mut u32 }

    #[inline(always)]
    pub unsafe fn unsigned_long_value(&self) -> *mut usize { &raw const self.long_value as *mut usize }

    #[inline(always)]
    pub unsafe fn long_long_value(&self) -> *mut i64 { &raw const self.long_value as *mut i64 }

    #[inline(always)]
    pub unsafe fn unsigned_long_long_value(&self) -> *mut u64 { &raw const self.long_value as *mut u64 }

    #[inline(always)]
    pub unsafe fn double_value(&self) -> *mut f64 { &raw const self.long_value as *mut f64 }

    #[inline(always)]
    pub unsafe fn float_value(&self) -> *mut f32 { &raw const self.long_value as *mut f32 }

    #[inline(always)]
    pub unsafe fn dynamic_value(&self) -> *mut *mut rt::c_void { &raw const self.long_value as *mut *mut rt::c_void }

    #[inline(always)]
    pub unsafe fn gen_func(&self) -> *mut Option<unsafe extern "C" fn(*mut rt::c_void)> {
        &raw const self.long_value as *mut Option<unsafe extern "C" fn(*mut rt::c_void)>
    }
}

impl FlagDefaultSrc {
    #[inline]
    pub unsafe fn new(gen_func_arg: Option<unsafe fn(*mut rt::c_void)>) -> Self {
        let mut this = Self { long_value: 0 };
        *this.gen_func() = rt::c_callback(gen_func_arg);
        this
    }

    #[inline]
    pub unsafe fn from_bool(value: bool) -> Self {
        let mut this = Self { long_value: 0 };
        *this.bool_value() = value;
        this
    }

    #[inline]
    pub unsafe fn from_usize(value: usize) -> Self {
        let mut this = Self { long_value: 0 };
        *this.unsigned_long_value() = value;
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
pub unsafe fn init_default_value_optional(ret: *mut OptionalStringBasicString, t: *mut OptionalStringBasicString) {
    OptionalStringBasicString::construct_move(ret, t);
}

#[inline]
pub unsafe fn init_default_value_basic_string(ret: *mut string, t: *mut string) { *ret = string::new_move(t); }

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
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForfuzzFor::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forinternal_override_total_time_limit(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternalOverrideTotalTimeLimit::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forreplay_corpus_for(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForreplayCorpusFor::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forsubprocess_cleanup_timeout(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForsubprocessCleanupTimeout::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_fortime_limit_per_input(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenFortimeLimitPerInput::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_fortime_budget_type(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenFortimeBudgetType::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forupdate_corpus_database(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForupdateCorpusDatabase::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forexecution_id(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForexecutionId::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forinternal_centipede_command(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternalCentipedeCommand::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forinternal_crashing_input_to_reproduce(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternalCrashingInputToReproduce::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forinternal_override_fuzz_test(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternalOverrideFuzzTest::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forjobs(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForjobs::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forcorpus_database(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForcorpusDatabase::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forfuzz(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForfuzz::gen_)),
        kind: flag_default_kind::GEN_FUNC,
    }
}

#[inline]
pub unsafe fn default_arg_i8_absl_flag_default_gen_forreplay_corpus(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForreplayCorpus::gen_)),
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
    pub value: atomic<isize, AtomicBaseTrue<isize>>,
}

impl FlagOneWordValue {
    #[inline]
    pub unsafe fn uninitialized() -> isize { -6076574518398440533 }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { value: atomic::<isize, AtomicBaseTrue<isize>>::from_d(Self::uninitialized()) }
    }

    #[inline]
    pub unsafe fn with_v(v: isize) -> Self { Self { value: atomic::<isize, AtomicBaseTrue<isize>>::from_d(v) } }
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
    pub ptr: *mut rt::c_void,
}

impl MaskedPointer {
    #[inline]
    pub unsafe fn new(rhs: *mut rt::c_void) -> Self { Self { ptr: rhs } }

    #[inline(always)]
    pub unsafe fn ptr(self) -> *mut rt::c_void { (self.ptr as usize & Self::PTR_VALUE_MASK) as *mut rt::c_void }

    #[inline(always)]
    pub unsafe fn allows_unprotected_read(self) -> bool {
        (self.ptr as usize & Self::ALLOWS_UNPROTECTED_READ) == Self::ALLOWS_UNPROTECTED_READ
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
    pub unsafe fn new(initial_buffer: *mut rt::c_void) -> Self {
        Self { value: AtomicMaskedPointer::from_d(MaskedPointer::new(initial_buffer)) }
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> FlagValueValueAndInitBit<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FlagOneWordValue::with_v(0), _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn get(this: *const Self, p1: *const SequenceLock, dst: *mut T) -> bool {
        let storage = __atomic_base::<isize, __cxx_atomic_base_impl<isize>>::load(
            &raw const (*this).base.value.base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if storage == 0 {
            // This assert is to ensure that the initialization inside FlagImpl::Init
            // is able to set init member correctly.
            return false;
        }
        *dst = bit_cast::<isize, FlagValueAndInitBit<T>>(&raw const storage).value;
        true
    }
}

impl<T: Copy> GetWithSequenceLock<T> for FlagValueValueAndInitBit<T> {
    #[inline(always)]
    unsafe fn get(this: *const Self, p1: *const SequenceLock, dst: *mut T) -> bool {
        FlagValueValueAndInitBit::<T>::get(this, p1, dst)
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

impl FlagValueOneWordAtomic {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FlagOneWordValue::new() } }

    #[inline(always)]
    pub unsafe fn get(this: *const Self, p1: *const SequenceLock, dst: *mut usize) -> bool {
        let one_word_val = __atomic_base::<isize, __cxx_atomic_base_impl<isize>>::load(
            &raw const (*this).base.value.base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if one_word_val == FlagOneWordValue::uninitialized() {
            return false;
        }
        *dst = rt::bit_cast(one_word_val);
        true
    }
}

rt::forward!(FlagValueOneWordAtomic as GetWithSequenceLock<usize>: get(this: *const Self, p1: *const SequenceLock, dst: *mut usize) -> bool = Self::get);

/// This specialization represents the storage of flag values types with the
/// SEQUENCE_LOCKED storage kind. This storage is used by trivially copyable
/// types with size greater than 8 bytes. This storage relies on uninitialized
/// state of the SequenceLock to indicate that the value has been initialized or
/// not. This storage also provides lock-free read access to the underlying
/// value once it is initialized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValueSequenceLocked<T> {
    pub value_words: [atomic<usize, AtomicBaseTrue<usize>>; 2],
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> FlagValueSequenceLocked<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { value_words: [rt::zeroed!(atomic<usize, AtomicBaseTrue<usize>>); 2], _of: std::marker::PhantomData };
        rt::construct_array(
            &raw mut this.value_words as *mut atomic<usize, AtomicBaseTrue<usize>>,
            rt::len(&raw const this.value_words),
            |e_1| *e_1 = atomic::<usize, AtomicBaseTrue<usize>>::new(),
        );
        this
    }

    #[inline(always)]
    pub unsafe fn get(this: *const Self, lock: *const SequenceLock, dst: *mut T) -> bool {
        SequenceLock::try_read(
            lock,
            dst as *mut rt::c_void,
            &raw const (*this).value_words as *const atomic<usize, AtomicBaseTrue<usize>>,
            size_of::<T>(),
        )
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
pub struct FlagValue<T> {
    pub base: FlagMaskedPointerValue,
    pub buffer: rt::Room<T>,
}

impl<T: Copy> FlagValue<T> {
    /// We const initialize the value with unmasked pointer to the internal buffer,
    /// making sure it is not a candidate for unprotected read. This way we can
    /// ensure Init is done before any access to the flag value.
    #[inline]
    pub unsafe fn construct<const N: usize>(this: *mut Self) {
        *(this as *mut FlagMaskedPointerValue) =
            FlagMaskedPointerValue::new(&raw mut (*(&raw mut (*this).buffer as *mut [i8; N]))[0] as *mut rt::c_void);
        *(&raw mut (*this).buffer as *mut [i8; N]) = [0; N];
    }
}

impl FlagValue<OptionalStringBasicString> {
    #[inline(always)]
    pub unsafe fn get(this: *const Self, p1: *const SequenceLock, dst: *mut OptionalStringBasicString) -> bool {
        let ptr_value = __atomic_base::<MaskedPointer, __cxx_atomic_base_impl<MaskedPointer>>::load(
            &raw const (*this).base.value.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if ptr_value.allows_unprotected_read() {
            OptionalStringBasicString::construct_copy_optional(
                dst,
                ptr_value.ptr() as *const OptionalStringBasicString,
            );
            return true;
        }
        false
    }
}

impl FlagValue<string> {
    #[inline(always)]
    pub unsafe fn get(this: *const Self, p1: *const SequenceLock, dst: *mut string) -> bool {
        let ptr_value = __atomic_base::<MaskedPointer, __cxx_atomic_base_impl<MaskedPointer>>::load(
            &raw const (*this).base.value.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if ptr_value.allows_unprotected_read() {
            rt::new_at(dst, string::new_copy(ptr_value.ptr() as *const string));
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
    pub name: *const i8,
    /// Flags type passed to ABSL_FLAG as first arg.
    pub type_name: *const i8,
    /// The file name where ABSL_FLAG resides.
    pub filename: *const i8,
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
    pub callback: *mut FlagCallback,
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
    pub unsafe fn set_help_source_kind(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_48, 0, 1, value as u8) }

    /// Kind of storage this flag is using for the flag's value.
    #[inline(always)]
    pub unsafe fn value_storage_kind_bits(&self) -> u8 { rt::bits_get(&raw const self.bits_48, 1, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set_value_storage_kind(&mut self, value: u8) {
        rt::bits_set(&raw mut self.bits_48, 1, 2, value as u8)
    }

    // Mutable flag's state (guarded by `data_guard`).

    /// def_kind is not guard by DataGuard() since it is accessed in Init without
    /// locks.
    #[inline(always)]
    pub unsafe fn def_kind(&self) -> u8 { rt::bits_get(&raw const self.bits_49, 0, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set_def_kind(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_49, 0, 2, value as u8) }

    /// Has this flag's value been modified?
    #[inline(always)]
    pub unsafe fn modified(&self) -> bool { rt::bits_get(&raw const self.bits_49, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_modified(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_49, 2, 1, value as u8) }

    /// Has this flag been specified on command line.
    #[inline(always)]
    pub unsafe fn on_command_line(&self) -> bool { rt::bits_get(&raw const self.bits_49, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_on_command_line(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_49, 3, 1, value as u8) }
}

impl FlagImpl {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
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
            callback: std::ptr::null_mut::<FlagCallback>(),
            default_value: rt::room!(FlagDefaultSrc),
            data_guard: rt::room!(rt::Room<Mutex>),
        };
        this.base.vptr = (flag_impl_vtable.p() as *const usize).add(2) as *const rt::Table;
        this.set_help_source_kind(help.kind);
        this.set_value_storage_kind(value_kind);
        this.set_def_kind(default_arg.kind);
        this.init_control = once_flag::new();
        this.seq_lock = SequenceLock::new();
        this.callback = std::ptr::null_mut::<FlagCallback>();
        this.default_value = default_arg.source;
        *(&raw mut this.data_guard as *mut [u8; 8]) = [0; size_of::<Mutex>()];
        this
    }

    #[inline]
    pub unsafe fn read(this: *const Self, value: *mut bool) { *value = read_one_bool(this); }

    #[inline]
    pub unsafe fn read_usize(this: *const Self, value: *mut usize) {
        let v = read_one_word(this);
        (value as *mut isize).write_unaligned(v);
    }

    #[inline]
    pub unsafe fn read_value<T: Copy>(this: *const Self, value: *mut T) {
        *value = bit_cast::<isize, FlagValueAndInitBit<T>>(&read_one_word(this)).value;
    }
}

rt::forward!(FlagImpl as Read<usize>: read(this: *const Self, value: *mut usize) = Self::read_usize);
rt::forward!(FlagImpl as Read<TimeBudgetType>: read(this: *const Self, value: *mut TimeBudgetType) = Self::read_value::<TimeBudgetType>);
rt::forward!(FlagImpl as Read<optional<bool>>: read(this: *const Self, value: *mut optional<bool>) = Self::read_value::<optional<bool>>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag<T, U = FlagValueValueAndInitBit<T>> {
    /// Flag's data
    /// The implementation depends on value field to be placed exactly after the
    /// impl_ field, so that impl_ can figure out the offset to the value and
    /// access it.
    pub impl_: FlagImpl,
    pub value: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type FlagUsize = Flag<optional<usize>, FlagValueSequenceLocked<optional<usize>>>;

impl Flag<Duration, FlagValueSequenceLocked<Duration>> {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_duration),
                help,
                storage_kind::<{ flag_value_storage_kind::SEQUENCE_LOCKED }>(),
                default_arg,
            ),
            value: FlagValueSequenceLocked::<Duration>::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl Flag<bool> {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_bool),
                help,
                storage_kind::<{ flag_value_storage_kind::VALUE_AND_INIT_BIT }>(),
                default_arg,
            ),
            value: FlagValueValueAndInitBit::<bool>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn get_bool(this: *const Self) -> bool {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = GetU::<bool>::new_bool();
        if !FlagValueValueAndInitBit::<bool>::get(
            &raw const (*this).value,
            &raw const (*this).impl_.seq_lock,
            &raw mut u.value,
        ) {
            FlagImpl::read(&raw const (*this).impl_, &raw mut u.value);
        }
        u.value
    }
}

impl Flag<TimeBudgetType> {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_time_budget_type),
                help,
                storage_kind::<{ flag_value_storage_kind::VALUE_AND_INIT_BIT }>(),
                default_arg,
            ),
            value: FlagValueValueAndInitBit::<TimeBudgetType>::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl Flag<optional<bool>> {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_bool_optional),
                help,
                storage_kind::<{ flag_value_storage_kind::VALUE_AND_INIT_BIT }>(),
                default_arg,
            ),
            value: FlagValueValueAndInitBit::<optional<bool>>::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl Flag<OptionalStringBasicString, FlagValue<OptionalStringBasicString>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) {
        (*this).impl_ = FlagImpl::new(
            name,
            type_name,
            filename,
            Some(flag_ops_string_optional),
            help,
            storage_kind::<{ flag_value_storage_kind::HEAP_ALLOCATED }>(),
            default_arg,
        );
        FlagValue::<OptionalStringBasicString>::construct::<32>(&raw mut (*this).value);
    }

    #[inline(always)]
    pub unsafe fn get_string_optional(ret: *mut OptionalStringBasicString, this: *const Self) {
        // See implementation notes in CommandLineFlag::Get().
        rt::scoped!(GetU<OptionalStringBasicString>, u = GetU::<OptionalStringBasicString>::new());
        if !FlagValue::<OptionalStringBasicString>::get(
            &raw const (*this).value,
            &raw const (*this).impl_.seq_lock,
            &raw mut u.value,
        ) {
            read(&raw const (*this).impl_, &raw mut u.value as *mut rt::c_void);
        }
        OptionalStringBasicString::construct_move(ret, &raw mut u.value);
    }
}

impl FlagUsize {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_usize_optional),
                help,
                storage_kind::<{ flag_value_storage_kind::SEQUENCE_LOCKED }>(),
                default_arg,
            ),
            value: FlagValueSequenceLocked::<optional<usize>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    /// CommandLineFlag interface
    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { name(&raw const (*this).impl_) }
}

impl Flag<string, FlagValue<string>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) {
        (*this).impl_ = FlagImpl::new(
            name,
            type_name,
            filename,
            Some(flag_ops_string_basic_string),
            help,
            storage_kind::<{ flag_value_storage_kind::HEAP_ALLOCATED }>(),
            default_arg,
        );
        FlagValue::<string>::construct::<24>(&raw mut (*this).value);
    }

    #[inline(always)]
    pub unsafe fn get_string_basic_string(ret: *mut string, this: *const Self) {
        // See implementation notes in CommandLineFlag::Get().
        rt::scoped!(GetU<string>, u = GetU::<string>::new());
        if !FlagValue::<string>::get(&raw const (*this).value, &raw const (*this).impl_.seq_lock, &raw mut u.value) {
            read(&raw const (*this).impl_, &raw mut u.value as *mut rt::c_void);
        }
        *ret = string::new_move(&raw mut u.value);
    }
}

impl Flag<usize, FlagValueOneWordAtomic> {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(flag_ops_usize),
                help,
                storage_kind::<{ flag_value_storage_kind::ONE_WORD_ATOMIC }>(),
                default_arg,
            ),
            value: FlagValueOneWordAtomic::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> Flag<T, FlagValueSequenceLocked<T>> {
    #[inline(always)]
    pub unsafe fn get_2(this: *const Self) -> T {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = GetU::<T>::new();
        if !FlagValueSequenceLocked::<T>::get(
            &raw const (*this).value,
            &raw const (*this).impl_.seq_lock,
            &raw mut u.value,
        ) {
            read(&raw const (*this).impl_, &raw mut u.value as *mut rt::c_void);
        }
        u.value
    }
}

impl<T: Copy, U: Copy> Flag<T, U> {
    #[inline(always)]
    pub unsafe fn get(this: *const Self) -> T
    where
        GetU<T>: New,
        U: GetWithSequenceLock<T>,
        FlagImpl: Read<T>,
    {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = <GetU<T> as New>::new();
        if !<U as GetWithSequenceLock<T>>::get(
            &raw const (*this).value,
            &raw const (*this).impl_.seq_lock,
            &raw mut u.value,
        ) {
            <FlagImpl as Read<T>>::read(&raw const (*this).impl_, &raw mut u.value);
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        <T as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).value);
    }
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

impl<T: Copy> rt::Destroy for GetU<T>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut GetU<T>) { GetU::<T>::destroy(this) }
}

pub trait GetWithSequenceLock<T>: Sized {
    unsafe fn get(this: *const Self, p1: *const SequenceLock, dst: *mut T) -> bool;
}

pub trait Read<T>: Sized {
    unsafe fn read(this: *const FlagImpl, value: *mut T);
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

rt::forward!(Flag<OptionalStringBasicString, FlagValue<OptionalStringBasicString>> as Get<OptionalStringBasicString>: get(ret: *mut OptionalStringBasicString, this: *const Self) = Flag::<OptionalStringBasicString, FlagValue<OptionalStringBasicString>>::get_string_optional);
rt::forward!(Flag<string, FlagValue<string>> as Get<string>: get(ret: *mut string, this: *const Self) = Flag::<string, FlagValue<string>>::get_string_basic_string);
rt::forward!(GetU<Duration> as New: new() -> Self = Self::new);

impl<T: Copy> New for GetU<optional<T>> {
    #[inline(always)]
    unsafe fn new() -> Self { GetU::<optional<T>>::new() }
}

rt::forward!(GetU<OptionalStringBasicString> as New: new() -> Self = Self::new);
rt::forward!(GetU<string> as New: new() -> Self = Self::new);
rt::forward!(GetU<TimeBudgetType> as New: new() -> Self = GetU::<TimeBudgetType>::new_time_budget_type);
rt::forward!(GetU<usize> as New: new() -> Self = GetU::<usize>::new_usize);

//
// Trampoline for friend access

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagImplPeer {
    pub _empty: u8,
}

impl FlagImplPeer {
    #[inline(always)]
    pub unsafe fn invoke_get_2<T: Copy>(flag: *const Flag<T, FlagValueSequenceLocked<T>>) -> T {
        Flag::<T, FlagValueSequenceLocked<T>>::get_2(flag)
    }

    #[inline(always)]
    pub unsafe fn invoke_get<T: Copy, U: Copy>(flag: *const Flag<T, U>) -> T
    where
        GetU<T>: New,
        U: GetWithSequenceLock<T>,
        FlagImpl: Read<T>,
    {
        Flag::<T, U>::get(flag)
    }

    #[inline(always)]
    pub unsafe fn invoke_get_3<T: Copy>(ret: *mut T, flag: *const Flag<T, FlagValue<T>>)
    where
        Flag<T, FlagValue<T>>: Get<T>,
    {
        <Flag<T, FlagValue<T>> as Get<T>>::get(ret, flag);
    }

    #[inline(always)]
    pub unsafe fn invoke_get_bool(flag: *const Flag<bool>) -> bool { <Flag<bool>>::get_bool(flag) }
}

pub trait Get<T>: Sized {
    unsafe fn get(ret: *mut T, this: *const Self);
}

/// Forward declaration for Flag value specific operations.
///
/// Implementation of Flag value specific operations routine.
pub unsafe fn flag_ops_duration(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<Duration>>);
            return allocator_traits::<allocator<AlignedSpace<Duration>>>::allocate::<AlignedSpace<Duration>>(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::DELETE => {
            let p = v2 as *mut Duration;
            let mut alloc_ = rt::room!(allocator<AlignedSpace<Duration>>);
            allocator_traits::<allocator<AlignedSpace<Duration>>>::deallocate::<AlignedSpace<Duration>>(
                &raw mut alloc_,
                p as *mut AlignedSpace<Duration>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY => {
            *(v2 as *mut Duration) = *(v1 as *const Duration);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2 as *mut Duration, *(v1 as *const Duration));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::SIZEOF => return size_of::<Duration>() as *mut rt::c_void,
        flag_op::FAST_TYPE_ID => return bit_cast::<FastTypeIdType, *mut rt::c_void>(&fast_type_id_duration()),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id() as *mut rt::c_void,
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut Duration);
            if !parse_flag_duration(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut Duration) = temp;
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::temp!(t, string);
                unparse_flag::<Duration, Duration, ()>(t.p(), *(v1 as *const Duration));
                string::assign_move(v2 as *mut string, t.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueSequenceLocked<Duration>>();
            let offset: usize = (size_of::<FlagImpl>() + round_to - 1) / round_to * round_to;
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn flag_ops_bool(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace_2<bool, 1>>);
            return allocator_traits::<allocator<AlignedSpace_2<bool, 1>>>::allocate::<AlignedSpace_2<bool, 1>>(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::DELETE => {
            let p = v2 as *mut bool;
            let mut alloc_ = rt::room!(allocator<AlignedSpace_2<bool, 1>>);
            allocator_traits::<allocator<AlignedSpace_2<bool, 1>>>::deallocate::<AlignedSpace_2<bool, 1>>(
                &raw mut alloc_,
                p as *mut AlignedSpace_2<bool, 1>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY => {
            *(v2 as *mut bool) = *(v1 as *const bool);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2 as *mut bool, *(v1 as *const bool));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::SIZEOF => return size_of::<bool>() as *mut rt::c_void,
        flag_op::FAST_TYPE_ID => return bit_cast::<FastTypeIdType, *mut rt::c_void>(&fast_type_id_bool()),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id() as *mut rt::c_void,
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut bool);
            if !parse_flag_bool(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut bool) = temp;
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::temp!(t, string);
                unparse_flag_bool(t.p(), *(v1 as *const bool));
                string::assign_move(v2 as *mut string, t.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueValueAndInitBit<bool>>();
            let offset: usize = (size_of::<FlagImpl>() + round_to - 1) / round_to * round_to;
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn flag_ops_time_budget_type(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<TimeBudgetType>>);
            return allocator_traits::<allocator<AlignedSpace<TimeBudgetType>>>::allocate::<AlignedSpace<TimeBudgetType>>(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::DELETE => {
            let p = v2 as *mut TimeBudgetType;
            let mut alloc_ = rt::room!(allocator<AlignedSpace<TimeBudgetType>>);
            allocator_traits::<allocator<AlignedSpace<TimeBudgetType>>>::deallocate::<AlignedSpace<TimeBudgetType>>(
                &raw mut alloc_,
                p as *mut AlignedSpace<TimeBudgetType>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY => {
            *(v2 as *mut TimeBudgetType) = *(v1 as *const TimeBudgetType);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2 as *mut TimeBudgetType, *(v1 as *const TimeBudgetType));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::SIZEOF => return size_of::<TimeBudgetType>() as *mut rt::c_void,
        flag_op::FAST_TYPE_ID => return bit_cast::<FastTypeIdType, *mut rt::c_void>(&fast_type_id_time_budget_type()),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id() as *mut rt::c_void,
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut TimeBudgetType);
            if !parse_flag_time_budget_type(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut TimeBudgetType) = temp;
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::temp!(t, string);
                unparse_flag::<TimeBudgetType, TimeBudgetType, ()>(t.p(), *(v1 as *const TimeBudgetType));
                string::assign_move(v2 as *mut string, t.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueValueAndInitBit<TimeBudgetType>>();
            let offset: usize = (size_of::<FlagImpl>() + round_to - 1) / round_to * round_to;
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn flag_ops_bool_optional(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace_2<optional<bool>, 2>>);
            return AllocatorTraitsAlignedSpace::allocate::<AlignedSpace_2<optional<bool>, 2>>(&raw mut alloc_, 1)
                as *mut rt::c_void;
        }
        flag_op::DELETE => {
            let p = v2 as *mut optional<bool>;
            let mut alloc_ = rt::room!(allocator<AlignedSpace_2<optional<bool>, 2>>);
            AllocatorTraitsAlignedSpace::deallocate::<AlignedSpace_2<optional<bool>, 2>>(
                &raw mut alloc_,
                p as *mut AlignedSpace_2<optional<bool>, 2>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY => {
            *(v2 as *mut optional<bool>) = *(v1 as *const optional<bool>);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2 as *mut optional<bool>, *(v1 as *const optional<bool>));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::SIZEOF => return size_of::<optional<bool>>() as *mut rt::c_void,
        flag_op::FAST_TYPE_ID => return bit_cast::<FastTypeIdType, *mut rt::c_void>(&fast_type_id_bool_optional()),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id() as *mut rt::c_void,
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut optional<bool>);
            if !parse_flag::<optional<bool>, bool>(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut optional<bool>) = temp;
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::temp!(t, string);
                unparse_flag::<*const optional<bool>, optional<bool>, bool>(t.p(), v1 as *const optional<bool>);
                string::assign_move(v2 as *mut string, t.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueValueAndInitBit<optional<bool>>>();
            let offset: usize = (size_of::<FlagImpl>() + round_to - 1) / round_to * round_to;
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn flag_ops_string_optional(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<OptionalStringBasicString>>);
            return allocator_traits::<allocator<AlignedSpace<OptionalStringBasicString>>>::allocate::<
                AlignedSpace<OptionalStringBasicString>,
            >(&raw mut alloc_, 1) as *mut rt::c_void;
        }
        flag_op::DELETE => {
            let p = v2 as *mut OptionalStringBasicString;
            OptionalStringBasicString::destroy(p);
            let mut alloc_ = rt::room!(allocator<AlignedSpace<OptionalStringBasicString>>);
            allocator_traits::<allocator<AlignedSpace<OptionalStringBasicString>>>::deallocate::<
                AlignedSpace<OptionalStringBasicString>,
            >(&raw mut alloc_, p as *mut AlignedSpace<OptionalStringBasicString>, 1);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY => {
            OptionalStringBasicString::assign_optional(
                v2 as *mut OptionalStringBasicString,
                v1 as *const OptionalStringBasicString,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY_CONSTRUCT => {
            OptionalStringBasicString::construct_copy_optional(
                v2 as *mut OptionalStringBasicString,
                v1 as *const OptionalStringBasicString,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::SIZEOF => return size_of::<OptionalStringBasicString>() as *mut rt::c_void,
        flag_op::FAST_TYPE_ID => return bit_cast::<FastTypeIdType, *mut rt::c_void>(&fast_type_id_string_optional()),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id() as *mut rt::c_void,
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            rt::object!(
                temp = OptionalStringBasicString::construct_copy_optional(v2 as *const OptionalStringBasicString)
            );
            if !parse_flag::<OptionalStringBasicString, string>(*(v1 as *const string_view), temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            OptionalStringBasicString::assign_move(v2 as *mut OptionalStringBasicString, temp);
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::temp!(t, string);
                unparse_flag::<*const OptionalStringBasicString, OptionalStringBasicString, string>(
                    t.p(),
                    v1 as *const OptionalStringBasicString,
                );
                string::assign_move(v2 as *mut string, t.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue<OptionalStringBasicString>>();
            let offset: usize = (size_of::<FlagImpl>() + round_to - 1) / round_to * round_to;
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn flag_ops_usize_optional(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<optional<usize>>>);
            return allocator_traits::<allocator<AlignedSpace<optional<usize>>>>::allocate::<AlignedSpace<optional<usize>>>(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::DELETE => {
            let p = v2 as *mut optional<usize>;
            let mut alloc_ = rt::room!(allocator<AlignedSpace<optional<usize>>>);
            allocator_traits::<allocator<AlignedSpace<optional<usize>>>>::deallocate::<AlignedSpace<optional<usize>>>(
                &raw mut alloc_,
                p as *mut AlignedSpace<optional<usize>>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY => {
            optional::<usize>::assign_optional(v2 as *mut optional<usize>, v1 as *const optional<usize>);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2 as *mut optional<usize>, *(v1 as *const optional<usize>));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::SIZEOF => return size_of::<optional<usize>>() as *mut rt::c_void,
        flag_op::FAST_TYPE_ID => return bit_cast::<FastTypeIdType, *mut rt::c_void>(&fast_type_id_usize_optional()),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id() as *mut rt::c_void,
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut optional<usize>);
            if !parse_flag::<optional<usize>, usize>(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            optional::<usize>::assign_move(v2 as *mut optional<usize>, &raw mut temp);
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::temp!(t, string);
                unparse_flag::<*const optional<usize>, optional<usize>, usize>(t.p(), v1 as *const optional<usize>);
                string::assign_move(v2 as *mut string, t.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueSequenceLocked<optional<usize>>>();
            let offset: usize = (size_of::<FlagImpl>() + round_to - 1) / round_to * round_to;
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn flag_ops_string_basic_string(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<string>>);
            return allocator_traits::<allocator<AlignedSpace<string>>>::allocate::<AlignedSpace<string>>(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::DELETE => {
            let p = v2 as *mut string;
            string::destroy(p);
            let mut alloc_ = rt::room!(allocator<AlignedSpace<string>>);
            allocator_traits::<allocator<AlignedSpace<string>>>::deallocate::<AlignedSpace<string>>(
                &raw mut alloc_,
                p as *mut AlignedSpace<string>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY => {
            string::assign_str_str_2(v2 as *mut string, v1 as *const string);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2 as *mut string, string::new_copy(v1 as *const string));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::SIZEOF => return size_of::<string>() as *mut rt::c_void,
        flag_op::FAST_TYPE_ID => {
            return bit_cast::<FastTypeIdType, *mut rt::c_void>(&fast_type_id_string_basic_string());
        }
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id() as *mut rt::c_void,
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            rt::scoped!(string, temp = string::new_copy(v2 as *const string));
            if !parse_flag_string(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            string::assign_move(v2 as *mut string, &raw mut temp);
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::temp!(t, string);
                unparse_flag_string(t.p(), v1 as *const string);
                string::assign_move(v2 as *mut string, t.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue<string>>();
            let offset: usize = (size_of::<FlagImpl>() + round_to - 1) / round_to * round_to;
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn flag_ops_usize(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::ALLOC => {
            let mut alloc_ = rt::room!(allocator<AlignedSpace<usize>>);
            return allocator_traits::<allocator<AlignedSpace<usize>>>::allocate::<AlignedSpace<usize>>(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::DELETE => {
            let p = v2 as *mut usize;
            let mut alloc_ = rt::room!(allocator<AlignedSpace<usize>>);
            allocator_traits::<allocator<AlignedSpace<usize>>>::deallocate::<AlignedSpace<usize>>(
                &raw mut alloc_,
                p as *mut AlignedSpace<usize>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY => {
            *(v2 as *mut usize) = *(v1 as *const usize);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::COPY_CONSTRUCT => {
            rt::new_at(v2 as *mut usize, *(v1 as *const usize));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::SIZEOF => return size_of::<usize>() as *mut rt::c_void,
        flag_op::FAST_TYPE_ID => return bit_cast::<FastTypeIdType, *mut rt::c_void>(&fast_type_id_usize()),
        flag_op::RUNTIME_TYPE_ID => return gen_runtime_type_id() as *mut rt::c_void,
        flag_op::PARSE => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut usize);
            if !parse_flag_usize(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut usize) = temp;
            return v2;
        }
        flag_op::UNPARSE => {
            {
                rt::temp!(t, string);
                unparse_flag_usize(t.p(), *(v1 as *const usize));
                string::assign_move(v2 as *mut string, t.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::VALUE_OFFSET => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValueOneWordAtomic>();
            let offset: usize = (size_of::<FlagImpl>() + round_to - 1) / round_to * round_to;
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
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
    pub _of: std::marker::PhantomData<T>,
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
    pub flag: *mut Flag<T, U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type FlagRegistrarUsize = FlagRegistrar<optional<usize>, FlagValueSequenceLocked<optional<usize>>>;

impl<T: Copy, U: Copy> FlagRegistrar<T, U> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, flag: *mut Flag<T, U>, filename: *const i8) {
        (*this).flag = flag;
        register_command_line_flag(&raw mut (*(*this).flag).impl_.base, filename);
    }

    #[inline]
    pub unsafe fn on_update(this: *mut Self, cb: Option<unsafe fn()>) -> Self {
        set_callback(&raw mut (*(*this).flag).impl_, rt::c_callback(cb));
        *this
    }

    /// Makes the registrar die gracefully as an empty struct on a line where
    /// registration happens. Registrar objects are intended to live only as
    /// temporary.
    /// NOLINT
    #[inline]
    pub unsafe fn to_flag_registrar_empty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}
