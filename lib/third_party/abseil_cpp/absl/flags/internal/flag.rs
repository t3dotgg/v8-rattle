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

use crate::imports::{FlagImpl_VTABLE, Name, Read, ReadOneBool, ReadOneWord, RegisterCommandLineFlag, SetCallback};
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_MaskedPointer_0, __atomic_base_isize_0, atomic_isize,
};
use crate::lib::__atomic::memory_order::memory_order_acquire;
use crate::lib::__bit::bit_cast::__Cr_bit_cast_T_34_6f73d;
use crate::lib::__memory::allocator::{
    __Cr_allocator_AlignedSpace_0b67f, __Cr_allocator_AlignedSpace_0f074, __Cr_allocator_AlignedSpace_3cb66,
    __Cr_allocator_AlignedSpace_a841a, __Cr_allocator_AlignedSpace_f7226, allocator,
};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::call_once::once_flag;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::{
    FastTypeIdType, FastTypeId_Duration, FastTypeId_TimeBudgetType, FastTypeId_bool, FastTypeId_optional_bool,
    FastTypeId_optional_string, FastTypeId_optional_usize, FastTypeId_string, FastTypeId_usize,
};
use crate::lib::third_party::abseil_cpp::absl::flags::commandlineflag::CommandLineFlag;
use crate::lib::third_party::abseil_cpp::absl::flags::internal::sequence_lock::SequenceLock;
use crate::lib::third_party::abseil_cpp::absl::flags::marshalling::{
    ParseFlag_Duration, ParseFlag_TimeBudgetType, ParseFlag_bool, ParseFlag_optional_bool, ParseFlag_optional_string,
    ParseFlag_optional_usize, ParseFlag_string, ParseFlag_usize, UnparseFlag_Duration, UnparseFlag_TimeBudgetType,
    UnparseFlag_bool, UnparseFlag_optional_bool, UnparseFlag_optional_string, UnparseFlag_optional_usize,
    UnparseFlag_string, UnparseFlag_usize,
};
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::Mutex;
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::lib::typeinfo::type_info;
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{
    AbslFlagDefaultGenForcontinue_after_crash, AbslFlagDefaultGenForcorpus_database, AbslFlagDefaultGenForexecution_id,
    AbslFlagDefaultGenForfuzz, AbslFlagDefaultGenForfuzz_for, AbslFlagDefaultGenForinternal_centipede_command,
    AbslFlagDefaultGenForinternal_crashing_input_to_reproduce, AbslFlagDefaultGenForinternal_override_fuzz_test,
    AbslFlagDefaultGenForinternal_override_total_time_limit, AbslFlagDefaultGenForjobs,
    AbslFlagDefaultGenForlist_fuzz_tests, AbslFlagDefaultGenForprint_subprocess_log,
    AbslFlagDefaultGenForreplay_corpus, AbslFlagDefaultGenForreplay_corpus_for,
    AbslFlagDefaultGenForreplay_crash_attempts, AbslFlagDefaultGenForreproduce_findings_as_separate_tests,
    AbslFlagDefaultGenForrss_limit_mb, AbslFlagDefaultGenForstack_limit_kb,
    AbslFlagDefaultGenForsubprocess_cleanup_timeout, AbslFlagDefaultGenFortime_budget_type,
    AbslFlagDefaultGenFortime_limit_per_input, AbslFlagDefaultGenForunguided,
    AbslFlagDefaultGenForupdate_corpus_database,
};
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;

//
// Flag value type operations, eg., parsing, copying, etc. are provided
// by function specific to that type with a signature matching FlagOpFn.

pub type FlagOp = i32;
pub mod flag_op {
    pub const kAlloc: i32 = 0;
    pub const kDelete: i32 = 1;
    pub const kCopy: i32 = 2;
    pub const kCopyConstruct: i32 = 3;
    pub const kSizeof: i32 = 4;
    pub const kFastTypeId: i32 = 5;
    pub const kRuntimeTypeId: i32 = 6;
    pub const kParse: i32 = 7;
    pub const kUnparse: i32 = 8;
    pub const kValueOffset: i32 = 9;
}

/// Returns an address of RTTI's typeid(T).
#[inline]
pub unsafe fn GenRuntimeTypeId() -> *const type_info { std::ptr::null::<type_info>() }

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
        &raw const *self as *mut Option<unsafe extern "C" fn(*mut string)>
    }
}

impl FlagHelpMsg {
    #[inline]
    pub unsafe fn new(help_msg: *const i8) -> Self { Self { literal: help_msg } }
}

pub type FlagHelpKind = u8;
pub mod flag_help_kind {
    pub const kLiteral: u8 = 0;
    pub const kGenFunc: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpArg {
    pub source: FlagHelpMsg,
    pub kind: FlagHelpKind,
}

/// These two HelpArg overloads allows us to select at compile time one of two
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
pub unsafe fn HelpArg<const N: usize>(value: *const FixedCharArray<N>) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefaultSrc {
    pub long_value: isize,
}

impl FlagDefaultSrc {
    #[inline(always)]
    pub unsafe fn bool_value(&self) -> *mut bool { &raw const *self as *mut bool }

    #[inline(always)]
    pub unsafe fn short_value(&self) -> *mut i16 { &raw const *self as *mut i16 }

    #[inline(always)]
    pub unsafe fn unsigned_short_value(&self) -> *mut u16 { &raw const *self as *mut u16 }

    #[inline(always)]
    pub unsafe fn int_value(&self) -> *mut i32 { &raw const *self as *mut i32 }

    #[inline(always)]
    pub unsafe fn unsigned_int_value(&self) -> *mut u32 { &raw const *self as *mut u32 }

    #[inline(always)]
    pub unsafe fn unsigned_long_value(&self) -> *mut usize { &raw const *self as *mut usize }

    #[inline(always)]
    pub unsafe fn long_long_value(&self) -> *mut i64 { &raw const *self as *mut i64 }

    #[inline(always)]
    pub unsafe fn unsigned_long_long_value(&self) -> *mut u64 { &raw const *self as *mut u64 }

    #[inline(always)]
    pub unsafe fn double_value(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn float_value(&self) -> *mut f32 { &raw const *self as *mut f32 }

    #[inline(always)]
    pub unsafe fn dynamic_value(&self) -> *mut *mut rt::c_void { &raw const *self as *mut *mut rt::c_void }

    #[inline(always)]
    pub unsafe fn gen_func(&self) -> *mut Option<unsafe extern "C" fn(*mut rt::c_void)> {
        &raw const *self as *mut Option<unsafe extern "C" fn(*mut rt::c_void)>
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
    pub unsafe fn new_bool(value: bool) -> Self {
        let mut this = Self { long_value: 0 };
        *this.bool_value() = value;
        this
    }

    #[inline]
    pub unsafe fn new_usize(value: usize) -> Self {
        let mut this = Self { long_value: 0 };
        *this.unsigned_long_value() = value;
        this
    }
}

pub type FlagDefaultKind = u8;
pub mod flag_default_kind {
    pub const kDynamicValue: u8 = 0;
    pub const kGenFunc: u8 = 1;
    /// for default values UP to one word in size
    pub const kOneWord: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefaultArg {
    pub source: FlagDefaultSrc,
    pub kind: FlagDefaultKind,
}

#[inline]
pub unsafe fn InitDefaultValue<T: Copy>(t: T) -> T { t }

#[inline]
pub unsafe fn InitDefaultValue_optional_string(
    ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    t: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
) {
    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(ret, t);
}

#[inline]
pub unsafe fn InitDefaultValue_string(ret: *mut string, t: *mut string) { string::__Cr_ctor_string_ref_c350e(ret, t); }

#[inline]
pub unsafe fn DefaultArg_bool_b9ee(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_bool(AbslFlagDefaultGenForcontinue_after_crash { value: false }.value),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_bool_3511(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_bool(AbslFlagDefaultGenForlist_fuzz_tests { value: false }.value),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_bool_63fa(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_bool(AbslFlagDefaultGenForprint_subprocess_log { value: false }.value),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_bool_4d2a(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_bool(
            AbslFlagDefaultGenForreproduce_findings_as_separate_tests { value: false }.value,
        ),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_bool_dc5d(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_bool(AbslFlagDefaultGenForunguided { value: false }.value),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_usize_14fb(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_usize(AbslFlagDefaultGenForreplay_crash_attempts { value: 1 }.value),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_usize_7997(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_usize(AbslFlagDefaultGenForrss_limit_mb { value: 0 }.value),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_usize_c629(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_usize(AbslFlagDefaultGenForstack_limit_kb { value: 128 }.value),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_Duration_a03c(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForfuzz_for::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_Duration_a4c7(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternal_override_total_time_limit::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_Duration_75c0(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForreplay_corpus_for::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_Duration_c972(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForsubprocess_cleanup_timeout::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_Duration_0b55(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenFortime_limit_per_input::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_TimeBudgetType_79d5(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenFortime_budget_type::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_bool_a38a(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForupdate_corpus_database::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_string_9931(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForexecution_id::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_string_6ea2(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternal_centipede_command::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_string_d29e(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternal_crashing_input_to_reproduce::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_string_9047(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternal_override_fuzz_test::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_usize_b621(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForjobs::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_string_86cd(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForcorpus_database::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_string_AbslFlagDefaultGenForfuzz(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForfuzz::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_string_98a1(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForreplay_corpus::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

pub type FlagValueStorageKind = u8;
pub mod flag_value_storage_kind {
    pub const kValueAndInitBit: u8 = 0;
    pub const kOneWordAtomic: u8 = 1;
    pub const kSequenceLocked: u8 = 2;
    pub const kHeapAllocated: u8 = 3;
}

/// This constexpr function returns the storage kind for the given flag value
/// type.
#[inline]
pub unsafe fn StorageKind<const N: u8>() -> FlagValueStorageKind { N }

/// This is a base class for the storage classes used by kOneWordAtomic and
/// kValueAndInitBit storage kinds. It literally just stores the one word value
/// as an atomic. By default, it is initialized to a magic value that is unlikely
/// a valid value for the flag value type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagOneWordValue {
    pub value: atomic_isize,
}

impl FlagOneWordValue {
    #[inline]
    pub unsafe fn Uninitialized() -> isize { -6076574518398440533 }

    #[inline]
    pub unsafe fn new() -> Self { Self { value: atomic_isize::__Cr_new_T_c444d(Self::Uninitialized()) } }

    #[inline]
    pub unsafe fn new_isize(v: isize) -> Self { Self { value: atomic_isize::__Cr_new_T_c444d(v) } }
}

/// This class represents a memory layout used by kValueAndInitBit storage kind.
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
///  - AllowsUnprotectedRead - combination of the two options above and indicates
///    that the value can now be read without a lock.
/// Further details of these options and their use is covered in the description
/// of the FlagValue<T, FlagValueStorageKind::kHeapAllocated> specialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskedPointer {
    pub ptr_: *mut rt::c_void,
}

impl MaskedPointer {
    #[inline]
    pub unsafe fn new(rhs: *mut rt::c_void) -> Self { Self { ptr_: rhs } }

    #[inline(always)]
    pub unsafe fn Ptr(self) -> *mut rt::c_void { (self.ptr_ as usize & Self::kPtrValueMask) as *mut rt::c_void }

    #[inline(always)]
    pub unsafe fn AllowsUnprotectedRead(self) -> bool {
        (self.ptr_ as usize & Self::kAllowsUnprotectedRead) == Self::kAllowsUnprotectedRead
    }

    /// Masks
    /// Indicates that the flag value either default or originated from command
    /// line.
    pub const kUnprotectedReadCandidate: usize = 1;

    /// Indicates that flag has been read.
    pub const kHasBeenRead: usize = 2;

    pub const kAllowsUnprotectedRead: usize = Self::kUnprotectedReadCandidate | Self::kHasBeenRead;

    pub const kPtrValueMask: usize = !Self::kAllowsUnprotectedRead;
}

/// This class implements a type erased storage of the heap allocated flag value.
/// It is used as a base class for the storage class for kHeapAllocated storage
/// kind. The initial_buffer is expected to have an alignment of at least
/// MaskedPointer::RequiredAlignment(), so that the bits used by the
/// MaskedPointer to store masks are set to 0. This guarantees that value starts
/// in an uninitialized state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagMaskedPointerValue {
    pub value: __Cr_atomic_d82f7<MaskedPointer, __atomic_base_MaskedPointer_0>,
}

impl FlagMaskedPointerValue {
    #[inline]
    pub unsafe fn new(initial_buffer: *mut rt::c_void) -> Self {
        Self {
            value: __Cr_atomic_d82f7::<MaskedPointer, __atomic_base_MaskedPointer_0>::__Cr_new_T_e4ee5(
                MaskedPointer::new(initial_buffer),
            ),
        }
    }
}

/// This specialization represents the storage of flag values types with the
/// kValueAndInitBit storage kind. It is based on the FlagOneWordValue class
/// and relies on memory layout in FlagValueAndInitBit<T> to indicate that the
/// value has been initialized or not.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct flags_internal_FlagValue_d8bf9<T> {
    pub base: FlagOneWordValue,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> flags_internal_FlagValue_d8bf9<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FlagOneWordValue::new_isize(0), _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn Get(this: *const Self, p1: *const SequenceLock, dst: *mut T) -> bool {
        let storage = __atomic_base_isize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).base.value.base.base,
            memory_order_acquire,
        );
        if storage == 0 {
            // This assert is to ensure that the initialization inside FlagImpl::Init
            // is able to set init member correctly.
            return false;
        }
        *dst = __Cr_bit_cast_T_34_6f73d::<isize, FlagValueAndInitBit<T>>(&raw const storage).value;
        true
    }
}

/// This specialization represents the storage of flag values types with the
/// kOneWordAtomic storage kind. It is based on the FlagOneWordValue class
/// and relies on the magic uninitialized state of default constructed instead of
/// FlagOneWordValue to indicate that the value has been initialized or not.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValue_usize_1 {
    pub base: FlagOneWordValue,
}

impl FlagValue_usize_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FlagOneWordValue::new() } }

    #[inline(always)]
    pub unsafe fn Get(this: *const Self, p1: *const SequenceLock, dst: *mut usize) -> bool {
        let one_word_val = __atomic_base_isize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).base.value.base.base,
            memory_order_acquire,
        );
        if one_word_val == FlagOneWordValue::Uninitialized() {
            return false;
        }
        *dst = rt::bit_cast(one_word_val);
        true
    }
}

/// This specialization represents the storage of flag values types with the
/// kSequenceLocked storage kind. This storage is used by trivially copyable
/// types with size greater than 8 bytes. This storage relies on uninitialized
/// state of the SequenceLock to indicate that the value has been initialized or
/// not. This storage also provides lock-free read access to the underlying
/// value once it is initialized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct flags_internal_FlagValue_62d6b<T> {
    pub value_words: [__Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>; 2],
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> flags_internal_FlagValue_62d6b<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            value_words: [rt::zeroed!(__Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>); 2],
            _of: std::marker::PhantomData,
        };
        rt::construct_array(
            &raw mut this.value_words as *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
            rt::len(&raw const this.value_words),
            |e_1| *e_1 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1(),
        );
        this
    }

    #[inline(always)]
    pub unsafe fn Get(this: *const Self, lock: *const SequenceLock, dst: *mut T) -> bool {
        SequenceLock::TryRead(
            lock,
            dst as *mut rt::c_void,
            &raw const (*this).value_words as *const __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
            size_of::<T>(),
        )
    }
}

/// This specialization represents the storage of flag values types with the
/// kHeapAllocated storage kind. This is a storage of last resort and is used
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
pub struct flags_internal_FlagValue_ded75<T, const N: usize> {
    pub base: FlagMaskedPointerValue,
    pub buffer: [i8; N],
    pub _of: std::marker::PhantomData<T>,
}

pub type FlagValue_optional_string_3 =
    flags_internal_FlagValue_ded75<__Cr_optional_695cf<string, __optional_move_base_string_0>, 32>;

impl<T: Copy, const N: usize> flags_internal_FlagValue_ded75<T, N> {
    /// We const initialize the value with unmasked pointer to the internal buffer,
    /// making sure it is not a candidate for unprotected read. This way we can
    /// ensure Init is done before any access to the flag value.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut FlagMaskedPointerValue) =
            FlagMaskedPointerValue::new(&raw mut (*this).buffer[0] as *mut rt::c_void);
        (*this).buffer = [0; N];
    }
}

impl FlagValue_optional_string_3 {
    #[inline(always)]
    pub unsafe fn Get_optional_string_ref(
        this: *const Self,
        p1: *const SequenceLock,
        dst: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    ) -> bool {
        let ptr_value = __atomic_base_MaskedPointer_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).base.value.base,
            memory_order_acquire,
        );
        if ptr_value.AllowsUnprotectedRead() {
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_430f6(
                dst,
                ptr_value.Ptr() as *const __Cr_optional_695cf<string, __optional_move_base_string_0>,
            );
            return true;
        }
        false
    }
}

impl flags_internal_FlagValue_ded75<string, 24> {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, p1: *const SequenceLock, dst: *mut string) -> bool {
        let ptr_value = __atomic_base_MaskedPointer_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).base.value.base,
            memory_order_acquire,
        );
        if ptr_value.AllowsUnprotectedRead() {
            string::__Cr_ctor_string_ref_366d5(dst, ptr_value.Ptr() as *const string);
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
    pub name_: *const i8,
    /// Flags type passed to ABSL_FLAG as first arg.
    pub type_name_: *const i8,
    /// The file name where ABSL_FLAG resides.
    pub filename_: *const i8,
    /// Type-specific operations vtable.
    pub op_:
        Option<unsafe extern "C" fn(FlagOp, *const rt::c_void, *mut rt::c_void, *mut rt::c_void) -> *mut rt::c_void>,
    /// Help message literal or function to generate it.
    pub help_: FlagHelpMsg,
    pub bits_48: u8,
    pub bits_49: u8,
    /// Unique tag for absl::call_once call to initialize this flag.
    pub init_control_: once_flag,
    /// Sequence lock / mutation counter.
    pub seq_lock_: SequenceLock,
    /// Optional flag's callback and absl::Mutex to guard the invocations.
    pub callback_: *mut FlagCallback,
    /// Either a pointer to the function generating the default value based on the
    /// value specified in ABSL_FLAG or pointer to the dynamically set default
    /// value via SetCommandLineOptionWithMode. def_kind_ is used to distinguish
    /// these two cases.
    pub default_value_: FlagDefaultSrc,
    /// This is reserved space for an absl::Mutex to guard flag data. It will be
    /// initialized in FlagImpl::Init via placement new.
    /// We can't use "absl::Mutex data_guard_", since this class is not literal.
    /// We do not want to use "absl::Mutex* data_guard_", since this would require
    /// heap allocation during initialization, which is both slows program startup
    /// and can fail. Using reserved space + placement new allows us to avoid both
    /// problems.
    pub data_guard_: [u8; size_of::<Mutex>()],
}

impl FlagImpl {
    /// Indicates if help message was supplied as literal or generator func.
    #[inline(always)]
    pub unsafe fn help_source_kind_(&self) -> u8 { rt::bits_get(&raw const self.bits_48, 0, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set_help_source_kind_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_48, 0, 1, value as u8) }

    /// Kind of storage this flag is using for the flag's value.
    #[inline(always)]
    pub unsafe fn value_storage_kind_(&self) -> u8 { rt::bits_get(&raw const self.bits_48, 1, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set_value_storage_kind_(&mut self, value: u8) {
        rt::bits_set(&raw mut self.bits_48, 1, 2, value as u8)
    }

    // Mutable flag's state (guarded by `data_guard_`).

    /// def_kind_ is not guard by DataGuard() since it is accessed in Init without
    /// locks.
    #[inline(always)]
    pub unsafe fn def_kind_(&self) -> u8 { rt::bits_get(&raw const self.bits_49, 0, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set_def_kind_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_49, 0, 2, value as u8) }

    /// Has this flag's value been modified?
    #[inline(always)]
    pub unsafe fn modified_(&self) -> bool { rt::bits_get(&raw const self.bits_49, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_modified_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_49, 2, 1, value as u8) }

    /// Has this flag been specified on command line.
    #[inline(always)]
    pub unsafe fn on_command_line_(&self) -> bool { rt::bits_get(&raw const self.bits_49, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_on_command_line_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_49, 3, 1, value as u8)
    }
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
            name_: name,
            type_name_: type_name,
            filename_: filename,
            op_: rt::c_callback(op),
            help_: help.source,
            bits_48: 0,
            bits_49: 0,
            init_control_: rt::room!(once_flag),
            seq_lock_: rt::room!(SequenceLock),
            callback_: std::ptr::null_mut::<FlagCallback>(),
            default_value_: rt::room!(FlagDefaultSrc),
            data_guard_: rt::room!([u8; 8]),
        };
        this.base.vptr = (FlagImpl_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        this.set_help_source_kind_(help.kind);
        this.set_value_storage_kind_(value_kind);
        this.set_def_kind_(default_arg.kind);
        this.init_control_ = once_flag::new();
        this.seq_lock_ = SequenceLock::new();
        this.callback_ = std::ptr::null_mut::<FlagCallback>();
        this.default_value_ = default_arg.source;
        this.data_guard_ = [0; size_of::<Mutex>()];
        this
    }

    #[inline]
    pub unsafe fn Read(this: *const Self, value: *mut bool) { *value = ReadOneBool(this); }

    #[inline]
    pub unsafe fn Read_usize_0(this: *const Self, value: *mut usize) {
        let v = ReadOneWord(this);
        (value as *mut isize).write_unaligned(v);
    }

    #[inline]
    pub unsafe fn Read_T<T: Copy>(this: *const Self, value: *mut T) {
        *value = __Cr_bit_cast_T_34_6f73d::<isize, FlagValueAndInitBit<T>>(&ReadOneWord(this)).value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag<T, U> {
    /// Flag's data
    /// The implementation depends on value_ field to be placed exactly after the
    /// impl_ field, so that impl_ can figure out the offset to the value and
    /// access it.
    pub impl_: FlagImpl,
    pub value_: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type Flag_Duration = Flag<Duration, flags_internal_FlagValue_62d6b<Duration>>;

pub type Flag_bool = Flag<bool, flags_internal_FlagValue_d8bf9<bool>>;

pub type Flag_TimeBudgetType = Flag<TimeBudgetType, flags_internal_FlagValue_d8bf9<TimeBudgetType>>;

pub type Flag_optional_bool =
    Flag<__Cr_optional_15d95<bool>, flags_internal_FlagValue_d8bf9<__Cr_optional_15d95<bool>>>;

pub type Flag_optional_string =
    Flag<__Cr_optional_695cf<string, __optional_move_base_string_0>, FlagValue_optional_string_3>;

pub type Flag_optional_usize =
    Flag<__Cr_optional_15d95<usize>, flags_internal_FlagValue_62d6b<__Cr_optional_15d95<usize>>>;

pub type Flag_string = Flag<string, flags_internal_FlagValue_ded75<string, 24>>;

impl Flag_Duration {
    #[inline]
    pub unsafe fn flags_internal_new_i8_ptr_i8_ptr_i8_ptr_FlagHelpArg_FlagDefaultArg_0eee3(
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
                Some(FlagOps_Duration),
                help,
                StorageKind::<{ flag_value_storage_kind::kSequenceLocked }>(),
                default_arg,
            ),
            value_: flags_internal_FlagValue_62d6b::<Duration>::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl Flag_bool {
    #[inline]
    pub unsafe fn flags_internal_new_i8_ptr_i8_ptr_i8_ptr_FlagHelpArg_FlagDefaultArg_83fb6(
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
                Some(FlagOps_bool),
                help,
                StorageKind::<{ flag_value_storage_kind::kValueAndInitBit }>(),
                default_arg,
            ),
            value_: flags_internal_FlagValue_d8bf9::<bool>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn flags_internal_Get_const_cb996(this: *const Self) -> bool {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_Get_U::<bool>::flags_internal_new_8a3a7();
        if !flags_internal_FlagValue_d8bf9::<bool>::Get(
            &raw const (*this).value_,
            &raw const (*this).impl_.seq_lock_,
            &raw mut u.value,
        ) {
            FlagImpl::Read(&raw const (*this).impl_, &raw mut u.value);
        }
        u.value
    }
}

impl Flag_TimeBudgetType {
    #[inline]
    pub unsafe fn flags_internal_new_i8_ptr_i8_ptr_i8_ptr_FlagHelpArg_FlagDefaultArg_ab7e7(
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
                Some(FlagOps_TimeBudgetType),
                help,
                StorageKind::<{ flag_value_storage_kind::kValueAndInitBit }>(),
                default_arg,
            ),
            value_: flags_internal_FlagValue_d8bf9::<TimeBudgetType>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn flags_internal_Get_const_fc0c4(this: *const Self) -> TimeBudgetType {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_Get_U::<TimeBudgetType>::flags_internal_new_b59f7();
        if !flags_internal_FlagValue_d8bf9::<TimeBudgetType>::Get(
            &raw const (*this).value_,
            &raw const (*this).impl_.seq_lock_,
            &raw mut u.value,
        ) {
            FlagImpl::Read_T::<TimeBudgetType>(&raw const (*this).impl_, &raw mut u.value);
        }
        u.value
    }
}

impl Flag_optional_bool {
    #[inline]
    pub unsafe fn flags_internal_new_i8_ptr_i8_ptr_i8_ptr_FlagHelpArg_FlagDefaultArg_e60b6(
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
                Some(FlagOps_optional_bool),
                help,
                StorageKind::<{ flag_value_storage_kind::kValueAndInitBit }>(),
                default_arg,
            ),
            value_: flags_internal_FlagValue_d8bf9::<__Cr_optional_15d95<bool>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn flags_internal_Get_const_673b0(this: *const Self) -> __Cr_optional_15d95<bool> {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_Get_U::<__Cr_optional_15d95<bool>>::flags_internal_new_b6151();
        if !flags_internal_FlagValue_d8bf9::<__Cr_optional_15d95<bool>>::Get(
            &raw const (*this).value_,
            &raw const (*this).impl_.seq_lock_,
            &raw mut u.value,
        ) {
            FlagImpl::Read_T::<__Cr_optional_15d95<bool>>(&raw const (*this).impl_, &raw mut u.value);
        }
        u.value
    }
}

impl Flag_optional_string {
    #[inline]
    pub unsafe fn flags_internal_ctor_i8_ptr_i8_ptr_i8_ptr_FlagHelpArg_FlagDefaultArg_b2a3e(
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
            Some(FlagOps_optional_string),
            help,
            StorageKind::<{ flag_value_storage_kind::kHeapAllocated }>(),
            default_arg,
        );
        FlagValue_optional_string_3::ctor(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn flags_internal_Get_const_d58e5(
        ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        this: *const Self,
    ) {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_optional_string_Get_U::flags_internal_new_b6151();
        let _u = rt::guard(&raw mut u);
        if !FlagValue_optional_string_3::Get_optional_string_ref(
            &raw const (*this).value_,
            &raw const (*this).impl_.seq_lock_,
            &raw mut u.value,
        ) {
            Read(&raw const (*this).impl_, &raw mut u.value as *mut rt::c_void);
        }
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
            ret,
            &raw mut u.value,
        );
    }
}

impl Flag_optional_usize {
    #[inline]
    pub unsafe fn flags_internal_new_i8_ptr_i8_ptr_i8_ptr_FlagHelpArg_FlagDefaultArg_0ad9a(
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
                Some(FlagOps_optional_usize),
                help,
                StorageKind::<{ flag_value_storage_kind::kSequenceLocked }>(),
                default_arg,
            ),
            value_: flags_internal_FlagValue_62d6b::<__Cr_optional_15d95<usize>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    /// CommandLineFlag interface
    #[inline]
    pub unsafe fn Name(this: *const Self) -> basic_string_view<i8, char_traits_i8> { Name(&raw const (*this).impl_) }
}

impl Flag_string {
    #[inline]
    pub unsafe fn flags_internal_ctor_i8_ptr_i8_ptr_i8_ptr_FlagHelpArg_FlagDefaultArg_d6fbd(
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
            Some(FlagOps_string),
            help,
            StorageKind::<{ flag_value_storage_kind::kHeapAllocated }>(),
            default_arg,
        );
        flags_internal_FlagValue_ded75::<string, 24>::ctor(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn flags_internal_Get_const_927b5(ret: *mut string, this: *const Self) {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_Get_U::<string>::flags_internal_new_b6151();
        let _u = rt::guard(&raw mut u);
        if !flags_internal_FlagValue_ded75::<string, 24>::Get(
            &raw const (*this).value_,
            &raw const (*this).impl_.seq_lock_,
            &raw mut u.value,
        ) {
            Read(&raw const (*this).impl_, &raw mut u.value as *mut rt::c_void);
        }
        string::__Cr_ctor_string_ref_c350e(ret, &raw mut u.value);
    }
}

impl Flag<usize, FlagValue_usize_1> {
    #[inline]
    pub unsafe fn flags_internal_new_i8_ptr_i8_ptr_i8_ptr_FlagHelpArg_FlagDefaultArg_04882(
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
                Some(FlagOps_usize),
                help,
                StorageKind::<{ flag_value_storage_kind::kOneWordAtomic }>(),
                default_arg,
            ),
            value_: FlagValue_usize_1::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn flags_internal_Get_const_f5b21(this: *const Self) -> usize {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_Get_U::<usize>::flags_internal_new_96d5d();
        if !FlagValue_usize_1::Get(&raw const (*this).value_, &raw const (*this).impl_.seq_lock_, &raw mut u.value) {
            FlagImpl::Read_usize_0(&raw const (*this).impl_, &raw mut u.value);
        }
        u.value
    }
}

impl<T: Copy> Flag<T, flags_internal_FlagValue_62d6b<T>> {
    #[inline(always)]
    pub unsafe fn flags_internal_Get_const_6beeb(this: *const Self) -> T {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_Get_U::<T>::flags_internal_new_b6151();
        if !flags_internal_FlagValue_62d6b::<T>::Get(
            &raw const (*this).value_,
            &raw const (*this).impl_.seq_lock_,
            &raw mut u.value,
        ) {
            Read(&raw const (*this).impl_, &raw mut u.value as *mut rt::c_void);
        }
        u.value
    }
}

/// See implementation notes in CommandLineFlag::Get().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_Get_U<T> {
    pub value: T,
}

pub type Flag_optional_string_Get_U = Flag_Get_U<__Cr_optional_695cf<string, __optional_move_base_string_0>>;

impl rt::Destroy for Flag_Get_U<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Flag_Get_U<string>) { Flag_Get_U::<string>::flags_internal_dtor_e2b89(this) }
}

impl rt::Destroy for Flag_optional_string_Get_U {
    #[inline(always)]
    unsafe fn destroy(this: *mut Flag_optional_string_Get_U) {
        Flag_optional_string_Get_U::flags_internal_dtor_7fcb3(this)
    }
}

impl<T: Copy> Flag_Get_U<T> {
    #[inline]
    pub unsafe fn flags_internal_new_b6151() -> Self { Self { value: rt::room::<T>() } }
}

impl Flag_Get_U<bool> {
    #[inline]
    pub unsafe fn flags_internal_new_8a3a7() -> Self { Self { value: false } }
}

impl Flag_Get_U<TimeBudgetType> {
    #[inline]
    pub unsafe fn flags_internal_new_b59f7() -> Self { Self { value: 0 } }
}

impl Flag_Get_U<usize> {
    #[inline]
    pub unsafe fn flags_internal_new_96d5d() -> Self { Self { value: 0 } }
}

impl Flag_optional_string_Get_U {
    #[inline]
    pub unsafe fn flags_internal_dtor_7fcb3(this: *mut Self) {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(&raw mut (*this).value);
    }
}

impl Flag_Get_U<string> {
    #[inline]
    pub unsafe fn flags_internal_dtor_e2b89(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).value); }
}

//
// Trampoline for friend access

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagImplPeer {
    pub _empty: u8,
}

impl FlagImplPeer {
    #[inline(always)]
    pub unsafe fn InvokeGet<T: Copy>(flag: *const Flag<T, flags_internal_FlagValue_62d6b<T>>) -> T {
        Flag::<T, flags_internal_FlagValue_62d6b<T>>::flags_internal_Get_const_6beeb(flag)
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_bool_Flag_bool(flag: *const Flag_bool) -> bool {
        Flag_bool::flags_internal_Get_const_cb996(flag)
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_TimeBudgetType_23db(flag: *const Flag_TimeBudgetType) -> TimeBudgetType {
        Flag_TimeBudgetType::flags_internal_Get_const_fc0c4(flag)
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_optional_bool_Flag_optional_bool(
        flag: *const Flag_optional_bool,
    ) -> __Cr_optional_15d95<bool> {
        Flag_optional_bool::flags_internal_Get_const_673b0(flag)
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_optional_string_6f18(
        ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        flag: *const Flag_optional_string,
    ) {
        Flag_optional_string::flags_internal_Get_const_d58e5(ret, flag);
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_string_Flag_string(ret: *mut string, flag: *const Flag_string) {
        Flag_string::flags_internal_Get_const_927b5(ret, flag);
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_usize_Flag_usize(flag: *const Flag<usize, FlagValue_usize_1>) -> usize {
        Flag::<usize, FlagValue_usize_1>::flags_internal_Get_const_f5b21(flag)
    }
}

/// Forward declaration for Flag value specific operations.
///
/// Implementation of Flag value specific operations routine.
pub unsafe fn FlagOps_Duration(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_0b67f);
            return allocator_traits::<__Cr_allocator_AlignedSpace_0b67f>::__Cr_allocate_T_usize_1ae15(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut Duration;
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_0b67f);
            allocator_traits::<__Cr_allocator_AlignedSpace_0b67f>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut alloc_,
                p as *mut flags_internal_FlagOps_AlignedSpace_897_7221b<Duration, 12>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            *(v2 as *mut Duration) = *(v1 as *const Duration);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut Duration, *(v1 as *const Duration));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<Duration>() as *mut rt::c_void,
        flag_op::kFastTypeId => {
            return __Cr_bit_cast_T_34_6f73d::<FastTypeIdType, *mut rt::c_void>(&FastTypeId_Duration());
        }
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut Duration);
            if !ParseFlag_Duration(
                *(v1 as *const basic_string_view<i8, char_traits_i8>),
                &raw mut temp,
                v3 as *mut string,
            ) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut Duration) = temp;
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_Duration(t_2.p(), *(v1 as *const Duration));
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<flags_internal_FlagValue_62d6b<Duration>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_bool(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_a841a);
            return allocator_traits::<__Cr_allocator_AlignedSpace_a841a>::__Cr_allocate_T_usize_1ae15(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut bool;
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_a841a);
            allocator_traits::<__Cr_allocator_AlignedSpace_a841a>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut alloc_,
                p as *mut flags_internal_FlagOps_AlignedSpace_897_7221b<bool, 1>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            *(v2 as *mut bool) = *(v1 as *const bool);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut bool, *(v1 as *const bool));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<bool>() as *mut rt::c_void,
        flag_op::kFastTypeId => return __Cr_bit_cast_T_34_6f73d::<FastTypeIdType, *mut rt::c_void>(&FastTypeId_bool()),
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut bool);
            if !ParseFlag_bool(*(v1 as *const basic_string_view<i8, char_traits_i8>), &raw mut temp, v3 as *mut string)
            {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut bool) = temp;
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_bool(t_2.p(), *(v1 as *const bool));
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<flags_internal_FlagValue_d8bf9<bool>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_TimeBudgetType(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_0f074);
            return allocator_traits::<__Cr_allocator_AlignedSpace_0f074>::__Cr_allocate_T_usize_1ae15(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut TimeBudgetType;
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_0f074);
            allocator_traits::<__Cr_allocator_AlignedSpace_0f074>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut alloc_,
                p as *mut flags_internal_FlagOps_AlignedSpace_897_7221b<TimeBudgetType, 4>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            *(v2 as *mut TimeBudgetType) = *(v1 as *const TimeBudgetType);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut TimeBudgetType, *(v1 as *const TimeBudgetType));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<TimeBudgetType>() as *mut rt::c_void,
        flag_op::kFastTypeId => {
            return __Cr_bit_cast_T_34_6f73d::<FastTypeIdType, *mut rt::c_void>(&FastTypeId_TimeBudgetType());
        }
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut TimeBudgetType);
            if !ParseFlag_TimeBudgetType(
                *(v1 as *const basic_string_view<i8, char_traits_i8>),
                &raw mut temp,
                v3 as *mut string,
            ) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut TimeBudgetType) = temp;
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_TimeBudgetType(t_2.p(), *(v1 as *const TimeBudgetType));
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<flags_internal_FlagValue_d8bf9<TimeBudgetType>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_optional_bool(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(allocator<FlagOps_optional_bool_AlignedSpace>);
            return allocator_traits::<allocator<FlagOps_optional_bool_AlignedSpace>>::__Cr_allocate_T_usize_1ae15(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut __Cr_optional_15d95<bool>;
            let mut alloc_ = rt::room!(allocator<FlagOps_optional_bool_AlignedSpace>);
            allocator_traits::<allocator<FlagOps_optional_bool_AlignedSpace>>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut alloc_,
                p as *mut FlagOps_optional_bool_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            *(v2 as *mut __Cr_optional_15d95<bool>) = *(v1 as *const __Cr_optional_15d95<bool>);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut __Cr_optional_15d95<bool>, *(v1 as *const __Cr_optional_15d95<bool>));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<__Cr_optional_15d95<bool>>() as *mut rt::c_void,
        flag_op::kFastTypeId => {
            return __Cr_bit_cast_T_34_6f73d::<FastTypeIdType, *mut rt::c_void>(&FastTypeId_optional_bool());
        }
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut __Cr_optional_15d95<bool>);
            if !ParseFlag_optional_bool(
                *(v1 as *const basic_string_view<i8, char_traits_i8>),
                &raw mut temp,
                v3 as *mut string,
            ) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut __Cr_optional_15d95<bool>) = temp;
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_optional_bool(t_2.p(), v1 as *const __Cr_optional_15d95<bool>);
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<flags_internal_FlagValue_d8bf9<__Cr_optional_15d95<bool>>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_optional_string(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(allocator<FlagOps_optional_string_AlignedSpace>);
            return allocator_traits::<allocator<FlagOps_optional_string_AlignedSpace>>::__Cr_allocate_T_usize_1ae15(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut __Cr_optional_695cf<string, __optional_move_base_string_0>;
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(p);
            let mut alloc_ = rt::room!(allocator<FlagOps_optional_string_AlignedSpace>);
            allocator_traits::<allocator<FlagOps_optional_string_AlignedSpace>>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut alloc_,
                p as *mut FlagOps_optional_string_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_optional_string_ref_d1428(
                v2 as *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
                v1 as *const __Cr_optional_695cf<string, __optional_move_base_string_0>,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_430f6(
                v2 as *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
                v1 as *const __Cr_optional_695cf<string, __optional_move_base_string_0>,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => {
            return size_of::<__Cr_optional_695cf<string, __optional_move_base_string_0>>() as *mut rt::c_void;
        }
        flag_op::kFastTypeId => {
            return __Cr_bit_cast_T_34_6f73d::<FastTypeIdType, *mut rt::c_void>(&FastTypeId_optional_string());
        }
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            rt::local!(temp, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_430f6(
                temp,
                v2 as *const __Cr_optional_695cf<string, __optional_move_base_string_0>,
            );
            let _temp = rt::guard(temp);
            if !ParseFlag_optional_string(
                *(v1 as *const basic_string_view<i8, char_traits_i8>),
                temp,
                v3 as *mut string,
            ) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_optional_string_ref_da719(
                v2 as *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
                temp,
            );
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_optional_string(
                    t_2.p(),
                    v1 as *const __Cr_optional_695cf<string, __optional_move_base_string_0>,
                );
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue_optional_string_3>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_optional_usize(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(allocator<FlagOps_optional_usize_AlignedSpace>);
            return allocator_traits::<allocator<FlagOps_optional_usize_AlignedSpace>>::__Cr_allocate_T_usize_1ae15(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut __Cr_optional_15d95<usize>;
            let mut alloc_ = rt::room!(allocator<FlagOps_optional_usize_AlignedSpace>);
            allocator_traits::<allocator<FlagOps_optional_usize_AlignedSpace>>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut alloc_,
                p as *mut FlagOps_optional_usize_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            __Cr_optional_15d95::<usize>::__Cr_op_assign_T_def2d(
                v2 as *mut __Cr_optional_15d95<usize>,
                v1 as *const __Cr_optional_15d95<usize>,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut __Cr_optional_15d95<usize>, *(v1 as *const __Cr_optional_15d95<usize>));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<__Cr_optional_15d95<usize>>() as *mut rt::c_void,
        flag_op::kFastTypeId => {
            return __Cr_bit_cast_T_34_6f73d::<FastTypeIdType, *mut rt::c_void>(&FastTypeId_optional_usize());
        }
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut __Cr_optional_15d95<usize>);
            if !ParseFlag_optional_usize(
                *(v1 as *const basic_string_view<i8, char_traits_i8>),
                &raw mut temp,
                v3 as *mut string,
            ) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            __Cr_optional_15d95::<usize>::__Cr_op_assign_T_23e35(v2 as *mut __Cr_optional_15d95<usize>, &raw mut temp);
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_optional_usize(t_2.p(), v1 as *const __Cr_optional_15d95<usize>);
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<flags_internal_FlagValue_62d6b<__Cr_optional_15d95<usize>>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_string(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_3cb66);
            return allocator_traits::<__Cr_allocator_AlignedSpace_3cb66>::__Cr_allocate_T_usize_1ae15(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut string;
            string::__Cr_dtor_8796b(p);
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_3cb66);
            allocator_traits::<__Cr_allocator_AlignedSpace_3cb66>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut alloc_,
                p as *mut flags_internal_FlagOps_AlignedSpace_897_8158b<string, 24>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            string::__Cr_op_assign_string_ref_d0e05(v2 as *mut string, v1 as *const string);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            string::__Cr_ctor_string_ref_366d5(v2 as *mut string, v1 as *const string);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<string>() as *mut rt::c_void,
        flag_op::kFastTypeId => {
            return __Cr_bit_cast_T_34_6f73d::<FastTypeIdType, *mut rt::c_void>(&FastTypeId_string());
        }
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            rt::local!(temp, string);
            string::__Cr_ctor_string_ref_366d5(temp, v2 as *const string);
            let _temp = rt::guard(temp);
            if !ParseFlag_string(*(v1 as *const basic_string_view<i8, char_traits_i8>), temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, temp);
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_string(t_2.p(), v1 as *const string);
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<flags_internal_FlagValue_ded75<string, 24>>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_usize(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_f7226);
            return allocator_traits::<__Cr_allocator_AlignedSpace_f7226>::__Cr_allocate_T_usize_1ae15(
                &raw mut alloc_,
                1,
            ) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut usize;
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_f7226);
            allocator_traits::<__Cr_allocator_AlignedSpace_f7226>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut alloc_,
                p as *mut flags_internal_FlagOps_AlignedSpace_897_8158b<usize, 8>,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            *(v2 as *mut usize) = *(v1 as *const usize);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut usize, *(v1 as *const usize));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<usize>() as *mut rt::c_void,
        flag_op::kFastTypeId => return __Cr_bit_cast_T_34_6f73d::<FastTypeIdType, *mut rt::c_void>(&FastTypeId_usize()),
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut usize);
            if !ParseFlag_usize(*(v1 as *const basic_string_view<i8, char_traits_i8>), &raw mut temp, v3 as *mut string)
            {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut usize) = temp;
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_usize(t_2.p(), *(v1 as *const usize));
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live());
            }
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue_usize_1>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct flags_internal_FlagOps_AlignedSpace_897_7221b<T, const N: usize> {
    pub buf: [u8; N],
    pub _of: std::marker::PhantomData<T>,
}

pub type FlagOps_optional_bool_AlignedSpace =
    flags_internal_FlagOps_AlignedSpace_897_7221b<__Cr_optional_15d95<bool>, 2>;

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct flags_internal_FlagOps_AlignedSpace_897_8158b<T, const N: usize> {
    pub buf: [u8; N],
    pub _of: std::marker::PhantomData<T>,
}

pub type FlagOps_optional_usize_AlignedSpace =
    flags_internal_FlagOps_AlignedSpace_897_8158b<__Cr_optional_15d95<usize>, 16>;

pub type FlagOps_optional_string_AlignedSpace =
    flags_internal_FlagOps_AlignedSpace_897_8158b<__Cr_optional_695cf<string, __optional_move_base_string_0>, 32>;

///
/// This class facilitates Flag object registration and tail expression-based
/// flag definition, for example:
/// ABSL_FLAG(int, foo, 42, "Foo help").OnUpdate(NotifyFooWatcher);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrarEmpty {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrar<T, U> {
    /// Flag being registered (not owned).
    pub flag_: *mut Flag<T, U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type FlagRegistrar_Duration_1 = FlagRegistrar<Duration, flags_internal_FlagValue_62d6b<Duration>>;

pub type FlagRegistrar_bool_1 = FlagRegistrar<bool, flags_internal_FlagValue_d8bf9<bool>>;

pub type FlagRegistrar_TimeBudgetType_1 = FlagRegistrar<TimeBudgetType, flags_internal_FlagValue_d8bf9<TimeBudgetType>>;

pub type FlagRegistrar_optional_bool_1 =
    FlagRegistrar<__Cr_optional_15d95<bool>, flags_internal_FlagValue_d8bf9<__Cr_optional_15d95<bool>>>;

pub type FlagRegistrar_optional_string_1 =
    FlagRegistrar<__Cr_optional_695cf<string, __optional_move_base_string_0>, FlagValue_optional_string_3>;

pub type FlagRegistrar_optional_usize_1 =
    FlagRegistrar<__Cr_optional_15d95<usize>, flags_internal_FlagValue_62d6b<__Cr_optional_15d95<usize>>>;

pub type FlagRegistrar_string_1 = FlagRegistrar<string, flags_internal_FlagValue_ded75<string, 24>>;

impl<T: Copy, U: Copy> FlagRegistrar<T, U> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut Flag<T, U>, filename: *const i8) {
        (*this).flag_ = flag;
        RegisterCommandLineFlag(&raw mut (*(*this).flag_).impl_.base, filename);
    }

    #[inline]
    pub unsafe fn OnUpdate(this: *mut Self, cb: Option<unsafe fn()>) -> Self {
        SetCallback(&raw mut (*(*this).flag_).impl_, rt::c_callback(cb));
        *this
    }

    /// Makes the registrar die gracefully as an empty struct on a line where
    /// registration happens. Registrar objects are intended to live only as
    /// temporary.
    /// NOLINT
    #[inline]
    pub unsafe fn to_FlagRegistrarEmpty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}
