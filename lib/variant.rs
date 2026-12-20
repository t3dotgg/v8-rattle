// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__variant/monostate.h, third_party/libc++/src/include/variant

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::AssignMove;
use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::mutators::explore::Call;
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_persistent_handle;
use crate::include::v8_local_handle::Local;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::functional::{EqualToVoid, not_equal_to};
use crate::lib::fwd::VARIANT_NPOS;
use crate::lib::list::{ListI8TupleAllocator, list};
use crate::lib::memory::{
    UniquePtrDuration, UniquePtrInstant, UniquePtrParsedDate, UniquePtrParsedDateTime, UniquePtrParsedZonedDateTime,
    UniquePtrPlainDate, UniquePtrPlainDateTime, UniquePtrPlainMonthDay, UniquePtrPlainTime, UniquePtrPlainYearMonth,
    UniquePtrProvider, UniquePtrZonedDateTime, __construct_at_in_place_index_t_union, __construct_at_ptr_ptr_3,
    allocator,
};
use crate::lib::string::basic_string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err,
Ok};
use crate::lib::tuple::{TupleElementOfImplCorpusTypeU8U8, tuple, tuple_2};
use crate::lib::type_traits::{Invoke_15, Invoke_8, __invoke, __invoke_13, __invoke_17, __invoke_destroy_closure_2};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t, pair};
use crate::lib::vector::{VectorU16Allocator, VectorWasmType, vector};
use crate::src::base::{container_utils, iterator};
use crate::src::codegen::external_reference::Eq;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::js_operator;
use crate::src::compiler::js_operator::PrintEmbeddedHintParameterClosure;
use crate::src::compiler::turboshaft::index::{FloatWithBits, OpIndex, UntaggedUnionWord32, V, WordWithBits};
use crate::src::compiler::turboshaft::operation_matcher::{OptionMatchWildcard, ValueMatchWildcard, ValueMatchWildcardWord};
use crate::src::compiler::turboshaft::operations::{ChangeOpAssumption, ChangeOpKind, WordBinopOpKind};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::copies::lib::type_traits::__invoke_print_embedded_hint_parameter_closure;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::PageIteratorImpl;
use crate::src::logging::counters::{HistogramUpdate, StatsCounterUpdate, TimedHistogramUpdate};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::wasm::value_type::{GenericKind, ValueKind};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "testing")]
use crate::lib::memory::__construct_at_in_place_index_t_union_2;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "unittests")]
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI8VariantTupleAllocator, ListString,
    ListVariant,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::__construct_at_in_place_index_t_union_3;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::{VectorASTNodeAllocator, VectorIRObject, VectorRegexpDFAEdgeAllocator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::utility::IN_PLACE_INDEX;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{
    BaseMonostateUsize, CtorGenericConstructClosureElementOfImplCorpusType,
    CtorGenericConstructClosureTupleListTupleVariantTupleListTuple, ImplMonostateUsize, TraitsMonostateUsize,
    UnionCopyableAny0CopyableAny, UnionElementOfImplCorpusTypeTupleVariantTupleListTuple, UnionMonostateUsize,
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple, VariantRefType, VariantUsize,
    visit_binary_output_visitor, visit_output_visitor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FunctionType, NumType, RefType, StructType, ValType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{BinaryOutputVisitor, IRObject, OutputVisitor};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::{ExitCodeT, SignalT};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct monostate {
    pub _empty: u8,
}

#[inline]
pub unsafe fn eq(p1: monostate, p2: monostate) -> bool { true }

impl Eq for monostate {
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: Self) -> bool { eq(p1, p2) }
}

/// Light N-dimensional array of function pointers. Used in place of std::array to avoid
/// adding a dependency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __farray<_Tp, const SIZE: usize> {
    pub __buf: [_Tp; SIZE],
}

pub type Farray2 = __farray<
    Option<
        unsafe fn(
            *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
            *const BaseI32Available,
            *const BaseI32Available,
        ) -> bool,
    >,
    2,
>;

pub type Farray3 = __farray<
    Option<
        unsafe fn(
            *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
            *const BaseMonostateCompareOperationHint,
            *const BaseMonostateCompareOperationHint,
        ) -> bool,
    >,
    3,
>;

pub type Farray2_2 = __farray<
    Option<
        unsafe fn(
            *mut __value_visitor<__convert_to_bool<not_equal_to>>,
            *const BaseI32Available,
            *const BaseI32Available,
        ) -> bool,
    >,
    2,
>;

#[cfg(feature = "unittests")]
pub type Farray4 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsCopyableAnyCopyableAny>, *mut BaseCopyableAnyCopyableAny)>, 4>;

#[cfg(feature = "unittests")]
pub type Farray3_2 = __farray<
    Option<
        unsafe fn(*mut DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>, *mut BaseCopyableAnyCopyableAnyListTuple),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type Farray4_2 = __farray<
    Option<unsafe fn(*mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>, *mut BaseElementOfImplCorpusTypeI8U8)>,
    4,
>;

#[cfg(feature = "unittests")]
pub type Farray4_3 = __farray<
    Option<unsafe fn(*mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>, *mut BaseElementOfImplCorpusTypeI8U16)>,
    4,
>;

pub type Farray2_3 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsI32String>, *mut BaseI32Available)>, 2>;

#[cfg(feature = "unittests")]
pub type Farray3_3 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsMonostateRegexpDFAEdge>, *mut BaseMonostateRegexpDFAEdge)>, 3>;

#[cfg(feature = "unittests")]
pub type Farray5 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsMonostateUsize>, *mut BaseMonostateUsize)>, 5>;

#[cfg(feature = "unittests")]
pub type Farray3_4 = __farray<
    Option<
        unsafe fn(
            *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
            *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type Farray2_4 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsTuple>, *mut BaseTuple)>, 2>;

pub type Farray2_5 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsString>, *mut BaseString)>, 2>;

pub type Farray2_6 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsDuration>, *mut BaseDuration)>, 2>;

pub type Farray2_7 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsInstant>, *mut BaseInstant)>, 2>;

pub type Farray2_8 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsParsedDate>, *mut BaseParsedDate)>, 2>;

pub type Farray2_9 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsParsedDateTime>, *mut BaseParsedDateTime)>, 2>;

pub type Farray2_10 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsParsedZonedDateTime>, *mut BaseParsedZonedDateTime)>, 2>;

pub type Farray2_11 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsPlainDate>, *mut BasePlainDate)>, 2>;

pub type Farray2_12 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsPlainDateTime>, *mut BasePlainDateTime)>, 2>;

pub type Farray2_13 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsPlainMonthDay>, *mut BasePlainMonthDay)>, 2>;

pub type Farray2_14 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsPlainTime>, *mut BasePlainTime)>, 2>;

pub type Farray2_15 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsPlainYearMonth>, *mut BasePlainYearMonth)>, 2>;

pub type Farray2_16 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsProvider>, *mut BaseProvider)>, 2>;

pub type Farray2_17 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsZonedDateTime>, *mut BaseZonedDateTime)>, 2>;

pub type Farray2_18 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsOwnedRelativeTo>, *mut BaseOwnedRelativeTo)>, 2>;

#[cfg(feature = "unittests")]
pub type Farray3_5 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsFunctionType>, *mut BaseFunctionType)>, 3>;

#[cfg(feature = "unittests")]
pub type Farray4_4 = __farray<
    Option<
        unsafe fn(
            *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
            *const BaseCopyableAnyCopyableAny,
        ),
    >,
    4,
>;

#[cfg(feature = "unittests")]
pub type Farray3_6 = __farray<
    Option<unsafe fn(*mut CtorGenericConstructClosureCopyableAnyList, *const BaseCopyableAnyCopyableAnyListTuple)>,
    3,
>;

#[cfg(feature = "unittests")]
pub type Farray4_5 =
    __farray<Option<unsafe fn(*mut CtorGenericConstructClosureU8, *const BaseElementOfImplCorpusTypeI8U8)>, 4>;

#[cfg(feature = "unittests")]
pub type Farray4_6 =
    __farray<Option<unsafe fn(*mut CtorGenericConstructClosureU16, *const BaseElementOfImplCorpusTypeI8U16)>, 4>;

#[cfg(feature = "unittests")]
pub type Farray3_7 =
    __farray<Option<unsafe fn(*mut CtorGenericConstructClosureRegexpDFAEdge, *const BaseMonostateRegexpDFAEdge)>, 3>;

#[cfg(feature = "unittests")]
pub type Farray5_2 = __farray<Option<unsafe fn(*mut CtorGenericConstructClosureString, *const BaseMonostateUsize)>, 5>;

#[cfg(feature = "unittests")]
pub type Farray3_8 = __farray<
    Option<
        unsafe fn(
            *mut CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList,
            *const BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type Farray2_19 =
    __farray<Option<unsafe fn(*mut CtorGenericConstructClosureElementOfImplCorpusType, *const BaseTuple)>, 2>;

#[cfg(feature = "unittests")]
pub type Farray3_9 =
    __farray<Option<unsafe fn(*mut CtorGenericConstructClosureFunctionType, *const BaseFunctionType)>, 3>;

#[cfg(feature = "unittests")]
pub type Farray4_7 = __farray<
    Option<
        unsafe fn(
            *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
            *mut BaseCopyableAnyCopyableAny,
        ),
    >,
    4,
>;

#[cfg(feature = "unittests")]
pub type Farray3_10 = __farray<
    Option<unsafe fn(*mut CtorGenericConstructClosureCopyableAnyListTuple, *mut BaseCopyableAnyCopyableAnyListTuple)>,
    3,
>;

#[cfg(feature = "unittests")]
pub type Farray4_8 =
    __farray<Option<unsafe fn(*mut CtorGenericConstructClosureI8U8, *mut BaseElementOfImplCorpusTypeI8U8)>, 4>;

#[cfg(feature = "unittests")]
pub type Farray4_9 =
    __farray<Option<unsafe fn(*mut CtorGenericConstructClosureI8U16, *mut BaseElementOfImplCorpusTypeI8U16)>, 4>;

#[cfg(feature = "unittests")]
pub type Farray3_11 = __farray<
    Option<unsafe fn(*mut CtorGenericConstructClosureRegexpDFAEdgeVector, *mut BaseMonostateRegexpDFAEdge)>,
    3,
>;

#[cfg(feature = "unittests")]
pub type Farray5_3 = __farray<Option<unsafe fn(*mut CtorGenericConstructClosureUsize, *mut BaseMonostateUsize)>, 5>;

#[cfg(feature = "unittests")]
pub type Farray3_12 = __farray<
    Option<
        unsafe fn(
            *mut CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
            *mut BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type Farray2_20 =
    __farray<Option<unsafe fn(*mut CtorGenericConstructClosureTupleListTupleVariantTupleListTuple, *mut BaseTuple)>, 2>;

#[cfg(feature = "unittests")]
pub type Farray3_13 = __farray<Option<unsafe fn(*mut CtorGenericConstructClosureStructType, *mut BaseFunctionType)>, 3>;

#[cfg(feature = "unittests")]
pub type Farray3_14 = __farray<
    Option<
        unsafe fn(
            *mut AssignmentGenericAssignClosureMonostateTraitsCopyAssignment,
            *mut BaseMonostateRegexpDFAEdge,
            *const BaseMonostateRegexpDFAEdge,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type Farray3_15 = __farray<
    Option<
        unsafe fn(
            *mut AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
            *mut BaseMonostateRegexpDFAEdge,
            *mut BaseMonostateRegexpDFAEdge,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type Farray3_16 = __farray<
    Option<unsafe fn(*mut AssignmentGenericAssignClosureFunctionType, *mut BaseFunctionType, *mut BaseFunctionType)>,
    3,
>;

impl<T: Copy, const SIZE: usize> __farray<Option<T>, SIZE> {
    #[inline]
    pub unsafe fn index(this: *const Self, __n: usize) -> *const Option<T> {
        (&raw const (*this).__buf as *const Option<T>).add(__n)
    }
}

#[inline]
pub unsafe fn __throw_bad_variant_access(__msg: *const i8) -> ! {
    __libcpp_verbose_abort(c"bad_variant_access was thrown in -fno-exceptions mode: %s".as_ptr(), __msg)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __valueless_t {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_3<_Types0, _Types1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits<_Types0, _Types1, _Types2, _Types3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2, _Types3)>,
}

#[cfg(feature = "unittests")]
pub type TraitsCopyableAnyCopyableAny = __traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_2<_Types0, _Types1, _Types2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type TraitsCopyableAnyCopyableAnyListTuple = __traits_2<CopyableAny, tuple<ListCopyableAny>, tuple<ListString>>;

pub type TraitsElementOfImplCorpusType =
    __traits_2<ElementOfImplCorpusType, ElementOfImplCorpusType, TupleElementOfImplCorpusTypeU8U8>;

#[cfg(feature = "unittests")]
pub type TraitsElementOfImplCorpusTypeU8 =
    __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, VectorWasmType>;

#[cfg(feature = "unittests")]
pub type TraitsElementOfImplCorpusTypeU16 =
    __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, VectorU16Allocator>;

pub type TraitsI32Register = __traits_3<i32, pair<Register, ValueKind>>;

pub type TraitsI32String = __traits_3<i32, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type TraitsMonostateRegexpDFAEdge = __traits_2<monostate, VectorRegexpDFAEdgeAllocator, VectorASTNodeAllocator>;

pub type TraitsMonostateCompareOperationHint = __traits_2<monostate, CompareOperationHint, BinaryOperationHint>;

#[cfg(feature = "unittests")]
pub type TraitsElementOfImplCorpusTypeTuple =
    __traits_3<tuple<usize>, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>;

#[cfg(feature = "unittests")]
pub type TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple = __traits_2<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type TraitsTuple =
    __traits_3<tuple_2<ListVariant, ElementOfImplCorpusType>, tuple_2<ListVariant, ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type TraitsElementOfImplCorpusTypeTupleVariantTuple =
    __traits_3<tuple<VariantElementOfImplCorpusTypeVariantTuple>, tuple<tuple<usize>>>;

pub type TraitsBool = __traits_3<Ok<bool>, Err<TemporalError>>;

pub type TraitsF64 = __traits_3<Ok<f64>, Err<TemporalError>>;

pub type TraitsIsize = __traits_3<Ok<isize>, Err<TemporalError>>;

pub type TraitsI8 = __traits_3<Ok<i8>, Err<TemporalError>>;

pub type TraitsString = __traits_3<Ok<basic_string<i8>>, Err<TemporalError>>;

pub type TraitsDuration = __traits_3<Ok<UniquePtrDuration>, Err<TemporalError>>;

pub type TraitsInstant = __traits_3<Ok<UniquePtrInstant>, Err<TemporalError>>;

pub type TraitsParsedDate = __traits_3<Ok<UniquePtrParsedDate>, Err<TemporalError>>;

pub type TraitsParsedDateTime = __traits_3<Ok<UniquePtrParsedDateTime>, Err<TemporalError>>;

pub type TraitsParsedZonedDateTime = __traits_3<Ok<UniquePtrParsedZonedDateTime>, Err<TemporalError>>;

pub type TraitsPlainDate = __traits_3<Ok<UniquePtrPlainDate>, Err<TemporalError>>;

pub type TraitsPlainDateTime = __traits_3<Ok<UniquePtrPlainDateTime>, Err<TemporalError>>;

pub type TraitsPlainMonthDay = __traits_3<Ok<UniquePtrPlainMonthDay>, Err<TemporalError>>;

pub type TraitsPlainTime = __traits_3<Ok<UniquePtrPlainTime>, Err<TemporalError>>;

pub type TraitsPlainYearMonth = __traits_3<Ok<UniquePtrPlainYearMonth>, Err<TemporalError>>;

pub type TraitsProvider = __traits_3<Ok<UniquePtrProvider>, Err<monostate>>;

pub type TraitsZonedDateTime = __traits_3<Ok<UniquePtrZonedDateTime>, Err<TemporalError>>;

pub type TraitsOwnedRelativeTo = __traits_3<Ok<OwnedRelativeTo>, Err<TemporalError>>;

pub type TraitsTimeZone = __traits_3<Ok<TimeZone>, Err<TemporalError>>;

pub type TraitsWasmModuleObject = __traits_3<Local<WasmModuleObject>, Local<Value>>;

pub type TraitsHistogramUpdate = __traits_2<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>;

pub type TraitsPageIterator =
    __traits_3<PageIteratorImpl<NormalPage, *mut NormalPage>, PageIteratorImpl<LargePage, *mut LargePage>>;

pub type TraitsOptionMatchWildcardChangeOpAssumption =
    __traits_2<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, *mut ChangeOpAssumption>;

pub type TraitsOptionMatchWildcardChangeOpKind =
    __traits_2<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind>;

pub type TraitsOptionMatchWildcardRegisterRepresentation =
    __traits_2<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, *mut RegisterRepresentation>;

pub type TraitsOptionMatchWildcardWordBinopOpKind =
    __traits_2<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, *mut WordBinopOpKind>;

pub type TraitsOptionMatchWildcardWordRepresentation =
    __traits_2<OptionMatchWildcard<WordRepresentation>, WordRepresentation, *mut WordRepresentation>;

pub type TraitsValueMatchWildcardF32 = __traits<ValueMatchWildcard<FloatWithBits<32>>, OpIndex, *mut OpIndex, f32>;

pub type TraitsValueMatchWildcard = __traits_2<ValueMatchWildcardWord, OpIndex, *mut OpIndex>;

pub type TraitsValueMatchWildcardU32 = __traits<ValueMatchWildcard<WordWithBits<32>>, OpIndex, *mut OpIndex, u32>;

pub type TraitsValueMatchWildcardUsize = __traits<ValueMatchWildcard<WordWithBits<64>>, OpIndex, *mut OpIndex, usize>;

#[cfg(feature = "unittests")]
pub type TraitsFunctionType = __traits_2<FunctionType, StructType, ArrayType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessUnion {
    pub _empty: u8,
}

impl AccessUnion {
    #[inline]
    pub unsafe fn __get_alt_union_2<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *const UnionAvailable<N, T, U, V, M, K, L>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_3<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, usize> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_4<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const __union_2<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_7<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_8<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const UnionAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_9<const N: usize, T: Copy, const M: usize>(
        __v: *const UnionAvailable_5<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_11<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const UnionTriviallyAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_12<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const UnionTriviallyAvailable_3<0, T, U, V, W>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_13<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const UnionTriviallyAvailable<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_15<const N: usize, T: Copy, const M: usize>(
        __v: *const UnionTriviallyAvailable_4<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2(
        __v: *mut UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<0, CopyableAny> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_3<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *mut UnionAvailable<N, T, U, V, M, K, L>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_4<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, usize> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_5<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut __union_2<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        (*__v).__head()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_6(
        __v: *mut UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<0>,
    ) -> *mut AltElementOfImplCorpusTypeTupleVariantTupleListTuple {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_7<const N: usize, T: Copy, U: Copy, V: Copy>(
        __v: *mut UnionAvailable_2<N, T, U, V>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_8<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut UnionAvailable_4<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_9<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut UnionAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_10<const N: usize, T: Copy, const M: usize>(
        __v: *mut UnionAvailable_5<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_11<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut UnionTriviallyAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_ref<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut UnionTriviallyAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_ref_2<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut UnionTriviallyAvailable<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_move_2<T: Copy>(
        __v: *mut UnionOk<Ok<T>>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<0, Ok<T>> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt<const N: usize, T: Copy, const M: usize>(
        __v: *mut UnionTriviallyAvailable_4<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_2<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *const UnionAvailable<N, T, U, V, M, K, L>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__get_alt_union_7::<M, U, V, K, L>(&raw const (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_2<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *const UnionAvailable<N, T, U, V, M, K, L>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<K, V> {
        Self::__get_alt_1_union_7::<M, U, V, K, L>(&raw const (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_3<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>(
        __v: *const __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, T>
    where
        Self: GetAlt_9<W, M, T, *const W>,
    {
        <Self as GetAlt_9<W, M, T, *const W>>::__get_alt(&raw const (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_3<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>(
        __v: *const __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<M, U>
    where
        Self: GetAlt_11<W, M, U, *const W>,
    {
        <Self as GetAlt_11<W, M, U, *const W>>::__get_alt(&raw const (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_3_union_2<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>(
        __v: *const __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<3>,
    ) -> *const __alt<M, vector<V, allocator<V>>>
    where
        Self: GetAlt_12<W, M, vector<V, allocator<V>>, *const W>,
    {
        <Self as GetAlt_12<W, M, vector<V, allocator<V>>, *const W>>::__get_alt(
            &raw const (*__v).__tail,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_4<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const __union_2<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__get_alt_union_9::<M, U, K>(&raw const (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_7<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__get_alt_union_9::<M, U, K>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_8<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>(
        __v: *const UnionAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U>
    where
        Self: GetAlt_19<W, M, U, *const W>,
    {
        <Self as GetAlt_19<W, M, U, *const W>>::__get_alt((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_6<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>(
        __v: *const UnionAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<M, V>
    where
        Self: GetAlt_21<W, M, V, *const W>,
    {
        <Self as GetAlt_21<W, M, V, *const W>>::__get_alt((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_10<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const UnionTriviallyAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__get_alt_union_15::<M, U, K>(&raw const (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_11<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const UnionTriviallyAvailable_3<0, T, U, V, W>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, U>
    where
        Self: GetAlt_20<W, 1, U, *const W>,
    {
        <Self as GetAlt_20<W, 1, U, *const W>>::__get_alt(&raw const (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_7<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const UnionTriviallyAvailable_3<0, T, U, V, W>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, V>
    where
        Self: GetAlt_22<W, 2, V, *const W>,
    {
        <Self as GetAlt_22<W, 2, V, *const W>>::__get_alt(&raw const (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_12<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const UnionTriviallyAvailable<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__get_alt_union_15::<M, U, K>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1(
        __v: *mut UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<1, CopyableAny> {
        Self::__get_alt_9::<1, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny2>(
            (*__v).__tail(),
            IN_PLACE_INDEX_0,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_2<T: Copy>(
        __v: *mut UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, CopyableAny> {
        Self::__get_alt_1_9::<1, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny2, 2, T>(
            (*__v).__tail(),
            IN_PLACE_INDEX_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_2<T: Copy>(
        __v: *mut UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<3, CopyableAny> {
        Self::__get_alt_2_7::<1, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny2, 3, T>(
            (*__v).__tail(),
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_2<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *mut UnionAvailable<N, T, U, V, M, K, L>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__get_alt_7::<M, U, V, UnionAvailable_5<K, V, L>>(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_3<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *mut UnionAvailable<N, T, U, V, M, K, L>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<K, V> {
        Self::__get_alt_1_7::<M, U, V, K, L>(&raw mut (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy>(
        __v: *mut __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, T>
    where
        Self: GetAlt_10<W, M, T, X>,
    {
        <Self as GetAlt_10<W, M, T, X>>::__get_alt(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_4<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy, Y: Copy>(
        __v: *mut __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<M, U>
    where
        Self: GetAlt_13<W, M, U, X, Y>,
    {
        <Self as GetAlt_13<W, M, U, X, Y>>::__get_alt(&raw mut (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_3_3<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy, Y: Copy>(
        __v: *mut __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<M, vector<V, allocator<V>>>
    where
        Self: GetAlt_14<W, M, vector<V, allocator<V>>, X, Y>,
    {
        <Self as GetAlt_14<W, M, vector<V, allocator<V>>, X, Y>>::__get_alt(&raw mut (*__v).__tail, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut __union_2<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__get_alt_10::<M, U, K>(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1_5(__v: *mut UnionMonostateUsize, p2: in_place_index_t<1>) -> *mut __alt<1, usize> {
        Self::__get_alt_4::<1, f64, basic_string<i8>, IRObject, UnionF64>(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_5<T: Copy>(__v: *mut UnionMonostateUsize, p2: in_place_index_t<2>) -> *mut __alt<2, f64> {
        Self::__get_alt_1_3::<1, f64, basic_string<i8>, IRObject, UnionF64, 2, T>(
            &raw mut (*__v).__tail,
            IN_PLACE_INDEX_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_4<T: Copy>(
        __v: *mut UnionMonostateUsize,
        p2: in_place_index_t<3>,
    ) -> *mut AltStringBasicString3 {
        Self::__get_alt_2_4::<1, f64, basic_string<i8>, IRObject, UnionF64, 3, T, ()>(
            &raw mut (*__v).__tail,
            IN_PLACE_INDEX_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_4_2<T: Copy>(
        __v: *mut UnionMonostateUsize,
        p2: in_place_index_t<4>,
    ) -> *mut __alt<4, VectorIRObject> {
        Self::__get_alt_3_3::<1, f64, basic_string<i8>, IRObject, UnionF64, 4, T, ()>(
            &raw mut (*__v).__tail,
            IN_PLACE_INDEX_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1_6(
        __v: *mut UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<1>,
    ) -> *mut AltTupleVariantTupleVariantTupleListTuple {
        Self::__get_alt_5::<
            1,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            2,
            3,
        >((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_6(
        __v: *mut UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
        Self::__get_alt_1_4::<
            1,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            2,
            3,
        >((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_7<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__get_alt_10::<M, U, K>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_8<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut UnionAvailable_4<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__get_alt_10::<M, U, K>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy>(
        __v: *mut UnionAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U>
    where
        Self: GetAlt_4<W, M, U, X>,
    {
        <Self as GetAlt_4<W, M, U, X>>::__get_alt((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_7<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy>(
        __v: *mut UnionAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<M, V>
    where
        Self: GetAlt_5<W, M, V, X>,
    {
        <Self as GetAlt_5<W, M, V, X>>::__get_alt((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_10<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut UnionTriviallyAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__get_alt::<M, U, K>(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_12<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>(
        __v: *mut UnionTriviallyAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U>
    where
        Self: GetAlt_4<W, M, U, *mut W>,
    {
        <Self as GetAlt_4<W, M, U, *mut W>>::__get_alt(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_ref<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>(
        __v: *mut UnionTriviallyAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<M, V>
    where
        Self: GetAlt_5<W, M, V, *mut W>,
    {
        <Self as GetAlt_5<W, M, V, *mut W>>::__get_alt(&raw mut (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_ref<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut UnionTriviallyAvailable<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__get_alt::<M, U, K>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_move<T: Copy>(
        __v: *mut UnionOk<Ok<T>>,
        p2: in_place_index_t<1>,
    ) -> *mut AltTemporalError {
        Self::__get_alt::<1, Err<TemporalError>, 2>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_ref_2<T: Copy, U: Copy>(
        __v: *mut UnionValueMatchWildcard<ValueMatchWildcard<T>, U>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<1, OpIndex> {
        Self::__get_alt_union_ref::<1, OpIndex, *mut OpIndex, U, UnionTriviallyAvailable<2, *mut OpIndex, U, 3, 4>>(
            &raw mut (*__v).__tail,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_ref_2<T: Copy, U: Copy>(
        __v: *mut UnionValueMatchWildcard<ValueMatchWildcard<T>, U>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, *mut OpIndex> {
        Self::__get_alt_12::<1, OpIndex, *mut OpIndex, U, UnionTriviallyAvailable<2, *mut OpIndex, U, 3, 4>, 2>(
            &raw mut (*__v).__tail,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3_union_ref<T: Copy, U: Copy>(
        __v: *mut UnionValueMatchWildcard<ValueMatchWildcard<T>, U>,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<3, U> {
        Self::__get_alt_2_union_ref::<1, OpIndex, *mut OpIndex, U, UnionTriviallyAvailable<2, *mut OpIndex, U, 3, 4>, 3>(
            &raw mut (*__v).__tail,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_union_14(
        __v: *const UnionMonostateCompareOperationHint,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, monostate> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_16(
        __v: *const UnionCompareOperationHint,
        p2: in_place_index_t<0>,
    ) -> *const __alt<1, CompareOperationHint> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_17(
        __v: *const UnionBinaryOperationHint,
        p2: in_place_index_t<0>,
    ) -> *const __alt<2, BinaryOperationHint> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_13(
        __v: *const UnionMonostateCompareOperationHint,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, CompareOperationHint> {
        Self::__get_alt_union_16((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_8(
        __v: *const UnionMonostateCompareOperationHint,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, BinaryOperationHint> {
        Self::__get_alt_1_union_14((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_14(
        __v: *const UnionCompareOperationHint,
        p2: in_place_index_t<1>,
    ) -> *const __alt<2, BinaryOperationHint> {
        Self::__get_alt_union_17((*__v).__tail(), IN_PLACE_INDEX_0)
    }
}

pub trait GetAlt_29<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<0>) -> *const __alt<N, U>;
}

pub trait GetAlt_9<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<0>) -> *const __alt<N, U>;
}

pub trait GetAlt_19<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<0>) -> *const __alt<N, U>;
}

pub trait GetAlt_20<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<0>) -> *const __alt<N, U>;
}

pub trait GetAlt_24<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<0>) -> *mut __alt<N, U>;
}

pub trait GetAlt_10<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<0>) -> *mut __alt<N, U>;
}

pub trait GetAlt_4<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<0>) -> *mut __alt<N, U>;
}

#[cfg(feature = "unittests")]
impl GetAlt_29<UnionCopyableAny0CopyableAny, 0, CopyableAny, *const UnionCopyableAny0CopyableAny> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, CopyableAny> {
        AccessUnion::__get_alt_union(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, const M: usize, const K: usize, const L: usize>
    GetAlt_9<UnionAvailable<N, T, U, V, M, K, L>, N, T, *const UnionAvailable<N, T, U, V, M, K, L>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionAvailable<N, T, U, V, M, K, L>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        AccessUnion::__get_alt_union_2::<N, T, U, V, M, K, L>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_29<
        __union<N, T, U, vector<V, allocator<V>>, W>,
        N,
        usize,
        *const __union<N, T, U, vector<V, allocator<V>>, W>,
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, usize> {
        AccessUnion::__get_alt_union_3::<N, T, U, V, W>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAlt_19<__union_2<N, T, U, M, K>, N, T, *const __union_2<N, T, U, M, K>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __union_2<N, T, U, M, K>, p2: in_place_index_t<0>) -> *const __alt<N, T> {
        AccessUnion::__get_alt_union_4::<N, T, U, M, K>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_9<
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        0,
        tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
        *const UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<0>,
    ) -> *const AltElementOfImplCorpusTypeTupleVariantTupleListTuple {
        AccessUnion::__get_alt_union_6(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAlt_19<
        UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>,
        N,
        T,
        *const UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>,
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        AccessUnion::__get_alt_union_7::<N, T, U, M, K>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_9<UnionAvailable_3<N, T, U, V, W>, N, T, *const UnionAvailable_3<N, T, U, V, W>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable_3<N, T, U, V, W>, p2: in_place_index_t<0>) -> *const __alt<N, T> {
        AccessUnion::__get_alt_union_8::<N, T, U, V, W>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_19<UnionStructType, 1, StructType, *const UnionStructType> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionStructType, p2: in_place_index_t<0>) -> *const __alt<1, StructType> {
        AccessUnion::__get_alt_union_10(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAlt_20<UnionTriviallyAvailable_2<N, T, U, M, K>, N, T, *const UnionTriviallyAvailable_2<N, T, U, M, K>>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionTriviallyAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        AccessUnion::__get_alt_union_11::<N, T, U, M, K>(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_9<UnionTriviallyAvailable_3<0, T, U, V, W>, 0, T, *const UnionTriviallyAvailable_3<0, T, U, V, W>>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionTriviallyAvailable_3<0, T, U, V, W>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, T> {
        AccessUnion::__get_alt_union_12::<T, U, V, W>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAlt_20<UnionTriviallyAvailable<N, T, U, M, K>, N, T, *const UnionTriviallyAvailable<N, T, U, M, K>>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionTriviallyAvailable<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        AccessUnion::__get_alt_union_13::<N, T, U, M, K>(__v, p2)
    }
}

impl GetAlt_9<UnionMonostateCompareOperationHint, 0, monostate, *const UnionMonostateCompareOperationHint>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionMonostateCompareOperationHint,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, monostate> {
        AccessUnion::__get_alt_union_14(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAlt_24<UnionCopyableAny0CopyableAny, 0, CopyableAny, T> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionCopyableAny0CopyableAny, p2: in_place_index_t<0>) -> *mut __alt<0, CopyableAny> {
        AccessUnion::__get_alt_2(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, const M: usize, const K: usize, const L: usize, W: Copy>
    GetAlt_10<UnionAvailable<N, T, U, V, M, K, L>, N, T, W> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable<N, T, U, V, M, K, L>, p2: in_place_index_t<0>) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_3::<N, T, U, V, M, K, L>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetAlt_24<__union<N, T, U, vector<V, allocator<V>>, W>, N, usize, X> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, usize> {
        AccessUnion::__get_alt_4::<N, T, U, V, W>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAlt_4<__union_2<N, T, U, M, K>, N, T, V> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __union_2<N, T, U, M, K>, p2: in_place_index_t<0>) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_5::<N, T, U, M, K>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    GetAlt_10<
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        0,
        tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
        T,
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<0>,
    ) -> *mut AltElementOfImplCorpusTypeTupleVariantTupleListTuple {
        AccessUnion::__get_alt_6(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy> GetAlt_4<UnionAvailable_2<N, T, U, V>, N, T, W>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_2<N, T, U, V>, p2: in_place_index_t<0>) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_7::<N, T, U, V>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAlt_4<UnionAvailable_4<N, T, U, M, K>, N, T, V> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_4<N, T, U, M, K>, p2: in_place_index_t<0>) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_8::<N, T, U, M, K>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> GetAlt_10<UnionAvailable_3<N, T, U, V, W>, N, T, X>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_3<N, T, U, V, W>, p2: in_place_index_t<0>) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_9::<N, T, U, V, W>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAlt_4<UnionTriviallyAvailable_2<N, T, U, M, K>, N, T, V> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut UnionTriviallyAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_11::<N, T, U, M, K>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_10<UnionTriviallyAvailable_3<N, T, U, V, W>, N, T, *mut UnionTriviallyAvailable_3<N, T, U, V, W>>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut UnionTriviallyAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_union_ref::<N, T, U, V, W>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAlt_4<UnionTriviallyAvailable<N, T, U, M, K>, N, T, *mut UnionTriviallyAvailable<N, T, U, M, K>>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionTriviallyAvailable<N, T, U, M, K>, p2: in_place_index_t<0>) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_union_ref_2::<N, T, U, M, K>(__v, p2)
    }
}

impl<T: Copy> GetAlt_4<UnionOk<Ok<T>>, 0, Ok<T>, UnionOk<Ok<T>>> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionOk<Ok<T>>, p2: in_place_index_t<0>) -> *mut __alt<0, Ok<T>> {
        AccessUnion::__get_alt_union_move_2::<T>(__v, p2)
    }
}

pub trait GetAlt_30<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<1>) -> *const __alt<N, U>;
}

pub trait GetAlt_31<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<2>) -> *const __alt<N, U>;
}

pub trait GetAlt_32<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<3>) -> *const __alt<N, U>;
}

pub trait GetAlt_11<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<1>) -> *const __alt<N, U>;
}

pub trait GetAlt_12<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<2>) -> *const __alt<N, U>;
}

pub trait GetAlt_21<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<1>) -> *const __alt<N, U>;
}

pub trait GetAlt_22<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<1>) -> *const __alt<N, U>;
}

pub trait GetAlt_25<T, const N: usize, U, _Vp, V>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<1>) -> *mut __alt<N, U>;
}

pub trait GetAlt_26<T, const N: usize, U, _Vp, V, W>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<2>) -> *mut __alt<N, U>;
}

pub trait GetAlt_23<T, const N: usize, U, _Vp, V, W>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<3>) -> *mut __alt<N, U>;
}

pub trait GetAlt_13<T, const N: usize, U, _Vp, V>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<1>) -> *mut __alt<N, U>;
}

pub trait GetAlt_14<T, const N: usize, U, _Vp, V>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<2>) -> *mut __alt<N, U>;
}

pub trait GetAlt_5<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<1>) -> *mut __alt<N, U>;
}

#[cfg(feature = "unittests")]
impl GetAlt_30<UnionCopyableAny0CopyableAny, 1, CopyableAny, *const UnionCopyableAny0CopyableAny> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, CopyableAny> {
        AccessUnion::__get_alt_1_union(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_31<UnionCopyableAny0CopyableAny, 2, CopyableAny, *const UnionCopyableAny0CopyableAny> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, CopyableAny> {
        AccessUnion::__get_alt_2_union(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_32<UnionCopyableAny0CopyableAny, 3, CopyableAny, *const UnionCopyableAny0CopyableAny> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionCopyableAny0CopyableAny,
        p2: in_place_index_t<3>,
    ) -> *const __alt<3, CopyableAny> {
        AccessUnion::__get_alt_3_union(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, const M: usize, const K: usize, const L: usize>
    GetAlt_11<UnionAvailable<N, T, U, V, M, K, L>, M, U, *const UnionAvailable<N, T, U, V, M, K, L>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionAvailable<N, T, U, V, M, K, L>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        AccessUnion::__get_alt_1_union_2::<N, T, U, V, M, K, L>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, const M: usize, const K: usize, const L: usize>
    GetAlt_12<UnionAvailable<N, T, U, V, M, K, L>, K, V, *const UnionAvailable<N, T, U, V, M, K, L>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionAvailable<N, T, U, V, M, K, L>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<K, V> {
        AccessUnion::__get_alt_2_union_2::<N, T, U, V, M, K, L>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>
    GetAlt_30<__union<N, T, U, vector<V, allocator<V>>, W>, M, T, *const __union<N, T, U, vector<V, allocator<V>>, W>>
    for AccessUnion
where
    Self: GetAlt_9<W, M, T, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, T> {
        AccessUnion::__get_alt_1_union_3::<N, T, U, V, W, M>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>
    GetAlt_31<__union<N, T, U, vector<V, allocator<V>>, W>, M, U, *const __union<N, T, U, vector<V, allocator<V>>, W>>
    for AccessUnion
where
    Self: GetAlt_11<W, M, U, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<M, U> {
        AccessUnion::__get_alt_2_union_3::<N, T, U, V, W, M>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>
    GetAlt_32<
        __union<N, T, U, vector<V, allocator<V>>, W>,
        M,
        vector<V, allocator<V>>,
        *const __union<N, T, U, vector<V, allocator<V>>, W>,
    > for AccessUnion
where
    Self: GetAlt_12<W, M, vector<V, allocator<V>>, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<3>,
    ) -> *const __alt<M, vector<V, allocator<V>>> {
        AccessUnion::__get_alt_3_union_2::<N, T, U, V, W, M>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAlt_21<__union_2<N, T, U, M, K>, M, U, *const __union_2<N, T, U, M, K>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __union_2<N, T, U, M, K>, p2: in_place_index_t<1>) -> *const __alt<M, U> {
        AccessUnion::__get_alt_1_union_4::<N, T, U, M, K>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_11<
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        1,
        tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        *const UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<1>,
    ) -> *const AltTupleVariantTupleVariantTupleListTuple {
        AccessUnion::__get_alt_1_union_6(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_12<
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        2,
        TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        *const UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
        AccessUnion::__get_alt_2_union_5(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAlt_21<
        UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>,
        M,
        U,
        *const UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>,
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        AccessUnion::__get_alt_1_union_7::<N, T, U, M, K>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>
    GetAlt_11<UnionAvailable_3<N, T, U, V, W>, M, U, *const UnionAvailable_3<N, T, U, V, W>> for AccessUnion
where
    Self: GetAlt_19<W, M, U, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable_3<N, T, U, V, W>, p2: in_place_index_t<1>) -> *const __alt<M, U> {
        AccessUnion::__get_alt_1_union_8::<N, T, U, V, W, M>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>
    GetAlt_12<UnionAvailable_3<N, T, U, V, W>, M, V, *const UnionAvailable_3<N, T, U, V, W>> for AccessUnion
where
    Self: GetAlt_21<W, M, V, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable_3<N, T, U, V, W>, p2: in_place_index_t<2>) -> *const __alt<M, V> {
        AccessUnion::__get_alt_2_union_6::<N, T, U, V, W, M>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_21<UnionStructType, 2, ArrayType, *const UnionStructType> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionStructType, p2: in_place_index_t<1>) -> *const __alt<2, ArrayType> {
        AccessUnion::__get_alt_1_union_9(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAlt_22<UnionTriviallyAvailable_2<N, T, U, M, K>, M, U, *const UnionTriviallyAvailable_2<N, T, U, M, K>>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionTriviallyAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        AccessUnion::__get_alt_1_union_10::<N, T, U, M, K>(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_11<UnionTriviallyAvailable_3<0, T, U, V, W>, 1, U, *const UnionTriviallyAvailable_3<0, T, U, V, W>>
    for AccessUnion
where
    Self: GetAlt_20<W, 1, U, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionTriviallyAvailable_3<0, T, U, V, W>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, U> {
        AccessUnion::__get_alt_1_union_11::<T, U, V, W>(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_12<UnionTriviallyAvailable_3<0, T, U, V, W>, 2, V, *const UnionTriviallyAvailable_3<0, T, U, V, W>>
    for AccessUnion
where
    Self: GetAlt_22<W, 2, V, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionTriviallyAvailable_3<0, T, U, V, W>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, V> {
        AccessUnion::__get_alt_2_union_7::<T, U, V, W>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAlt_22<UnionTriviallyAvailable<N, T, U, M, K>, M, U, *const UnionTriviallyAvailable<N, T, U, M, K>>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionTriviallyAvailable<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        AccessUnion::__get_alt_1_union_12::<N, T, U, M, K>(__v, p2)
    }
}

impl GetAlt_11<UnionMonostateCompareOperationHint, 1, CompareOperationHint, *const UnionMonostateCompareOperationHint>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionMonostateCompareOperationHint,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, CompareOperationHint> {
        AccessUnion::__get_alt_1_union_13(__v, p2)
    }
}

impl GetAlt_12<UnionMonostateCompareOperationHint, 2, BinaryOperationHint, *const UnionMonostateCompareOperationHint>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionMonostateCompareOperationHint,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, BinaryOperationHint> {
        AccessUnion::__get_alt_2_union_8(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAlt_25<UnionCopyableAny0CopyableAny, 1, CopyableAny, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionCopyableAny0CopyableAny, p2: in_place_index_t<1>) -> *mut __alt<1, CopyableAny> {
        AccessUnion::__get_alt_1(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy> GetAlt_26<UnionCopyableAny0CopyableAny, 2, CopyableAny, T, T_2, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionCopyableAny0CopyableAny, p2: in_place_index_t<2>) -> *mut __alt<2, CopyableAny> {
        AccessUnion::__get_alt_2_2::<T_2>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy> GetAlt_23<UnionCopyableAny0CopyableAny, 3, CopyableAny, T, T_2, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionCopyableAny0CopyableAny, p2: in_place_index_t<3>) -> *mut __alt<3, CopyableAny> {
        AccessUnion::__get_alt_3_2::<T_2>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, const M: usize, const K: usize, const L: usize, W: Copy>
    GetAlt_13<UnionAvailable<N, T, U, V, M, K, L>, M, U, W, ()> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable<N, T, U, V, M, K, L>, p2: in_place_index_t<1>) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_1_2::<N, T, U, V, M, K, L>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, const M: usize, const K: usize, const L: usize, W: Copy>
    GetAlt_14<UnionAvailable<N, T, U, V, M, K, L>, K, V, W, ()> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable<N, T, U, V, M, K, L>, p2: in_place_index_t<2>) -> *mut __alt<K, V> {
        AccessUnion::__get_alt_2_3::<N, T, U, V, M, K, L>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy, X_2: Copy>
    GetAlt_25<__union<N, T, U, vector<V, allocator<V>>, W>, M, T, X, X_2> for AccessUnion
where
    Self: GetAlt_10<W, M, T, X_2>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, T> {
        AccessUnion::__get_alt_1_3::<N, T, U, V, W, M, X_2>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy, X_2: Copy, Y: Copy>
    GetAlt_26<__union<N, T, U, vector<V, allocator<V>>, W>, M, U, X, X_2, Y> for AccessUnion
where
    Self: GetAlt_13<W, M, U, X_2, Y>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_2_4::<N, T, U, V, W, M, X_2, Y>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy, X_2: Copy, Y: Copy>
    GetAlt_23<__union<N, T, U, vector<V, allocator<V>>, W>, M, vector<V, allocator<V>>, X, X_2, Y> for AccessUnion
where
    Self: GetAlt_14<W, M, vector<V, allocator<V>>, X_2, Y>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __union<N, T, U, vector<V, allocator<V>>, W>,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<M, vector<V, allocator<V>>> {
        AccessUnion::__get_alt_3_3::<N, T, U, V, W, M, X_2, Y>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAlt_5<__union_2<N, T, U, M, K>, M, U, V> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __union_2<N, T, U, M, K>, p2: in_place_index_t<1>) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_1_4::<N, T, U, M, K>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    GetAlt_13<
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        1,
        tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        T,
        (),
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<1>,
    ) -> *mut AltTupleVariantTupleVariantTupleListTuple {
        AccessUnion::__get_alt_1_6(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    GetAlt_14<
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        2,
        TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        T,
        (),
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
        AccessUnion::__get_alt_2_6(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAlt_5<UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>, M, U, V> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut UnionAvailable_2<N, T, U, UnionAvailable_5<M, U, K>>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_1_7::<N, T, U, M, K>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAlt_5<UnionAvailable_4<N, T, U, M, K>, M, U, V> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_4<N, T, U, M, K>, p2: in_place_index_t<1>) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_1_8::<N, T, U, M, K>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy, X_2: Copy>
    GetAlt_13<UnionAvailable_3<N, T, U, V, W>, M, U, X, X_2> for AccessUnion
where
    Self: GetAlt_4<W, M, U, X_2>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_3<N, T, U, V, W>, p2: in_place_index_t<1>) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_1_9::<N, T, U, V, W, M, X_2>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy, X_2: Copy>
    GetAlt_14<UnionAvailable_3<N, T, U, V, W>, M, V, X, X_2> for AccessUnion
where
    Self: GetAlt_5<W, M, V, X_2>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_3<N, T, U, V, W>, p2: in_place_index_t<2>) -> *mut __alt<M, V> {
        AccessUnion::__get_alt_2_7::<N, T, U, V, W, M, X_2>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAlt_5<UnionTriviallyAvailable_2<N, T, U, M, K>, M, U, V> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut UnionTriviallyAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_1_10::<N, T, U, M, K>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>
    GetAlt_13<UnionTriviallyAvailable_3<N, T, U, V, W>, M, U, *mut UnionTriviallyAvailable_3<N, T, U, V, W>, ()>
    for AccessUnion
where
    Self: GetAlt_4<W, M, U, *mut W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut UnionTriviallyAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_12::<N, T, U, V, W, M>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize>
    GetAlt_14<UnionTriviallyAvailable_3<N, T, U, V, W>, M, V, *mut UnionTriviallyAvailable_3<N, T, U, V, W>, ()>
    for AccessUnion
where
    Self: GetAlt_5<W, M, V, *mut W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut UnionTriviallyAvailable_3<N, T, U, V, W>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<M, V> {
        AccessUnion::__get_alt_2_union_ref::<N, T, U, V, W, M>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAlt_5<UnionTriviallyAvailable<N, T, U, M, K>, M, U, *mut UnionTriviallyAvailable<N, T, U, M, K>>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionTriviallyAvailable<N, T, U, M, K>, p2: in_place_index_t<1>) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_1_union_ref::<N, T, U, M, K>(__v, p2)
    }
}

impl<T: Copy> GetAlt_5<UnionOk<Ok<T>>, 1, Err<TemporalError>, UnionOk<Ok<T>>> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionOk<Ok<T>>, p2: in_place_index_t<1>) -> *mut AltTemporalError {
        AccessUnion::__get_alt_1_union_move::<T>(__v, p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessBase {
    pub _empty: u8,
}

impl AccessBase {
    #[inline]
    pub unsafe fn __get_alt_base_0<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __base_3<1, T, U, V, W, X>,
    ) -> *const __alt<0, T>
    where
        AccessUnion: GetAlt_29<X, 0, T, *const X>,
    {
        <AccessUnion as GetAlt_29<X, 0, T, *const X>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_base_0_2<const N: i32, T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __base<N, T, U, V, W>,
    ) -> *const __alt<0, T>
    where
        AccessUnion: GetAlt_9<W, 0, T, *const W>,
    {
        <AccessUnion as GetAlt_9<W, 0, T, *const W>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_base_0_3<T: Copy, U: Copy, V: Copy>(__v: *const __base_2<1, T, U, V>) -> *const __alt<0, T>
    where
        AccessUnion: GetAlt_19<V, 0, T, *const V>,
    {
        <AccessUnion as GetAlt_19<V, 0, T, *const V>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_0<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
    ) -> *const __alt<0, T>
    where
        AccessUnion: GetAlt_20<V, 0, T, *const V>,
    {
        <AccessUnion as GetAlt_20<V, 0, T, *const V>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_0_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *const __alt<0, T>
    where
        AccessUnion: GetAlt_29<X, 0, T, *const X>,
    {
        <AccessUnion as GetAlt_29<X, 0, T, *const X>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_0_3<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *const __alt<0, T>
    where
        AccessUnion: GetAlt_9<W, 0, T, *const W>,
    {
        <AccessUnion as GetAlt_9<W, 0, T, *const W>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_0_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: i32>(
        __v: *const __impl_2<T, U, V, __copy_assignment<__traits_2<T, U, V>, W>>,
    ) -> *const __alt<0, T>
    where
        AccessUnion: GetAlt_9<X, 0, T, *const X>,
    {
        <AccessUnion as GetAlt_9<X, 0, T, *const X>>::__get_alt(
            &raw const (*(__v as *const __base<N, T, U, V, X>)).__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_0_5<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
    ) -> *const __alt<0, T>
    where
        AccessUnion: GetAlt_19<V, 0, T, *const V>,
    {
        <AccessUnion as GetAlt_19<V, 0, T, *const V>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_0_6<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __impl_2<T, U, V, CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>>,
    ) -> *const __alt<0, T>
    where
        AccessUnion: GetAlt_9<W, 0, T, *const W>,
    {
        <AccessUnion as GetAlt_9<W, 0, T, *const W>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_tuple___impl_0<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<
            tuple<T>,
            U,
            __copy_assignment<
                __traits_3<tuple<T>, U>,
                CopyConstructorTriviallyAvailable<__traits_3<tuple<T>, U>, __base_2<0, tuple<T>, U, V>>,
            >,
        >,
    ) -> *const __alt<0, tuple<T>>
    where
        AccessUnion: GetAlt_20<V, 0, tuple<T>, *const V>,
    {
        <AccessUnion as GetAlt_20<V, 0, tuple<T>, *const V>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_0<T: Copy, U: Copy, V: Copy>(
        __v: *mut __assignment<
            __traits_3<T, U>,
            CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
        >,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_4<V, 0, T, *mut V>,
    {
        <AccessUnion as GetAlt_4<V, 0, T, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_0_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *mut __assignment<
            __traits<T, U, V, W>,
            __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
        >,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_24<X, 0, T, *mut X>,
    {
        <AccessUnion as GetAlt_24<X, 0, T, *mut X>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_0_3<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_10<W, 0, T, *mut W>,
    {
        <AccessUnion as GetAlt_10<W, 0, T, *mut W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_ref_0<T: Copy, U: Copy, V: Copy, const N: i32, W: Copy, X: Copy>(
        __v: *mut T,
    ) -> *mut __alt<0, U>
    where
        AccessUnion: GetAlt_10<V, 0, U, *mut V>,
    {
        <AccessUnion as GetAlt_10<V, 0, U, *mut V>>::__get_alt(
            &raw mut (*(__v as *mut __base<N, U, W, X, V>)).__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_0_4<T: Copy, U: Copy, V: Copy>(
        __v: *mut __assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_4<V, 0, T, *mut V>,
    {
        <AccessUnion as GetAlt_4<V, 0, T, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        __v: *mut __base_3<1, T, U, V, W, X>,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_24<X, 0, T, Y>,
    {
        <AccessUnion as GetAlt_24<X, 0, T, Y>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *mut __base<1, T, U, V, W>,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_10<W, 0, T, X>,
    {
        <AccessUnion as GetAlt_10<W, 0, T, X>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt<T: Copy, U: Copy, V: Copy, W: Copy>(__v: *mut __base_2<1, T, U, V>) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_4<V, 0, T, W>,
    {
        <AccessUnion as GetAlt_4<V, 0, T, W>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_0<T: Copy, U: Copy, V: Copy>(
        __v: *mut __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_4<V, 0, T, *mut V>,
    {
        <AccessUnion as GetAlt_4<V, 0, T, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_0_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_24<X, 0, T, *mut X>,
    {
        <AccessUnion as GetAlt_24<X, 0, T, *mut X>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_0_3<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_10<W, 0, T, *mut W>,
    {
        <AccessUnion as GetAlt_10<W, 0, T, *mut W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_0_4<T: Copy, U: Copy, V: Copy>(
        __v: *mut __impl<
            T,
            U,
            __copy_assignment<
                __traits_3<T, U>,
                CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
            >,
        >,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_4<V, 0, T, *mut V>,
    {
        <AccessUnion as GetAlt_4<V, 0, T, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_0_5<T: Copy, U: Copy, V: Copy>(
        __v: *mut __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAlt_4<V, 0, T, *mut V>,
    {
        <AccessUnion as GetAlt_4<V, 0, T, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_ok_impl_move_0<T: Copy, U: Copy, V: Copy, W: Copy, const N: i32>(
        __v: *mut __impl<Ok<T>, Err<U>, V>,
    ) -> *mut __alt<0, Ok<T>>
    where
        AccessUnion: GetAlt_4<W, 0, Ok<T>, W>,
    {
        <AccessUnion as GetAlt_4<W, 0, Ok<T>, W>>::__get_alt(
            &raw mut (*(__v as *mut __base_2<N, Ok<T>, Err<U>, W>)).__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_base_1<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __base_3<1, T, U, V, W, X>,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAlt_30<X, 1, U, *const X>,
    {
        <AccessUnion as GetAlt_30<X, 1, U, *const X>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_base_1_2<const N: i32, T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __base<N, T, U, V, W>,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAlt_11<W, 1, U, *const W>,
    {
        <AccessUnion as GetAlt_11<W, 1, U, *const W>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_base_1_3<T: Copy, U: Copy, V: Copy>(__v: *const __base_2<1, T, U, V>) -> *const __alt<1, U>
    where
        AccessUnion: GetAlt_21<V, 1, U, *const V>,
    {
        <AccessUnion as GetAlt_21<V, 1, U, *const V>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_1<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAlt_22<V, 1, U, *const V>,
    {
        <AccessUnion as GetAlt_22<V, 1, U, *const V>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_1_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAlt_30<X, 1, U, *const X>,
    {
        <AccessUnion as GetAlt_30<X, 1, U, *const X>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_1_3<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAlt_11<W, 1, U, *const W>,
    {
        <AccessUnion as GetAlt_11<W, 1, U, *const W>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_1_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: i32>(
        __v: *const __impl_2<T, U, V, __copy_assignment<__traits_2<T, U, V>, W>>,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAlt_11<X, 1, U, *const X>,
    {
        <AccessUnion as GetAlt_11<X, 1, U, *const X>>::__get_alt(
            &raw const (*(__v as *const __base<N, T, U, V, X>)).__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_1_5<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAlt_21<V, 1, U, *const V>,
    {
        <AccessUnion as GetAlt_21<V, 1, U, *const V>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_1_6<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __impl_2<T, U, V, CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>>,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAlt_11<W, 1, U, *const W>,
    {
        <AccessUnion as GetAlt_11<W, 1, U, *const W>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_tuple___impl_1<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<
            tuple<T>,
            U,
            __copy_assignment<
                __traits_3<tuple<T>, U>,
                CopyConstructorTriviallyAvailable<__traits_3<tuple<T>, U>, __base_2<0, tuple<T>, U, V>>,
            >,
        >,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAlt_22<V, 1, U, *const V>,
    {
        <AccessUnion as GetAlt_22<V, 1, U, *const V>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_1<T: Copy, U: Copy, V: Copy>(
        __v: *mut __assignment<
            __traits_3<T, U>,
            CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
        >,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_5<V, 1, U, *mut V>,
    {
        <AccessUnion as GetAlt_5<V, 1, U, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_1_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        __v: *mut __assignment<
            __traits<T, U, V, W>,
            __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
        >,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_25<X, 1, U, *mut X, Y>,
    {
        <AccessUnion as GetAlt_25<X, 1, U, *mut X, Y>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_1_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *mut __assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_13<W, 1, U, *mut W, X>,
    {
        <AccessUnion as GetAlt_13<W, 1, U, *mut W, X>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_ref_1<T: Copy, U: Copy, V: Copy, const N: i32, W: Copy, X: Copy>(
        __v: *mut T,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_13<V, 1, U, *mut V, ()>,
    {
        <AccessUnion as GetAlt_13<V, 1, U, *mut V, ()>>::__get_alt(
            &raw mut (*(__v as *mut __base<N, W, U, X, V>)).__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_1_4<T: Copy, U: Copy, V: Copy>(
        __v: *mut __assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_5<V, 1, U, *mut V>,
    {
        <AccessUnion as GetAlt_5<V, 1, U, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        __v: *mut __base_3<1, T, U, V, W, X>,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_25<X, 1, U, Y, Z>,
    {
        <AccessUnion as GetAlt_25<X, 1, U, Y, Z>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        __v: *mut __base<1, T, U, V, W>,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_13<W, 1, U, X, Y>,
    {
        <AccessUnion as GetAlt_13<W, 1, U, X, Y>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3<T: Copy, U: Copy, V: Copy, W: Copy>(__v: *mut __base_2<1, T, U, V>) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_5<V, 1, U, W>,
    {
        <AccessUnion as GetAlt_5<V, 1, U, W>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_1<T: Copy, U: Copy, V: Copy>(
        __v: *mut __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_5<V, 1, U, *mut V>,
    {
        <AccessUnion as GetAlt_5<V, 1, U, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_1_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        __v: *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_25<X, 1, U, *mut X, Y>,
    {
        <AccessUnion as GetAlt_25<X, 1, U, *mut X, Y>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_1_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *mut __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_13<W, 1, U, *mut W, X>,
    {
        <AccessUnion as GetAlt_13<W, 1, U, *mut W, X>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_1_4<T: Copy, U: Copy, V: Copy>(
        __v: *mut __impl<
            T,
            U,
            __copy_assignment<
                __traits_3<T, U>,
                CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
            >,
        >,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_5<V, 1, U, *mut V>,
    {
        <AccessUnion as GetAlt_5<V, 1, U, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_1_5<T: Copy, U: Copy, V: Copy>(
        __v: *mut __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAlt_5<V, 1, U, *mut V>,
    {
        <AccessUnion as GetAlt_5<V, 1, U, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_ok_impl_move_1<T: Copy, U: Copy, V: Copy, const N: i32>(
        __v: *mut __impl<Ok<T>, Err<TemporalError>, U>,
    ) -> *mut AltTemporalError
    where
        AccessUnion: GetAlt_5<V, 1, Err<TemporalError>, V>,
    {
        <AccessUnion as GetAlt_5<V, 1, Err<TemporalError>, V>>::__get_alt(
            &raw mut (*(__v as *mut __base_2<N, Ok<T>, Err<TemporalError>, V>)).__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_1_6<T: Copy, U: Copy>(
        __v: *mut __impl_2<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<1, U> {
        AccessUnion::__get_alt_12::<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>, 1>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_value_match_wildcard_1<T: Copy, U: Copy>(
        __v: *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
    ) -> *mut __alt<1, OpIndex> {
        AccessUnion::__get_alt_1_union_ref_2::<T, U>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_base_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __base_3<1, T, U, V, W, X>,
    ) -> *const __alt<2, V>
    where
        AccessUnion: GetAlt_31<X, 2, V, *const X>,
    {
        <AccessUnion as GetAlt_31<X, 2, V, *const X>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_base_2_2<const N: i32, T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __base<N, T, U, V, W>,
    ) -> *const __alt<2, V>
    where
        AccessUnion: GetAlt_12<W, 2, V, *const W>,
    {
        <AccessUnion as GetAlt_12<W, 2, V, *const W>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *const __alt<2, V>
    where
        AccessUnion: GetAlt_31<X, 2, V, *const X>,
    {
        <AccessUnion as GetAlt_31<X, 2, V, *const X>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_2_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *const __alt<2, V>
    where
        AccessUnion: GetAlt_12<W, 2, V, *const W>,
    {
        <AccessUnion as GetAlt_12<W, 2, V, *const W>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_2_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: i32>(
        __v: *const __impl_2<T, U, V, __copy_assignment<__traits_2<T, U, V>, W>>,
    ) -> *const __alt<2, V>
    where
        AccessUnion: GetAlt_12<X, 2, V, *const X>,
    {
        <AccessUnion as GetAlt_12<X, 2, V, *const X>>::__get_alt(
            &raw const (*(__v as *const __base<N, T, U, V, X>)).__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_2_4<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __impl_2<T, U, V, CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>>,
    ) -> *const __alt<2, V>
    where
        AccessUnion: GetAlt_12<W, 2, V, *const W>,
    {
        <AccessUnion as GetAlt_12<W, 2, V, *const W>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        __v: *mut __assignment<
            __traits<T, U, V, W>,
            __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
        >,
    ) -> *mut __alt<2, V>
    where
        AccessUnion: GetAlt_26<X, 2, V, *mut X, *mut Y, Z>,
    {
        <AccessUnion as GetAlt_26<X, 2, V, *mut X, *mut Y, Z>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_2_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *mut __assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
    ) -> *mut __alt<2, V>
    where
        AccessUnion: GetAlt_14<W, 2, V, *mut W, X>,
    {
        <AccessUnion as GetAlt_14<W, 2, V, *mut W, X>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_ref_2<T: Copy, U: Copy, V: Copy, const N: i32, W: Copy, X: Copy>(
        __v: *mut T,
    ) -> *mut __alt<2, U>
    where
        AccessUnion: GetAlt_14<V, 2, U, *mut V, ()>,
    {
        <AccessUnion as GetAlt_14<V, 2, U, *mut V, ()>>::__get_alt(
            &raw mut (*(__v as *mut __base<N, W, X, U, V>)).__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        __v: *mut __base_3<1, T, U, V, W, X>,
    ) -> *mut __alt<2, V>
    where
        AccessUnion: GetAlt_26<X, 2, V, Y, Z, T2>,
    {
        <AccessUnion as GetAlt_26<X, 2, V, Y, Z, T2>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        __v: *mut __base<1, T, U, V, W>,
    ) -> *mut __alt<2, V>
    where
        AccessUnion: GetAlt_14<W, 2, V, X, Y>,
    {
        <AccessUnion as GetAlt_14<W, 2, V, X, Y>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        __v: *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *mut __alt<2, V>
    where
        AccessUnion: GetAlt_26<X, 2, V, *mut X, *mut Y, Z>,
    {
        <AccessUnion as GetAlt_26<X, 2, V, *mut X, *mut Y, Z>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_2_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *mut __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *mut __alt<2, V>
    where
        AccessUnion: GetAlt_14<W, 2, V, *mut W, X>,
    {
        <AccessUnion as GetAlt_14<W, 2, V, *mut W, X>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_2_3<T: Copy, U: Copy>(
        __v: *mut __impl_2<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<2, *mut U> {
        AccessUnion::__get_alt_2_union_ref::<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>, 2>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_value_match_wildcard_2<T: Copy, U: Copy>(
        __v: *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
    ) -> *mut __alt<2, *mut OpIndex> {
        AccessUnion::__get_alt_2_union_ref_2::<T, U>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_base_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __base_3<1, T, U, V, W, X>,
    ) -> *const __alt<3, W>
    where
        AccessUnion: GetAlt_32<X, 3, W, *const X>,
    {
        <AccessUnion as GetAlt_32<X, 3, W, *const X>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *const __alt<3, W>
    where
        AccessUnion: GetAlt_32<X, 3, W, *const X>,
    {
        <AccessUnion as GetAlt_32<X, 3, W, *const X>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits___assignment_ref_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        __v: *mut __assignment<
            __traits<T, U, V, W>,
            __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
        >,
    ) -> *mut __alt<3, W>
    where
        AccessUnion: GetAlt_23<X, 3, W, *mut X, *mut Y, Z>,
    {
        <AccessUnion as GetAlt_23<X, 3, W, *mut X, *mut Y, Z>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        __v: *mut __base_3<1, T, U, V, W, X>,
    ) -> *mut __alt<3, W>
    where
        AccessUnion: GetAlt_23<X, 3, W, Y, Z, T2>,
    {
        <AccessUnion as GetAlt_23<X, 3, W, Y, Z, T2>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_3)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_2<T: Copy>(__v: *mut BaseMonostateUsize) -> *mut AltStringBasicString3 {
        AccessUnion::__get_alt_3_4::<T>(&raw mut (*__v).__data, IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        __v: *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *mut __alt<3, W>
    where
        AccessUnion: GetAlt_23<X, 3, W, *mut X, *mut Y, Z>,
    {
        <AccessUnion as GetAlt_23<X, 3, W, *mut X, *mut Y, Z>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_value_match_wildcard_3<T: Copy, U: Copy>(
        __v: *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
    ) -> *mut __alt<3, U> {
        AccessUnion::__get_alt_3_union_ref::<T, U>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_4<T: Copy>(__v: *mut BaseMonostateUsize) -> *mut __alt<4, VectorIRObject> {
        AccessUnion::__get_alt_4_2::<T>(&raw mut (*__v).__data, IN_PLACE_INDEX)
    }
}

pub trait GetAlt_6<T, U, V, const IP: usize, W, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp) -> *const __alt<IP, W>;
}

pub trait GetAlt_7<T, U, V, W, X, const IP: usize, Y, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp) -> *const __alt<IP, Y>;
}

pub trait GetAlt_8<T, U, V, W, const IP: usize, X, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp) -> *const __alt<IP, X>;
}

pub trait GetAlt_17<T, U, V, const IP: usize, W, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp) -> *const __alt<IP, W>;
}

#[cfg(feature = "unittests")]
pub trait GetAlt_27<const IP: usize, T>: Sized {
    unsafe fn __get_alt(__v: *const ImplMonostateUsize) -> *const __alt<IP, T>;
}

pub trait GetAlt_18<T, U, V, const IP: usize, W, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp) -> *const __alt<IP, W>;
}

pub trait GetAlt_16<T, const IP: usize, U, _Vp, V, const N: i32, W, X>: Sized {
    unsafe fn __get_alt(__v: _Vp) -> *mut __alt<IP, U>;
}

pub trait GetAlt<T, U, V, const IP: usize, W, _Vp, X, const N: i32>: Sized {
    unsafe fn __get_alt(__v: *mut __impl<T, U, V>) -> *mut __alt<IP, W>;
}

pub trait GetAlt_15<T, U, V, W, X, const IP: usize, Y, _Vp, Z, T2>: Sized {
    unsafe fn __get_alt(__v: _Vp) -> *mut __alt<IP, Y>;
}

#[cfg(feature = "unittests")]
pub trait GetAlt_28<const IP: usize, T>: Sized {
    unsafe fn __get_alt(__v: *mut ImplMonostateUsize) -> *mut __alt<IP, T>;
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt_6<
        T,
        U,
        V,
        0,
        T,
        *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
    > for AccessBase
where
    AccessUnion: GetAlt_20<V, 0, T, *const V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
    ) -> *const __alt<0, T> {
        AccessBase::__get_alt_impl_0::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetAlt_7<
        T,
        U,
        V,
        W,
        X,
        0,
        T,
        *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_29<X, 0, T, *const X>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *const __alt<0, T> {
        AccessBase::__get_alt_impl_0_2::<T, U, V, W, X>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_8<
        T,
        U,
        V,
        __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        0,
        T,
        *const __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_9<W, 0, T, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *const __alt<0, T> {
        AccessBase::__get_alt_impl_0_3::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt_17<
        T,
        U,
        V,
        0,
        T,
        *const __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_19<V, 0, T, *const V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
    ) -> *const __alt<0, T> {
        AccessBase::__get_alt_impl_0_5::<T, U, V>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_27<0, monostate> for AccessBase {
    #[inline(always)]
    unsafe fn __get_alt(__v: *const ImplMonostateUsize) -> *const __alt<0, monostate> {
        AccessBase::__get_alt_monostate___impl_0(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_8<
        T,
        U,
        V,
        CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>,
        0,
        T,
        *const __impl_2<T, U, V, CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>>,
    > for AccessBase
where
    AccessUnion: GetAlt_9<W, 0, T, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl_2<T, U, V, CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>>,
    ) -> *const __alt<0, T> {
        AccessBase::__get_alt_impl_0_6::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt_18<
        T,
        U,
        V,
        0,
        tuple<T>,
        *const __impl<
            tuple<T>,
            U,
            __copy_assignment<
                __traits_3<tuple<T>, U>,
                CopyConstructorTriviallyAvailable<__traits_3<tuple<T>, U>, __base_2<0, tuple<T>, U, V>>,
            >,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_20<V, 0, tuple<T>, *const V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl<
            tuple<T>,
            U,
            __copy_assignment<
                __traits_3<tuple<T>, U>,
                CopyConstructorTriviallyAvailable<__traits_3<tuple<T>, U>, __base_2<0, tuple<T>, U, V>>,
            >,
        >,
    ) -> *const __alt<0, tuple<T>> {
        AccessBase::__get_alt_tuple___impl_0::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: i32, W: Copy, X: Copy> GetAlt_16<T, 0, U, *mut T, V, N, W, X> for AccessBase
where
    AccessUnion: GetAlt_10<V, 0, U, *mut V>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut T) -> *mut __alt<0, U> { AccessBase::__get_alt_ref_0::<T, U, V, N, W, X>(__v) }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        T,
        U,
        CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
        0,
        T,
        *mut __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
        (),
        0,
    > for AccessBase
where
    AccessUnion: GetAlt_4<V, 0, T, *mut V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
    ) -> *mut __alt<0, T> {
        AccessBase::__get_alt_impl_ref_0::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetAlt_15<
        T,
        U,
        V,
        W,
        __copy_assignment<__traits<T, U, V, W>, __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>>,
        0,
        T,
        *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
        (),
        (),
    > for AccessBase
where
    AccessUnion: GetAlt_24<X, 0, T, *mut X>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *mut __alt<0, T> {
        AccessBase::__get_alt_impl_ref_0_2::<T, U, V, W, X>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        T,
        U,
        __copy_assignment<__traits_3<T, U>, CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
        0,
        T,
        *mut __impl<
            T,
            U,
            __copy_assignment<
                __traits_3<T, U>,
                CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
            >,
        >,
        (),
        0,
    > for AccessBase
where
    AccessUnion: GetAlt_4<V, 0, T, *mut V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl<
            T,
            U,
            __copy_assignment<
                __traits_3<T, U>,
                CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
            >,
        >,
    ) -> *mut __alt<0, T> {
        AccessBase::__get_alt_impl_ref_0_4::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        T,
        U,
        __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        0,
        T,
        *mut __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
        (),
        0,
    > for AccessBase
where
    AccessUnion: GetAlt_4<V, 0, T, *mut V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
    ) -> *mut __alt<0, T> {
        AccessBase::__get_alt_impl_ref_0_5::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: i32>
    GetAlt<Ok<T>, Err<U>, V, 0, Ok<T>, __impl<Ok<T>, Err<U>, V>, W, N> for AccessBase
where
    AccessUnion: GetAlt_4<W, 0, Ok<T>, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __impl<Ok<T>, Err<U>, V>) -> *mut __alt<0, Ok<T>> {
        AccessBase::__get_alt_ok_impl_move_0::<T, U, V, W, N>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt_6<
        T,
        U,
        V,
        1,
        U,
        *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
    > for AccessBase
where
    AccessUnion: GetAlt_22<V, 1, U, *const V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
    ) -> *const __alt<1, U> {
        AccessBase::__get_alt_impl_1::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetAlt_7<
        T,
        U,
        V,
        W,
        X,
        1,
        U,
        *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_30<X, 1, U, *const X>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *const __alt<1, U> {
        AccessBase::__get_alt_impl_1_2::<T, U, V, W, X>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_8<
        T,
        U,
        V,
        __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        1,
        U,
        *const __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_11<W, 1, U, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *const __alt<1, U> {
        AccessBase::__get_alt_impl_1_3::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt_17<
        T,
        U,
        V,
        1,
        U,
        *const __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_21<V, 1, U, *const V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
    ) -> *const __alt<1, U> {
        AccessBase::__get_alt_impl_1_5::<T, U, V>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_27<1, usize> for AccessBase {
    #[inline(always)]
    unsafe fn __get_alt(__v: *const ImplMonostateUsize) -> *const __alt<1, usize> {
        AccessBase::__get_alt_monostate___impl_1(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_8<
        T,
        U,
        V,
        CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>,
        1,
        U,
        *const __impl_2<T, U, V, CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>>,
    > for AccessBase
where
    AccessUnion: GetAlt_11<W, 1, U, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl_2<T, U, V, CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>>,
    ) -> *const __alt<1, U> {
        AccessBase::__get_alt_impl_1_6::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt_18<
        T,
        U,
        V,
        1,
        U,
        *const __impl<
            tuple<T>,
            U,
            __copy_assignment<
                __traits_3<tuple<T>, U>,
                CopyConstructorTriviallyAvailable<__traits_3<tuple<T>, U>, __base_2<0, tuple<T>, U, V>>,
            >,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_22<V, 1, U, *const V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl<
            tuple<T>,
            U,
            __copy_assignment<
                __traits_3<tuple<T>, U>,
                CopyConstructorTriviallyAvailable<__traits_3<tuple<T>, U>, __base_2<0, tuple<T>, U, V>>,
            >,
        >,
    ) -> *const __alt<1, U> {
        AccessBase::__get_alt_tuple___impl_1::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        T,
        U,
        CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
        1,
        U,
        *mut __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
        (),
        0,
    > for AccessBase
where
    AccessUnion: GetAlt_5<V, 1, U, *mut V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
    ) -> *mut __alt<1, U> {
        AccessBase::__get_alt_impl_ref_1::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    GetAlt_15<
        T,
        U,
        V,
        W,
        __copy_assignment<__traits<T, U, V, W>, __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>>,
        1,
        U,
        *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
        Y,
        (),
    > for AccessBase
where
    AccessUnion: GetAlt_25<X, 1, U, *mut X, Y>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *mut __alt<1, U> {
        AccessBase::__get_alt_impl_ref_1_2::<T, U, V, W, X, Y>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetAlt_16<
        __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
        1,
        U,
        *mut __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
        X,
        0,
        (),
        (),
    > for AccessBase
where
    AccessUnion: GetAlt_13<W, 1, U, *mut W, X>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *mut __alt<1, U> {
        AccessBase::__get_alt_impl_ref_1_3::<T, U, V, W, X>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        T,
        U,
        __copy_assignment<__traits_3<T, U>, CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
        1,
        U,
        *mut __impl<
            T,
            U,
            __copy_assignment<
                __traits_3<T, U>,
                CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
            >,
        >,
        (),
        0,
    > for AccessBase
where
    AccessUnion: GetAlt_5<V, 1, U, *mut V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl<
            T,
            U,
            __copy_assignment<
                __traits_3<T, U>,
                CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
            >,
        >,
    ) -> *mut __alt<1, U> {
        AccessBase::__get_alt_impl_ref_1_4::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        T,
        U,
        __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        1,
        U,
        *mut __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
        (),
        0,
    > for AccessBase
where
    AccessUnion: GetAlt_5<V, 1, U, *mut V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl<
            T,
            U,
            __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        >,
    ) -> *mut __alt<1, U> {
        AccessBase::__get_alt_impl_ref_1_5::<T, U, V>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_28<1, usize> for AccessBase {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut ImplMonostateUsize) -> *mut __alt<1, usize> {
        AccessBase::__get_alt_monostate___impl_ref_1(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: i32>
    GetAlt<Ok<T>, Err<TemporalError>, U, 1, Err<TemporalError>, __impl<Ok<T>, Err<TemporalError>, U>, V, N>
    for AccessBase
where
    AccessUnion: GetAlt_5<V, 1, Err<TemporalError>, V>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __impl<Ok<T>, Err<TemporalError>, U>) -> *mut AltTemporalError {
        AccessBase::__get_alt_ok_impl_move_1::<T, U, V, N>(__v)
    }
}

impl<T: Copy, U: Copy>
    GetAlt_16<
        __impl_2<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
        1,
        U,
        *mut __impl_2<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
        (),
        0,
        (),
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl_2<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<1, U> {
        AccessBase::__get_alt_impl_ref_1_6::<T, U>(__v)
    }
}

impl<T: Copy, U: Copy>
    GetAlt_15<
        ValueMatchWildcard<T>,
        OpIndex,
        *mut OpIndex,
        U,
        CopyAssignmentTriviallyAvailable<
            __traits<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
            __base_3<0, ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
        >,
        1,
        OpIndex,
        *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
        (),
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>) -> *mut __alt<1, OpIndex> {
        AccessBase::__get_alt_value_match_wildcard_1::<T, U>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetAlt_7<
        T,
        U,
        V,
        W,
        X,
        2,
        V,
        *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_31<X, 2, V, *const X>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *const __alt<2, V> {
        AccessBase::__get_alt_impl_2::<T, U, V, W, X>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_8<
        T,
        U,
        V,
        __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        2,
        V,
        *const __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_12<W, 2, V, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *const __alt<2, V> {
        AccessBase::__get_alt_impl_2_2::<T, U, V, W>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_27<2, f64> for AccessBase {
    #[inline(always)]
    unsafe fn __get_alt(__v: *const ImplMonostateUsize) -> *const __alt<2, f64> {
        AccessBase::__get_alt_monostate___impl_2(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt_8<
        T,
        U,
        V,
        CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>,
        2,
        V,
        *const __impl_2<T, U, V, CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>>,
    > for AccessBase
where
    AccessUnion: GetAlt_12<W, 2, V, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl_2<T, U, V, CopyAssignmentTriviallyAvailable<__traits_2<T, U, V>, __base<0, T, U, V, W>>>,
    ) -> *const __alt<2, V> {
        AccessBase::__get_alt_impl_2_4::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    GetAlt_15<
        T,
        U,
        V,
        W,
        __copy_assignment<__traits<T, U, V, W>, __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>>,
        2,
        V,
        *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
        Y,
        Z,
    > for AccessBase
where
    AccessUnion: GetAlt_26<X, 2, V, *mut X, *mut Y, Z>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *mut __alt<2, V> {
        AccessBase::__get_alt_impl_ref_2::<T, U, V, W, X, Y, Z>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetAlt_16<
        __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
        2,
        V,
        *mut __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
        X,
        0,
        (),
        (),
    > for AccessBase
where
    AccessUnion: GetAlt_14<W, 2, V, *mut W, X>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl_2<
            T,
            U,
            V,
            __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        >,
    ) -> *mut __alt<2, V> {
        AccessBase::__get_alt_impl_ref_2_2::<T, U, V, W, X>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_28<2, f64> for AccessBase {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut ImplMonostateUsize) -> *mut __alt<2, f64> {
        AccessBase::__get_alt_monostate___impl_ref_2(__v)
    }
}

impl<T: Copy, U: Copy>
    GetAlt_16<
        __impl_2<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
        2,
        *mut U,
        *mut __impl_2<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
        (),
        0,
        (),
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl_2<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<2, *mut U> {
        AccessBase::__get_alt_impl_ref_2_3::<T, U>(__v)
    }
}

impl<T: Copy, U: Copy>
    GetAlt_15<
        ValueMatchWildcard<T>,
        OpIndex,
        *mut OpIndex,
        U,
        CopyAssignmentTriviallyAvailable<
            __traits<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
            __base_3<0, ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
        >,
        2,
        *mut OpIndex,
        *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
        (),
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
    ) -> *mut __alt<2, *mut OpIndex> {
        AccessBase::__get_alt_value_match_wildcard_2::<T, U>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetAlt_7<
        T,
        U,
        V,
        W,
        X,
        3,
        W,
        *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    > for AccessBase
where
    AccessUnion: GetAlt_32<X, 3, W, *const X>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *const __alt<3, W> {
        AccessBase::__get_alt_impl_3::<T, U, V, W, X>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_27<3, basic_string<i8>> for AccessBase {
    #[inline(always)]
    unsafe fn __get_alt(__v: *const ImplMonostateUsize) -> *const AltStringBasicString3 {
        AccessBase::__get_alt_monostate___impl_3(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    GetAlt_15<
        T,
        U,
        V,
        W,
        __copy_assignment<__traits<T, U, V, W>, __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>>,
        3,
        W,
        *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
        Y,
        Z,
    > for AccessBase
where
    AccessUnion: GetAlt_23<X, 3, W, *mut X, *mut Y, Z>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *mut __alt<3, W> {
        AccessBase::__get_alt_impl_ref_3::<T, U, V, W, X, Y, Z>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_28<3, basic_string<i8>> for AccessBase {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut ImplMonostateUsize) -> *mut AltStringBasicString3 {
        AccessBase::__get_alt_monostate___impl_ref_3(__v)
    }
}

impl<T: Copy, U: Copy>
    GetAlt_15<
        ValueMatchWildcard<T>,
        OpIndex,
        *mut OpIndex,
        U,
        CopyAssignmentTriviallyAvailable<
            __traits<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
            __base_3<0, ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
        >,
        3,
        U,
        *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
        (),
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>) -> *mut __alt<3, U> {
        AccessBase::__get_alt_value_match_wildcard_3::<T, U>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_27<4, VectorIRObject> for AccessBase {
    #[inline(always)]
    unsafe fn __get_alt(__v: *const ImplMonostateUsize) -> *const __alt<4, VectorIRObject> {
        AccessBase::__get_alt_monostate___impl_4(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_28<4, VectorIRObject> for AccessBase {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut ImplMonostateUsize) -> *mut __alt<4, VectorIRObject> {
        AccessBase::__get_alt_monostate___impl_ref_4(__v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant {
    pub _empty: u8,
}

impl __variant {
    #[inline]
    pub unsafe fn __get_alt_variant<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy>(
        __v: *const variant_2<T, U, V>,
    ) -> *const __alt<IP, W>
    where
        AccessBase: GetAlt_6<
                T,
                U,
                V,
                IP,
                W,
                *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
            >,
    {
        <AccessBase as GetAlt_6<
            T,
            U,
            V,
            IP,
            W,
            *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
        >>::__get_alt(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_variant_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const IP: usize, Y: Copy>(
        __v: *const variant_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *const __alt<IP, Y>
    where
        AccessBase: GetAlt_7<
                T,
                U,
                V,
                W,
                X,
                IP,
                Y,
                *const __impl_3<
                    T,
                    U,
                    V,
                    W,
                    __copy_assignment<
                        __traits<T, U, V, W>,
                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    >,
                >,
            >,
    {
        <AccessBase as GetAlt_7<
            T,
            U,
            V,
            W,
            X,
            IP,
            Y,
            *const __impl_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
        >>::__get_alt(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_variant_3<T: Copy, U: Copy, V: Copy, W: Copy, const IP: usize, X: Copy>(
        __v: *const variant<T, U, V, W>,
    ) -> *const __alt<IP, X>
    where
        AccessBase: GetAlt_8<T, U, V, W, IP, X, *const __impl_2<T, U, V, W>>,
    {
        <AccessBase as GetAlt_8<T, U, V, W, IP, X, *const __impl_2<T, U, V, W>>>::__get_alt(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_variant_4<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy>(
        __v: *const variant_4<T, U, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
    ) -> *const __alt<IP, W>
    where
        AccessBase: GetAlt_17<
                T,
                U,
                V,
                IP,
                W,
                *const __impl<
                    T,
                    U,
                    __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
                >,
            >,
    {
        <AccessBase as GetAlt_17<
            T,
            U,
            V,
            IP,
            W,
            *const __impl<
                T,
                U,
                __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
            >,
        >>::__get_alt(&raw const (*__v).__impl)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_monostate_variant<const IP: usize, T: Copy>(__v: *const VariantUsize) -> *const __alt<IP, T>
    where
        AccessBase: GetAlt_27<IP, T>,
    {
        <AccessBase as GetAlt_27<IP, T>>::__get_alt(&raw const (*__v).__impl)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_tuple_variant<const IP: usize, T: Copy>(
        __v: *const VariantElementOfImplCorpusTypeVariantTuple,
    ) -> *const __alt<IP, T>
    where
        AccessBase: GetAlt_18<
                ElementOfImplCorpusType,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
                UnionElementOfImplCorpusTypeTuple0,
                IP,
                T,
                *const ImplElementOfImplCorpusTypeTuple,
            >,
    {
        <AccessBase as GetAlt_18<
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            UnionElementOfImplCorpusTypeTuple0,
            IP,
            T,
            *const ImplElementOfImplCorpusTypeTuple,
        >>::__get_alt(&raw const (*__v).__impl)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_tuple_variant_tuple_variant<const IP: usize, T: Copy>(
        __v: *const VariantElementOfImplCorpusTypeTupleTuple,
    ) -> *const __alt<IP, tuple<T>>
    where
        AccessBase: GetAlt_18<
                VariantElementOfImplCorpusTypeVariantTuple,
                tuple<tuple<usize>>,
                UnionElementOfImplCorpusTypeTupleVariantTuple,
                IP,
                tuple<T>,
                *const ImplElementOfImplCorpusTypeTupleVariantTuple,
            >,
    {
        <AccessBase as GetAlt_18<
            VariantElementOfImplCorpusTypeVariantTuple,
            tuple<tuple<usize>>,
            UnionElementOfImplCorpusTypeTupleVariantTuple,
            IP,
            tuple<T>,
            *const ImplElementOfImplCorpusTypeTupleVariantTuple,
        >>::__get_alt(&raw const (*__v).__impl)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_function_type_variant<const IP: usize, T: Copy>(
        __v: *const VariantStructType,
    ) -> *const __alt<IP, T>
    where
        AccessBase:
            GetAlt_8<FunctionType, StructType, ArrayType, CopyAssignmentStructType, IP, T, *const ImplFunctionType>,
    {
        <AccessBase as GetAlt_8<
            FunctionType,
            StructType,
            ArrayType,
            CopyAssignmentStructType,
            IP,
            T,
            *const ImplFunctionType,
        >>::__get_alt(&raw const (*__v).__impl)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_num_type_variant<const IP: usize, T: Copy>(
        __v: *const VariantRefType,
    ) -> *const __alt<IP, T>
    where
        AccessBase: GetAlt_6<NumType, RefType, UnionNumType, IP, T, *const ImplNumType>,
    {
        <AccessBase as GetAlt_6<NumType, RefType, UnionNumType, IP, T, *const ImplNumType>>::__get_alt(
            &raw const (*__v).__impl,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_val_type<const IP: usize, T: Copy>(__v: *const ValType) -> *const __alt<IP, T>
    where
        AccessBase: GetAlt_6<NumType, RefType, UnionNumType, IP, T, *const ImplNumType>,
    {
        <AccessBase as GetAlt_6<NumType, RefType, UnionNumType, IP, T, *const ImplNumType>>::__get_alt(
            &raw const (*__v).base.__impl,
        )
    }

    #[inline]
    pub unsafe fn __get_alt<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy, X: Copy, Y: Copy>(
        __v: *mut variant_2<T, U, V>,
    ) -> *mut __alt<IP, W>
    where
        AccessBase:
            GetAlt<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>, IP, W, X, Y, 0>,
    {
        <AccessBase as GetAlt<
            T,
            U,
            CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
            IP,
            W,
            X,
            Y,
            0,
        >>::__get_alt(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_variant_ref<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        const IP: usize,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        __v: *mut variant_3<T, U, V, W, X>,
    ) -> *mut __alt<IP, Y>
    where
        AccessBase: GetAlt_15<T, U, V, W, X, IP, Y, *mut __impl_3<T, U, V, W, X>, Z, T2>,
    {
        <AccessBase as GetAlt_15<T, U, V, W, X, IP, Y, *mut __impl_3<T, U, V, W, X>, Z, T2>>::__get_alt(
            &raw mut (*__v).__impl,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_variant_ref_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const IP: usize,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        __v: *mut variant<T, U, V, W>,
    ) -> *mut __alt<IP, X>
    where
        AccessBase: GetAlt_16<__impl_2<T, U, V, W>, IP, X, *mut __impl_2<T, U, V, W>, Y, 0, Z, T2>,
    {
        <AccessBase as GetAlt_16<__impl_2<T, U, V, W>, IP, X, *mut __impl_2<T, U, V, W>, Y, 0, Z, T2>>::__get_alt(
            &raw mut (*__v).__impl,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy, X: Copy, Y: Copy, const N: i32>(
        __v: *mut variant_4<T, U, V>,
    ) -> *mut __alt<IP, W>
    where
        AccessBase: GetAlt<T, U, __copy_assignment<__traits_3<T, U>, V>, IP, W, X, Y, N>,
    {
        <AccessBase as GetAlt<T, U, __copy_assignment<__traits_3<T, U>, V>, IP, W, X, Y, N>>::__get_alt(
            &raw mut (*__v).__impl,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_tuple_variant_ref<const IP: usize, T: Copy>(
        __v: *mut VariantElementOfImplCorpusTypeVariantTuple,
    ) -> *mut __alt<IP, T>
    where
        AccessBase: GetAlt<
                tuple<usize>,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
                CopyAssignmentElementOfImplCorpusTypeVariantTuple,
                IP,
                T,
                *mut ImplElementOfImplCorpusTypeTuple,
                (),
                0,
            >,
    {
        <AccessBase as GetAlt<
            tuple<usize>,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            CopyAssignmentElementOfImplCorpusTypeVariantTuple,
            IP,
            T,
            *mut ImplElementOfImplCorpusTypeTuple,
            (),
            0,
        >>::__get_alt(&raw mut (*__v).__impl)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_variant_ref_3<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const IP: usize,
        X: Copy,
        Y: Copy,
        const N: i32,
        Z: Copy,
        T2: Copy,
    >(
        __v: *mut variant_5<T, U, V, W>,
    ) -> *mut __alt<IP, X>
    where
        AccessBase: GetAlt_16<
                __impl_2<
                    T,
                    U,
                    V,
                    __copy_assignment<
                        __traits_2<T, U, V>,
                        __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    >,
                >,
                IP,
                X,
                *mut __impl_2<
                    T,
                    U,
                    V,
                    __copy_assignment<
                        __traits_2<T, U, V>,
                        __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    >,
                >,
                Y,
                N,
                Z,
                T2,
            >,
    {
        <AccessBase as GetAlt_16<
            __impl_2<
                T,
                U,
                V,
                __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
            >,
            IP,
            X,
            *mut __impl_2<
                T,
                U,
                V,
                __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
            >,
            Y,
            N,
            Z,
            T2,
        >>::__get_alt(&raw mut (*__v).__impl)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_element_of_impl_corpus_type_tuple_variant_tuple_variant_ref<const IP: usize, T: Copy>(
        __v: *mut VariantElementOfImplCorpusTypeTupleTuple,
    ) -> *mut __alt<IP, tuple<T>>
    where
        AccessBase: GetAlt<
                tuple<VariantElementOfImplCorpusTypeVariantTuple>,
                tuple<tuple<usize>>,
                CopyAssignmentElementOfImplCorpusTypeTupleTuple,
                IP,
                tuple<T>,
                *mut ImplElementOfImplCorpusTypeTupleVariantTuple,
                (),
                0,
            >,
    {
        <AccessBase as GetAlt<
            tuple<VariantElementOfImplCorpusTypeVariantTuple>,
            tuple<tuple<usize>>,
            CopyAssignmentElementOfImplCorpusTypeTupleTuple,
            IP,
            tuple<T>,
            *mut ImplElementOfImplCorpusTypeTupleVariantTuple,
            (),
            0,
        >>::__get_alt(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_ok_variant<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy>(
        __v: *mut VariantErr<T, U, V>,
    ) -> *mut __alt<IP, W>
    where
        AccessBase: GetAlt<
                Ok<T>,
                Err<U>,
                CopyAssignmentErr<T, U, V>,
                IP,
                W,
                __impl<Ok<T>, Err<U>, CopyAssignmentErr<T, U, V>>,
                V,
                1,
            >,
    {
        <AccessBase as GetAlt<
            Ok<T>,
            Err<U>,
            CopyAssignmentErr<T, U, V>,
            IP,
            W,
            __impl<Ok<T>, Err<U>, CopyAssignmentErr<T, U, V>>,
            V,
            1,
        >>::__get_alt(&raw mut (*__v).__impl)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_num_type_variant_ref<const IP: usize, T: Copy>(
        __v: *mut VariantRefType,
    ) -> *mut __alt<IP, T>
    where
        AccessBase: GetAlt<NumType, RefType, CopyAssignmentRefType, IP, T, *mut ImplNumType, (), 0>,
    {
        <AccessBase as GetAlt<NumType, RefType, CopyAssignmentRefType, IP, T, *mut ImplNumType, (), 0>>::__get_alt(
            &raw mut (*__v).__impl,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_monostate_variant_ref<const IP: usize, T: Copy>(__v: *mut VariantUsize) -> *mut __alt<IP, T>
    where
        AccessBase: GetAlt_28<IP, T>,
    {
        <AccessBase as GetAlt_28<IP, T>>::__get_alt(&raw mut (*__v).__impl)
    }
}

pub trait GetAlt_2<T, const IP: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp) -> *const __alt<IP, U>;
}

pub trait GetAlt_3<T, const IP: usize, U, _Vp, V, W, const N: i32>: Sized {
    unsafe fn __get_alt(__v: *mut T) -> *mut __alt<IP, U>;
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const IP: usize, Y: Copy>
    GetAlt_2<
        variant_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
        IP,
        Y,
        *const variant_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    > for __variant
where
    AccessBase: GetAlt_7<
            T,
            U,
            V,
            W,
            X,
            IP,
            Y,
            *const __impl_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const variant_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    ) -> *const __alt<IP, Y> {
        __variant::__get_alt_variant_2::<T, U, V, W, X, IP, Y>(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy> GetAlt_2<VariantCopyableAnyListTuple, N, T, *const VariantCopyableAnyListTuple>
    for __variant
where
    AccessBase: GetAlt_8<
            CopyableAny,
            tuple<ListCopyableAny>,
            tuple<ListString>,
            CopyAssignmentCopyableAnyListTuple,
            N,
            T,
            *const ImplCopyableAnyCopyableAnyListTuple,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const VariantCopyableAnyListTuple) -> *const __alt<N, T> {
        __variant::__get_alt_variant_3::<
            CopyableAny,
            tuple<ListCopyableAny>,
            tuple<ListString>,
            CopyAssignmentCopyableAnyListTuple,
            N,
            T,
        >(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy>
    GetAlt_2<variant<monostate, T, U, V>, N, W, *const variant<monostate, T, U, V>> for __variant
where
    AccessBase: GetAlt_8<monostate, T, U, V, N, W, *const __impl_2<monostate, T, U, V>>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const variant<monostate, T, U, V>) -> *const __alt<N, W> {
        __variant::__get_alt_variant_3::<monostate, T, U, V, N, W>(__v)
    }
}

impl<const N: usize, T: Copy> GetAlt_2<VariantTimedHistogramUpdate, N, T, *const VariantTimedHistogramUpdate>
    for __variant
where
    AccessBase: GetAlt_8<
            HistogramUpdate,
            TimedHistogramUpdate,
            StatsCounterUpdate,
            CopyAssignmentTriviallyAvailable<TraitsHistogramUpdate, BaseHistogramUpdate>,
            N,
            T,
            *const ImplHistogramUpdate,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const VariantTimedHistogramUpdate) -> *const __alt<N, T> {
        __variant::__get_alt_variant_3::<
            HistogramUpdate,
            TimedHistogramUpdate,
            StatsCounterUpdate,
            CopyAssignmentTriviallyAvailable<TraitsHistogramUpdate, BaseHistogramUpdate>,
            N,
            T,
        >(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_2<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        0,
        ElementOfImplCorpusType,
        *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> *const __alt<0, ElementOfImplCorpusType> {
        __variant::__get_alt_element_of_impl_corpus_type_variant_0(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy>
    GetAlt_2<
        variant_4<T, U, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
        IP,
        W,
        *const variant_4<T, U, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
    > for __variant
where
    AccessBase: GetAlt_17<
            T,
            U,
            V,
            IP,
            W,
            *const __impl<
                T,
                U,
                __copy_assignment<__traits_3<T, U>, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const variant_4<T, U, __copy_constructor<__traits_3<T, U>, __base_2<1, T, U, V>>>,
    ) -> *const __alt<IP, W> {
        __variant::__get_alt_variant_4::<T, U, V, IP, W>(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const IP: usize, T: Copy> GetAlt_2<VariantUsize, IP, T, *const VariantUsize> for __variant
where
    AccessBase: GetAlt_27<IP, T>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const VariantUsize) -> *const __alt<IP, T> {
        __variant::__get_alt_monostate_variant::<IP, T>(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const IP: usize, T: Copy>
    GetAlt_2<VariantElementOfImplCorpusTypeVariantTuple, IP, T, *const VariantElementOfImplCorpusTypeVariantTuple>
    for __variant
where
    AccessBase: GetAlt_18<
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            UnionElementOfImplCorpusTypeTuple0,
            IP,
            T,
            *const ImplElementOfImplCorpusTypeTuple,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const VariantElementOfImplCorpusTypeVariantTuple) -> *const __alt<IP, T> {
        __variant::__get_alt_element_of_impl_corpus_type_tuple_variant::<IP, T>(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_2<
        VariantTupleVariantTupleVariantTupleListTuple,
        0,
        tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
        *const VariantTupleVariantTupleVariantTupleListTuple,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *const AltElementOfImplCorpusTypeTupleVariantTupleListTuple {
        __variant::__get_alt_tuple_variant_tuple_list_tuple_variant_0(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const IP: usize, T: Copy>
    GetAlt_2<VariantElementOfImplCorpusTypeTupleTuple, IP, tuple<T>, *const VariantElementOfImplCorpusTypeTupleTuple>
    for __variant
where
    AccessBase: GetAlt_18<
            VariantElementOfImplCorpusTypeVariantTuple,
            tuple<tuple<usize>>,
            UnionElementOfImplCorpusTypeTupleVariantTuple,
            IP,
            tuple<T>,
            *const ImplElementOfImplCorpusTypeTupleVariantTuple,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const VariantElementOfImplCorpusTypeTupleTuple) -> *const __alt<IP, tuple<T>> {
        __variant::__get_alt_element_of_impl_corpus_type_tuple_variant_tuple_variant::<IP, T>(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const IP: usize, T: Copy> GetAlt_2<VariantStructType, IP, T, *const VariantStructType> for __variant
where
    AccessBase: GetAlt_8<FunctionType, StructType, ArrayType, CopyAssignmentStructType, IP, T, *const ImplFunctionType>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const VariantStructType) -> *const __alt<IP, T> {
        __variant::__get_alt_function_type_variant::<IP, T>(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const IP: usize, T: Copy> GetAlt_2<VariantRefType, IP, T, *const VariantRefType> for __variant
where
    AccessBase: GetAlt_6<NumType, RefType, UnionNumType, IP, T, *const ImplNumType>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const VariantRefType) -> *const __alt<IP, T> {
        __variant::__get_alt_num_type_variant::<IP, T>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy, X: Copy, X_2: Copy, Y: Copy>
    GetAlt_3<variant_2<T, U, V>, IP, W, X, X_2, Y, 0> for __variant
where
    AccessBase:
        GetAlt<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>, IP, W, X_2, Y, 0>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut variant_2<T, U, V>) -> *mut __alt<IP, W> {
        __variant::__get_alt::<T, U, V, IP, W, X_2, Y>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const IP: usize, Y: Copy, Z: Copy, T2: Copy>
    GetAlt_3<variant_3<T, U, V, W, X>, IP, Y, *mut variant_3<T, U, V, W, X>, Z, T2, 0> for __variant
where
    AccessBase: GetAlt_15<T, U, V, W, X, IP, Y, *mut __impl_3<T, U, V, W, X>, Z, T2>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut variant_3<T, U, V, W, X>) -> *mut __alt<IP, Y> {
        __variant::__get_alt_variant_ref::<T, U, V, W, X, IP, Y, Z, T2>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAlt_3<VariantCopyableAnyListTuple, 0, CopyableAny, *mut VariantCopyableAnyListTuple, (), (), 0> for __variant {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantCopyableAnyListTuple) -> *mut __alt<0, CopyableAny> {
        __variant::__get_alt_copyable_any(__v)
    }
}

impl
    GetAlt_3<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        0,
        ElementOfImplCorpusType,
        *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        (),
        (),
        0,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> *mut __alt<0, ElementOfImplCorpusType> {
        __variant::__get_alt_variant_ref_2::<
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeU8U8,
            CopyAssignmentElementOfImplCorpusTypeElementOfImplCorpusType,
            0,
            ElementOfImplCorpusType,
            UnionElementOfImplCorpusTypeElementOfImplCorpusType,
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeU8U8,
        >(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy>
    GetAlt_3<VariantCopyableAnyListTuple, N, tuple<list<T, allocator<T>>>, *mut VariantCopyableAnyListTuple, (), (), 0>
    for __variant
where
    AccessBase: GetAlt_16<
            ImplCopyableAnyCopyableAnyListTuple,
            N,
            tuple<list<T, allocator<T>>>,
            *mut ImplCopyableAnyCopyableAnyListTuple,
            (),
            0,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantCopyableAnyListTuple) -> *mut __alt<N, tuple<list<T, allocator<T>>>> {
        __variant::__get_alt_variant_ref_2::<
            CopyableAny,
            tuple<ListCopyableAny>,
            tuple<ListString>,
            CopyAssignmentCopyableAnyListTuple,
            N,
            tuple<list<T, allocator<T>>>,
            (),
            (),
            (),
        >(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy>
    GetAlt_3<VariantRegexpDFAEdge, N, vector<T, allocator<T>>, *mut VariantRegexpDFAEdge, (), (), 0> for __variant
where
    AccessBase: GetAlt_16<
            ImplMonostateRegexpDFAEdge,
            N,
            vector<T, allocator<T>>,
            *mut ImplMonostateRegexpDFAEdge,
            (),
            0,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantRegexpDFAEdge) -> *mut __alt<N, vector<T, allocator<T>>> {
        __variant::__get_alt_variant_ref_2::<
            monostate,
            VectorRegexpDFAEdgeAllocator,
            VectorASTNodeAllocator,
            CopyAssignmentRegexpDFAEdge,
            N,
            vector<T, allocator<T>>,
            (),
            (),
            (),
        >(__v)
    }
}

impl<T: Copy, U: Copy, const N: usize, V: Copy>
    GetAlt_3<
        variant<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
        N,
        V,
        *mut variant<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
        (),
        (),
        0,
    > for __variant
where
    AccessBase: GetAlt_16<
            __impl_2<
                T,
                U,
                *mut U,
                CopyAssignmentTriviallyAvailable<
                    __traits_2<T, U, *mut U>,
                    __base<
                        0,
                        T,
                        U,
                        *mut U,
                        UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                    >,
                >,
            >,
            N,
            V,
            *mut __impl_2<
                T,
                U,
                *mut U,
                CopyAssignmentTriviallyAvailable<
                    __traits_2<T, U, *mut U>,
                    __base<
                        0,
                        T,
                        U,
                        *mut U,
                        UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                    >,
                >,
            >,
            (),
            0,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut variant<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<N, V> {
        __variant::__get_alt_variant_ref_2::<
            T,
            U,
            *mut U,
            CopyAssignmentTriviallyAvailable<
                __traits_2<T, U, *mut U>,
                __base<
                    0,
                    T,
                    U,
                    *mut U,
                    UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                >,
            >,
            N,
            V,
            (),
            (),
            (),
        >(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy, X: Copy, X_2: Copy, Y: Copy, const N: i32>
    GetAlt_3<variant_4<T, U, V>, IP, W, X, X_2, Y, N> for __variant
where
    AccessBase: GetAlt<T, U, __copy_assignment<__traits_3<T, U>, V>, IP, W, X_2, Y, N>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut variant_4<T, U, V>) -> *mut __alt<IP, W> {
        __variant::__get_alt_2::<T, U, V, IP, W, X_2, Y, N>(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const IP: usize, T: Copy>
    GetAlt_3<
        VariantElementOfImplCorpusTypeVariantTuple,
        IP,
        T,
        *mut VariantElementOfImplCorpusTypeVariantTuple,
        (),
        (),
        0,
    > for __variant
where
    AccessBase: GetAlt<
            tuple<usize>,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            CopyAssignmentElementOfImplCorpusTypeVariantTuple,
            IP,
            T,
            *mut ImplElementOfImplCorpusTypeTuple,
            (),
            0,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantElementOfImplCorpusTypeVariantTuple) -> *mut __alt<IP, T> {
        __variant::__get_alt_element_of_impl_corpus_type_tuple_variant_ref::<IP, T>(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_3<
        VariantTupleVariantTupleVariantTupleListTuple,
        0,
        tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
        *mut VariantTupleVariantTupleVariantTupleListTuple,
        (),
        (),
        0,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *mut AltElementOfImplCorpusTypeTupleVariantTupleListTuple {
        __variant::__get_alt_variant_ref_3::<
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            0,
            tuple_2<
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            >,
            UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
            1,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        >(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy> GetAlt_3<VariantStructType, N, T, *mut VariantStructType, (), (), 0> for __variant
where
    AccessBase: GetAlt_16<ImplFunctionType, N, T, *mut ImplFunctionType, *mut UnionStructType, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantStructType) -> *mut __alt<N, T> {
        __variant::__get_alt_variant_ref_3::<
            FunctionType,
            StructType,
            ArrayType,
            UnionFunctionType,
            N,
            T,
            *mut UnionStructType,
            0,
            (),
            (),
        >(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const IP: usize, T: Copy>
    GetAlt_3<
        VariantElementOfImplCorpusTypeTupleTuple,
        IP,
        tuple<T>,
        *mut VariantElementOfImplCorpusTypeTupleTuple,
        (),
        (),
        0,
    > for __variant
where
    AccessBase: GetAlt<
            tuple<VariantElementOfImplCorpusTypeVariantTuple>,
            tuple<tuple<usize>>,
            CopyAssignmentElementOfImplCorpusTypeTupleTuple,
            IP,
            tuple<T>,
            *mut ImplElementOfImplCorpusTypeTupleVariantTuple,
            (),
            0,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantElementOfImplCorpusTypeTupleTuple) -> *mut __alt<IP, tuple<T>> {
        __variant::__get_alt_element_of_impl_corpus_type_tuple_variant_tuple_variant_ref::<IP, T>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy>
    GetAlt_3<VariantErr<T, U, V>, IP, W, VariantErr<T, U, V>, (), (), 0> for __variant
where
    AccessBase: GetAlt<
            Ok<T>,
            Err<U>,
            CopyAssignmentErr<T, U, V>,
            IP,
            W,
            __impl<Ok<T>, Err<U>, CopyAssignmentErr<T, U, V>>,
            V,
            1,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantErr<T, U, V>) -> *mut __alt<IP, W> {
        __variant::__get_alt_ok_variant::<T, U, V, IP, W>(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const IP: usize, T: Copy> GetAlt_3<VariantRefType, IP, T, *mut VariantRefType, (), (), 0> for __variant
where
    AccessBase: GetAlt<NumType, RefType, CopyAssignmentRefType, IP, T, *mut ImplNumType, (), 0>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantRefType) -> *mut __alt<IP, T> {
        __variant::__get_alt_num_type_variant_ref::<IP, T>(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_2<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        1,
        ElementOfImplCorpusType,
        *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const VariantElementOfImplCorpusTypeElementOfImplCorpusType) -> *const __alt<1, usize> {
        __variant::__get_alt_element_of_impl_corpus_type_variant_1(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_2<
        VariantTupleVariantTupleVariantTupleListTuple,
        1,
        tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        *const VariantTupleVariantTupleVariantTupleListTuple,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *const AltTupleVariantTupleVariantTupleListTuple {
        __variant::__get_alt_tuple_variant_tuple_list_tuple_variant_1(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_3<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        1,
        ElementOfImplCorpusType,
        *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        (),
        (),
        0,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType) -> *mut __alt<1, usize> {
        __variant::__get_alt_element_of_impl_corpus_type_variant_ref_1(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const IP: usize, T: Copy> GetAlt_3<VariantUsize, IP, T, *mut VariantUsize, (), (), 0> for __variant
where
    AccessBase: GetAlt_28<IP, T>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantUsize) -> *mut __alt<IP, T> {
        __variant::__get_alt_monostate_variant_ref::<IP, T>(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_3<
        VariantTupleVariantTupleVariantTupleListTuple,
        1,
        tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        *mut VariantTupleVariantTupleVariantTupleListTuple,
        (),
        (),
        0,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *mut AltTupleVariantTupleVariantTupleListTuple {
        __variant::__get_alt_tuple_variant_tuple_list_tuple_variant_ref_1(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_2<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        2,
        TupleElementOfImplCorpusTypeU8U8,
        *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> *const __alt<2, TupleElementOfImplCorpusTypeU8U8> {
        __variant::__get_alt_element_of_impl_corpus_type_variant_2(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_2<
        VariantTupleVariantTupleVariantTupleListTuple,
        2,
        TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        *const VariantTupleVariantTupleVariantTupleListTuple,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *const __alt<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
        __variant::__get_alt_tuple_variant_tuple_list_tuple_variant_2(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_3<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        2,
        TupleElementOfImplCorpusTypeU8U8,
        *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        (),
        (),
        0,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> *mut __alt<2, TupleElementOfImplCorpusTypeU8U8> {
        __variant::__get_alt_element_of_impl_corpus_type_variant_ref_2(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt_3<
        VariantTupleVariantTupleVariantTupleListTuple,
        2,
        TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        *mut VariantTupleVariantTupleVariantTupleListTuple,
        (),
        (),
        0,
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut VariantTupleVariantTupleVariantTupleListTuple,
    ) -> *mut __alt<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
        __variant::__get_alt_tuple_variant_tuple_list_tuple_variant_ref_2(__v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitationBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_dispatcher<const IS0: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_dispatcher_2<const IS0: usize> {
    pub _empty: u8,
}

impl __base_dispatcher<0> {
    #[inline]
    pub unsafe fn __dispatch_void_equal_to___convert_to_bool___value_visitor_move_0_2(
        __f: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const BaseMonostateCompareOperationHint,
        __vs_3: *const BaseMonostateCompareOperationHint,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<EqualToVoid>>,
            __alt<0, monostate>,
            __alt<0, monostate>,
            bool,
            *const __alt<0, monostate>,
            *const __alt<0, monostate>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            __f,
            *AccessBase::__get_alt_base_0_2::<
                0,
                monostate,
                CompareOperationHint,
                BinaryOperationHint,
                UnionMonostateCompareOperationHint,
            >(__vs),
            *AccessBase::__get_alt_base_0_2::<
                0,
                monostate,
                CompareOperationHint,
                BinaryOperationHint,
                UnionMonostateCompareOperationHint,
            >(__vs_3),
        )
    }
}

impl __base_dispatcher_2<0> {
    #[inline]
    pub unsafe fn __dispatch_0_base_ref_10(__f: *mut DestroyClosure<TraitsString>, __vs: *mut BaseString) {
        __invoke_destroy_closure_2::<basic_string<i8>>(
            __f,
            AccessBase::__get_alt::<Ok<basic_string<i8>>, Err<TemporalError>, UnionStringOk, *mut UnionStringOk>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_11(__f: *mut DestroyClosure<TraitsDuration>, __vs: *mut BaseDuration) {
        __invoke::<DestroyClosure<TraitsDuration>, *mut AltDuration, AltDuration, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<Ok<UniquePtrDuration>, Err<TemporalError>, UnionDuration, *mut UnionDuration>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_12(__f: *mut DestroyClosure<TraitsInstant>, __vs: *mut BaseInstant) {
        __invoke::<DestroyClosure<TraitsInstant>, *mut AltInstant, AltInstant, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<Ok<UniquePtrInstant>, Err<TemporalError>, UnionInstant, *mut UnionInstant>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_13(__f: *mut DestroyClosure<TraitsParsedDate>, __vs: *mut BaseParsedDate) {
        __invoke::<DestroyClosure<TraitsParsedDate>, *mut AltParsedDate, AltParsedDate, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<Ok<UniquePtrParsedDate>, Err<TemporalError>, UnionParsedDate, *mut UnionParsedDate>(
                __vs,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_14(
        __f: *mut DestroyClosure<TraitsParsedDateTime>,
        __vs: *mut BaseParsedDateTime,
    ) {
        __invoke::<DestroyClosure<TraitsParsedDateTime>, *mut AltParsedDateTime, AltParsedDateTime, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<
                Ok<UniquePtrParsedDateTime>,
                Err<TemporalError>,
                UnionParsedDateTime,
                *mut UnionParsedDateTime,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_15(
        __f: *mut DestroyClosure<TraitsParsedZonedDateTime>,
        __vs: *mut BaseParsedZonedDateTime,
    ) {
        __invoke::<
            DestroyClosure<TraitsParsedZonedDateTime>,
            *mut AltParsedZonedDateTime,
            AltParsedZonedDateTime,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt::<
                Ok<UniquePtrParsedZonedDateTime>,
                Err<TemporalError>,
                UnionParsedZonedDateTime,
                *mut UnionParsedZonedDateTime,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_16(__f: *mut DestroyClosure<TraitsPlainDate>, __vs: *mut BasePlainDate) {
        __invoke::<DestroyClosure<TraitsPlainDate>, *mut AltPlainDate, AltPlainDate, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<Ok<UniquePtrPlainDate>, Err<TemporalError>, UnionPlainDate, *mut UnionPlainDate>(
                __vs,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_17(
        __f: *mut DestroyClosure<TraitsPlainDateTime>,
        __vs: *mut BasePlainDateTime,
    ) {
        __invoke::<DestroyClosure<TraitsPlainDateTime>, *mut AltPlainDateTime, AltPlainDateTime, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<
                Ok<UniquePtrPlainDateTime>,
                Err<TemporalError>,
                UnionPlainDateTime,
                *mut UnionPlainDateTime,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_18(
        __f: *mut DestroyClosure<TraitsPlainMonthDay>,
        __vs: *mut BasePlainMonthDay,
    ) {
        __invoke::<DestroyClosure<TraitsPlainMonthDay>, *mut AltPlainMonthDay, AltPlainMonthDay, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<
                Ok<UniquePtrPlainMonthDay>,
                Err<TemporalError>,
                UnionPlainMonthDay,
                *mut UnionPlainMonthDay,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_19(__f: *mut DestroyClosure<TraitsPlainTime>, __vs: *mut BasePlainTime) {
        __invoke::<DestroyClosure<TraitsPlainTime>, *mut AltPlainTime, AltPlainTime, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<Ok<UniquePtrPlainTime>, Err<TemporalError>, UnionPlainTime, *mut UnionPlainTime>(
                __vs,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_20(
        __f: *mut DestroyClosure<TraitsPlainYearMonth>,
        __vs: *mut BasePlainYearMonth,
    ) {
        __invoke::<DestroyClosure<TraitsPlainYearMonth>, *mut AltPlainYearMonth, AltPlainYearMonth, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<
                Ok<UniquePtrPlainYearMonth>,
                Err<TemporalError>,
                UnionPlainYearMonth,
                *mut UnionPlainYearMonth,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_21(__f: *mut DestroyClosure<TraitsProvider>, __vs: *mut BaseProvider) {
        __invoke::<DestroyClosure<TraitsProvider>, *mut AltProvider, AltProvider, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<Ok<UniquePtrProvider>, Err<monostate>, UnionProvider, *mut UnionProvider>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_22(
        __f: *mut DestroyClosure<TraitsZonedDateTime>,
        __vs: *mut BaseZonedDateTime,
    ) {
        __invoke::<DestroyClosure<TraitsZonedDateTime>, *mut AltZonedDateTime, AltZonedDateTime, 0, 0, ()>(
            __f,
            AccessBase::__get_alt::<
                Ok<UniquePtrZonedDateTime>,
                Err<TemporalError>,
                UnionZonedDateTime,
                *mut UnionZonedDateTime,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_base_ref_23(
        __f: *mut DestroyClosure<TraitsOwnedRelativeTo>,
        __vs: *mut BaseOwnedRelativeTo,
    ) {
        __invoke_destroy_closure_2::<OwnedRelativeTo>(
            __f,
            AccessBase::__get_alt::<
                Ok<OwnedRelativeTo>,
                Err<TemporalError>,
                UnionOwnedRelativeTo,
                *mut UnionOwnedRelativeTo,
            >(__vs),
        );
    }
}

impl __base_dispatcher<1> {
    #[inline]
    pub unsafe fn __dispatch_void_equal_to___convert_to_bool___value_visitor_move_1_2(
        __f: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const BaseMonostateCompareOperationHint,
        __vs_3: *const BaseMonostateCompareOperationHint,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<EqualToVoid>>,
            __alt<1, CompareOperationHint>,
            __alt<1, CompareOperationHint>,
            bool,
            *const __alt<1, CompareOperationHint>,
            *const __alt<1, CompareOperationHint>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            __f,
            *AccessBase::__get_alt_base_1_2::<
                0,
                monostate,
                CompareOperationHint,
                BinaryOperationHint,
                UnionMonostateCompareOperationHint,
            >(__vs),
            *AccessBase::__get_alt_base_1_2::<
                0,
                monostate,
                CompareOperationHint,
                BinaryOperationHint,
                UnionMonostateCompareOperationHint,
            >(__vs_3),
        )
    }
}

impl __base_dispatcher_2<1> {
    #[inline]
    pub unsafe fn __dispatch_1_base_ref_10(__f: *mut DestroyClosure<TraitsString>, __vs: *mut BaseString) {}

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_11(__f: *mut DestroyClosure<TraitsDuration>, __vs: *mut BaseDuration) {}

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_12(__f: *mut DestroyClosure<TraitsInstant>, __vs: *mut BaseInstant) {}

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_13(__f: *mut DestroyClosure<TraitsParsedDate>, __vs: *mut BaseParsedDate) {}

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_14(
        __f: *mut DestroyClosure<TraitsParsedDateTime>,
        __vs: *mut BaseParsedDateTime,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_15(
        __f: *mut DestroyClosure<TraitsParsedZonedDateTime>,
        __vs: *mut BaseParsedZonedDateTime,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_16(__f: *mut DestroyClosure<TraitsPlainDate>, __vs: *mut BasePlainDate) {}

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_17(
        __f: *mut DestroyClosure<TraitsPlainDateTime>,
        __vs: *mut BasePlainDateTime,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_18(
        __f: *mut DestroyClosure<TraitsPlainMonthDay>,
        __vs: *mut BasePlainMonthDay,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_19(__f: *mut DestroyClosure<TraitsPlainTime>, __vs: *mut BasePlainTime) {}

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_20(
        __f: *mut DestroyClosure<TraitsPlainYearMonth>,
        __vs: *mut BasePlainYearMonth,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_21(__f: *mut DestroyClosure<TraitsProvider>, __vs: *mut BaseProvider) {}

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_22(
        __f: *mut DestroyClosure<TraitsZonedDateTime>,
        __vs: *mut BaseZonedDateTime,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_base_ref_23(
        __f: *mut DestroyClosure<TraitsOwnedRelativeTo>,
        __vs: *mut BaseOwnedRelativeTo,
    ) {
    }
}

impl __base_dispatcher<2> {
    #[inline]
    pub unsafe fn __dispatch_void_equal_to___convert_to_bool___value_visitor_move_2(
        __f: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const BaseMonostateCompareOperationHint,
        __vs_3: *const BaseMonostateCompareOperationHint,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<EqualToVoid>>,
            __alt<2, BinaryOperationHint>,
            __alt<2, BinaryOperationHint>,
            bool,
            *const __alt<2, BinaryOperationHint>,
            *const __alt<2, BinaryOperationHint>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            __f,
            *AccessBase::__get_alt_base_2_2::<
                0,
                monostate,
                CompareOperationHint,
                BinaryOperationHint,
                UnionMonostateCompareOperationHint,
            >(__vs),
            *AccessBase::__get_alt_base_2_2::<
                0,
                monostate,
                CompareOperationHint,
                BinaryOperationHint,
                UnionMonostateCompareOperationHint,
            >(__vs_3),
        )
    }
}

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_at_monostate___impl(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const ImplMonostateCompareOperationHint,
        __vs_4: *const ImplMonostateCompareOperationHint,
    ) -> bool {
        rt::known(*Farray3::index(VISIT_ALT_AT_FDIAGONAL.p(), __index))(
            __visitor,
            BaseMonostateCompareOperationHint::__as_base_const(
                &raw const (*__vs).base.base.base.base.base.base.base.base,
            ),
            BaseMonostateCompareOperationHint::__as_base_const(
                &raw const (*__vs_4).base.base.base.base.base.base.base.base,
            ),
        )
    }
}

pub static VISIT_ALT_AT_FDIAGONAL: rt::Const<Farray3> = rt::Const::new(Farray3 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_void_equal_to___convert_to_bool___value_visitor_move_0_2
                as unsafe fn(
                    *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
                    *const BaseMonostateCompareOperationHint,
                    *const BaseMonostateCompareOperationHint,
                ) -> bool,
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_void_equal_to___convert_to_bool___value_visitor_move_1_2
                as unsafe fn(
                    *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
                    *const BaseMonostateCompareOperationHint,
                    *const BaseMonostateCompareOperationHint,
                ) -> bool,
        ),
        Some(
            __base_dispatcher::<2>::__dispatch_void_equal_to___convert_to_bool___value_visitor_move_2
                as unsafe fn(
                    *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
                    *const BaseMonostateCompareOperationHint,
                    *const BaseMonostateCompareOperationHint,
                ) -> bool,
        ),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_string(
        __visitor: *mut DestroyClosure<TraitsString>,
        __vs: *mut __dtor<TraitsString, BaseString>,
    ) {
        rt::known(*Self::__at::<TraitsString, BaseString, 2>(
            VISIT_ALT_FMATRIX_STRING.p(),
            BaseString::index(__vs as *const BaseString),
        ))(__visitor, BaseString::__as_base(__vs as *mut BaseString));
    }

    #[inline]
    pub unsafe fn __visit_alt_duration(
        __visitor: *mut DestroyClosure<TraitsDuration>,
        __vs: *mut __dtor<TraitsDuration, BaseDuration>,
    ) {
        rt::known(*Self::__at::<TraitsDuration, BaseDuration, 2>(
            VISIT_ALT_FMATRIX_DURATION.p(),
            BaseDuration::index(__vs as *const BaseDuration),
        ))(__visitor, BaseDuration::__as_base(__vs as *mut BaseDuration));
    }

    #[inline]
    pub unsafe fn __visit_alt_instant(
        __visitor: *mut DestroyClosure<TraitsInstant>,
        __vs: *mut __dtor<TraitsInstant, BaseInstant>,
    ) {
        rt::known(*Self::__at::<TraitsInstant, BaseInstant, 2>(
            VISIT_ALT_FMATRIX_INSTANT.p(),
            BaseInstant::index(__vs as *const BaseInstant),
        ))(__visitor, BaseInstant::__as_base(__vs as *mut BaseInstant));
    }

    #[inline]
    pub unsafe fn __visit_alt_parsed_date(
        __visitor: *mut DestroyClosure<TraitsParsedDate>,
        __vs: *mut __dtor<TraitsParsedDate, BaseParsedDate>,
    ) {
        rt::known(*Self::__at::<TraitsParsedDate, BaseParsedDate, 2>(
            VISIT_ALT_FMATRIX_PARSED_DATE.p(),
            BaseParsedDate::index(__vs as *const BaseParsedDate),
        ))(__visitor, BaseParsedDate::__as_base(__vs as *mut BaseParsedDate));
    }

    #[inline]
    pub unsafe fn __visit_alt_parsed_date_time(
        __visitor: *mut DestroyClosure<TraitsParsedDateTime>,
        __vs: *mut __dtor<TraitsParsedDateTime, BaseParsedDateTime>,
    ) {
        rt::known(*Self::__at::<TraitsParsedDateTime, BaseParsedDateTime, 2>(
            VISIT_ALT_FMATRIX_PARSED_DATE_TIME.p(),
            BaseParsedDateTime::index(__vs as *const BaseParsedDateTime),
        ))(__visitor, BaseParsedDateTime::__as_base(__vs as *mut BaseParsedDateTime));
    }

    #[inline]
    pub unsafe fn __visit_alt_parsed_zoned_date_time(
        __visitor: *mut DestroyClosure<TraitsParsedZonedDateTime>,
        __vs: *mut __dtor<TraitsParsedZonedDateTime, BaseParsedZonedDateTime>,
    ) {
        rt::known(*Self::__at::<TraitsParsedZonedDateTime, BaseParsedZonedDateTime, 2>(
            VISIT_ALT_FMATRIX_PARSED_ZONED_DATE_TIME.p(),
            BaseParsedZonedDateTime::index(__vs as *const BaseParsedZonedDateTime),
        ))(__visitor, BaseParsedZonedDateTime::__as_base(__vs as *mut BaseParsedZonedDateTime));
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_date(
        __visitor: *mut DestroyClosure<TraitsPlainDate>,
        __vs: *mut __dtor<TraitsPlainDate, BasePlainDate>,
    ) {
        rt::known(*Self::__at::<TraitsPlainDate, BasePlainDate, 2>(
            VISIT_ALT_FMATRIX_PLAIN_DATE.p(),
            BasePlainDate::index(__vs as *const BasePlainDate),
        ))(__visitor, BasePlainDate::__as_base(__vs as *mut BasePlainDate));
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_date_time(
        __visitor: *mut DestroyClosure<TraitsPlainDateTime>,
        __vs: *mut __dtor<TraitsPlainDateTime, BasePlainDateTime>,
    ) {
        rt::known(*Self::__at::<TraitsPlainDateTime, BasePlainDateTime, 2>(
            VISIT_ALT_FMATRIX_PLAIN_DATE_TIME.p(),
            BasePlainDateTime::index(__vs as *const BasePlainDateTime),
        ))(__visitor, BasePlainDateTime::__as_base(__vs as *mut BasePlainDateTime));
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_month_day(
        __visitor: *mut DestroyClosure<TraitsPlainMonthDay>,
        __vs: *mut __dtor<TraitsPlainMonthDay, BasePlainMonthDay>,
    ) {
        rt::known(*Self::__at::<TraitsPlainMonthDay, BasePlainMonthDay, 2>(
            VISIT_ALT_FMATRIX_PLAIN_MONTH_DAY.p(),
            BasePlainMonthDay::index(__vs as *const BasePlainMonthDay),
        ))(__visitor, BasePlainMonthDay::__as_base(__vs as *mut BasePlainMonthDay));
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_time(
        __visitor: *mut DestroyClosure<TraitsPlainTime>,
        __vs: *mut __dtor<TraitsPlainTime, BasePlainTime>,
    ) {
        rt::known(*Self::__at::<TraitsPlainTime, BasePlainTime, 2>(
            VISIT_ALT_FMATRIX_PLAIN_TIME.p(),
            BasePlainTime::index(__vs as *const BasePlainTime),
        ))(__visitor, BasePlainTime::__as_base(__vs as *mut BasePlainTime));
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_year_month(
        __visitor: *mut DestroyClosure<TraitsPlainYearMonth>,
        __vs: *mut __dtor<TraitsPlainYearMonth, BasePlainYearMonth>,
    ) {
        rt::known(*Self::__at::<TraitsPlainYearMonth, BasePlainYearMonth, 2>(
            VISIT_ALT_FMATRIX_PLAIN_YEAR_MONTH.p(),
            BasePlainYearMonth::index(__vs as *const BasePlainYearMonth),
        ))(__visitor, BasePlainYearMonth::__as_base(__vs as *mut BasePlainYearMonth));
    }

    #[inline]
    pub unsafe fn __visit_alt_provider(
        __visitor: *mut DestroyClosure<TraitsProvider>,
        __vs: *mut __dtor<TraitsProvider, BaseProvider>,
    ) {
        rt::known(*Self::__at::<TraitsProvider, BaseProvider, 2>(
            VISIT_ALT_FMATRIX_PROVIDER.p(),
            BaseProvider::index(__vs as *const BaseProvider),
        ))(__visitor, BaseProvider::__as_base(__vs as *mut BaseProvider));
    }

    #[inline]
    pub unsafe fn __visit_alt_zoned_date_time(
        __visitor: *mut DestroyClosure<TraitsZonedDateTime>,
        __vs: *mut __dtor<TraitsZonedDateTime, BaseZonedDateTime>,
    ) {
        rt::known(*Self::__at::<TraitsZonedDateTime, BaseZonedDateTime, 2>(
            VISIT_ALT_FMATRIX_ZONED_DATE_TIME.p(),
            BaseZonedDateTime::index(__vs as *const BaseZonedDateTime),
        ))(__visitor, BaseZonedDateTime::__as_base(__vs as *mut BaseZonedDateTime));
    }

    #[inline]
    pub unsafe fn __visit_alt_owned_relative_to(
        __visitor: *mut DestroyClosure<TraitsOwnedRelativeTo>,
        __vs: *mut __dtor<TraitsOwnedRelativeTo, BaseOwnedRelativeTo>,
    ) {
        rt::known(*Self::__at::<TraitsOwnedRelativeTo, BaseOwnedRelativeTo, 2>(
            VISIT_ALT_FMATRIX_OWNED_RELATIVE_TO.p(),
            BaseOwnedRelativeTo::index(__vs as *const BaseOwnedRelativeTo),
        ))(__visitor, BaseOwnedRelativeTo::__as_base(__vs as *mut BaseOwnedRelativeTo));
    }
}

pub static VISIT_ALT_FMATRIX_PARSED_DATE: rt::Const<Farray2_8> = rt::Const::new(Farray2_8 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_13
                as unsafe fn(*mut DestroyClosure<TraitsParsedDate>, *mut BaseParsedDate),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_13
                as unsafe fn(*mut DestroyClosure<TraitsParsedDate>, *mut BaseParsedDate),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_TIME: rt::Const<Farray2_14> = rt::Const::new(Farray2_14 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_19
                as unsafe fn(*mut DestroyClosure<TraitsPlainTime>, *mut BasePlainTime),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_19
                as unsafe fn(*mut DestroyClosure<TraitsPlainTime>, *mut BasePlainTime),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PROVIDER: rt::Const<Farray2_16> = rt::Const::new(Farray2_16 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_21
                as unsafe fn(*mut DestroyClosure<TraitsProvider>, *mut BaseProvider),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_21
                as unsafe fn(*mut DestroyClosure<TraitsProvider>, *mut BaseProvider),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_OWNED_RELATIVE_TO: rt::Const<Farray2_18> = rt::Const::new(Farray2_18 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_23
                as unsafe fn(*mut DestroyClosure<TraitsOwnedRelativeTo>, *mut BaseOwnedRelativeTo),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_23
                as unsafe fn(*mut DestroyClosure<TraitsOwnedRelativeTo>, *mut BaseOwnedRelativeTo),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_INSTANT: rt::Const<Farray2_7> = rt::Const::new(Farray2_7 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_12
                as unsafe fn(*mut DestroyClosure<TraitsInstant>, *mut BaseInstant),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_12
                as unsafe fn(*mut DestroyClosure<TraitsInstant>, *mut BaseInstant),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_MONTH_DAY: rt::Const<Farray2_13> = rt::Const::new(Farray2_13 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_18
                as unsafe fn(*mut DestroyClosure<TraitsPlainMonthDay>, *mut BasePlainMonthDay),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_18
                as unsafe fn(*mut DestroyClosure<TraitsPlainMonthDay>, *mut BasePlainMonthDay),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_DATE: rt::Const<Farray2_11> = rt::Const::new(Farray2_11 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_16
                as unsafe fn(*mut DestroyClosure<TraitsPlainDate>, *mut BasePlainDate),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_16
                as unsafe fn(*mut DestroyClosure<TraitsPlainDate>, *mut BasePlainDate),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PARSED_ZONED_DATE_TIME: rt::Const<Farray2_10> = rt::Const::new(Farray2_10 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_15
                as unsafe fn(*mut DestroyClosure<TraitsParsedZonedDateTime>, *mut BaseParsedZonedDateTime),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_15
                as unsafe fn(*mut DestroyClosure<TraitsParsedZonedDateTime>, *mut BaseParsedZonedDateTime),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_ZONED_DATE_TIME: rt::Const<Farray2_17> = rt::Const::new(Farray2_17 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_22
                as unsafe fn(*mut DestroyClosure<TraitsZonedDateTime>, *mut BaseZonedDateTime),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_22
                as unsafe fn(*mut DestroyClosure<TraitsZonedDateTime>, *mut BaseZonedDateTime),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PARSED_DATE_TIME: rt::Const<Farray2_9> = rt::Const::new(Farray2_9 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_14
                as unsafe fn(*mut DestroyClosure<TraitsParsedDateTime>, *mut BaseParsedDateTime),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_14
                as unsafe fn(*mut DestroyClosure<TraitsParsedDateTime>, *mut BaseParsedDateTime),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_YEAR_MONTH: rt::Const<Farray2_15> = rt::Const::new(Farray2_15 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_20
                as unsafe fn(*mut DestroyClosure<TraitsPlainYearMonth>, *mut BasePlainYearMonth),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_20
                as unsafe fn(*mut DestroyClosure<TraitsPlainYearMonth>, *mut BasePlainYearMonth),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_DATE_TIME: rt::Const<Farray2_12> = rt::Const::new(Farray2_12 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_17
                as unsafe fn(*mut DestroyClosure<TraitsPlainDateTime>, *mut BasePlainDateTime),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_17
                as unsafe fn(*mut DestroyClosure<TraitsPlainDateTime>, *mut BasePlainDateTime),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_DURATION: rt::Const<Farray2_6> = rt::Const::new(Farray2_6 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_11
                as unsafe fn(*mut DestroyClosure<TraitsDuration>, *mut BaseDuration),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_11
                as unsafe fn(*mut DestroyClosure<TraitsDuration>, *mut BaseDuration),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_STRING: rt::Const<Farray2_5> = rt::Const::new(Farray2_5 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_10
                as unsafe fn(*mut DestroyClosure<TraitsString>, *mut BaseString),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_10
                as unsafe fn(*mut DestroyClosure<TraitsString>, *mut BaseString),
        ),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __at<T: Copy, U: Copy, const NP: usize>(
        __elems: *const __farray<Option<unsafe fn(*mut DestroyClosure<T>, *mut U)>, NP>,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut DestroyClosure<T>, *mut U)> {
        __farray::<Option<unsafe fn(*mut DestroyClosure<T>, *mut U)>, NP>::index(__elems, __index)
    }
}

pub trait VisitAltAt_3<T, U, V, W, X, _Visitor>: Sized {
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut _Visitor,
        __vs: *const __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
    );
}

pub trait VisitAltAt_4<T, U, V, W, _Visitor>: Sized {
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut _Visitor,
        __vs: *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
    );
}

pub trait VisitAltAt<T, U, V, W, X, _Visitor>: Sized {
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut _Visitor,
        __vs: *mut __move_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
    );
}

pub trait VisitAltAt_2<T, U, V, W, _Visitor>: Sized {
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut _Visitor,
        __vs: *mut __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
    );
}

pub trait VisitAltAt_5<T, U, V, W, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut _Visitor,
        __vs: _Vs0,
        __vs_4: *mut __move_assignment<
            __traits_2<T, U, V>,
            __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        >,
    );
}

pub trait VisitAltAt_6<T, _Visitor>: Sized {
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut _Visitor,
        __vs: *const ImplI32String,
        __vs_4: *const ImplI32String,
    ) -> bool;
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt_3<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        UnionCopyableAny0CopyableAny,
        CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor,
        __vs: *const __copy_constructor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
    ) {
        VisitationBase::__visit_alt_at_copyable_any_traits_copy_constructor(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt_4<
        CopyableAny,
        tuple<ListCopyableAny>,
        tuple<ListString>,
        UnionCopyableAny0CopyableAnyListTuple,
        CtorGenericConstructClosureCopyableAnyList,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureCopyableAnyList,
        __vs: *const __copy_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    ) {
        VisitationBase::__visit_alt_at_copyable_any_traits_copy_constructor_2(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt_3<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        VectorWasmType,
        UnionElementOfImplCorpusTypeI8U8,
        CtorGenericConstructClosureU8,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureU8,
        __vs: *const __copy_constructor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
    ) {
        VisitationBase::__visit_alt_at_element_of_impl_corpus_type_traits_copy_constructor(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt_3<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        VectorU16Allocator,
        UnionElementOfImplCorpusTypeI8U16,
        CtorGenericConstructClosureU16,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureU16,
        __vs: *const __copy_constructor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
    ) {
        VisitationBase::__visit_alt_at_element_of_impl_corpus_type_traits_copy_constructor_2(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt_4<
        monostate,
        VectorRegexpDFAEdgeAllocator,
        VectorASTNodeAllocator,
        UnionMonostateRegexpDFAEdge,
        CtorGenericConstructClosureRegexpDFAEdge,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureRegexpDFAEdge,
        __vs: *const __copy_constructor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
    ) {
        VisitationBase::__visit_alt_at_monostate___traits___copy_constructor(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl VisitAltAt_4<FunctionType, StructType, ArrayType, UnionFunctionType, CtorGenericConstructClosureFunctionType>
    for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureFunctionType,
        __vs: *const __copy_constructor<TraitsFunctionType, BaseFunctionType>,
    ) {
        VisitationBase::__visit_alt_at_function_type_traits_copy_constructor(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        UnionCopyableAny0CopyableAny,
        CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor,
        __vs: *mut __move_constructor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
    ) {
        VisitationBase::__visit_alt_at_copyable_any_traits_move_constructor(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt_2<
        CopyableAny,
        tuple<ListCopyableAny>,
        tuple<ListString>,
        UnionCopyableAny0CopyableAnyListTuple,
        CtorGenericConstructClosureCopyableAnyListTuple,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureCopyableAnyListTuple,
        __vs: *mut __move_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    ) {
        VisitationBase::__visit_alt_at_copyable_any_traits_move_constructor_2(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        VectorWasmType,
        UnionElementOfImplCorpusTypeI8U8,
        CtorGenericConstructClosureI8U8,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureI8U8,
        __vs: *mut __move_constructor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
    ) {
        VisitationBase::__visit_alt_at_element_of_impl_corpus_type_traits_move_constructor(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        VectorU16Allocator,
        UnionElementOfImplCorpusTypeI8U16,
        CtorGenericConstructClosureI8U16,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureI8U16,
        __vs: *mut __move_constructor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
    ) {
        VisitationBase::__visit_alt_at_element_of_impl_corpus_type_traits_move_constructor_2(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt_2<
        monostate,
        VectorRegexpDFAEdgeAllocator,
        VectorASTNodeAllocator,
        UnionMonostateRegexpDFAEdge,
        CtorGenericConstructClosureRegexpDFAEdgeVector,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureRegexpDFAEdgeVector,
        __vs: *mut __move_constructor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
    ) {
        VisitationBase::__visit_alt_at_monostate___traits___move_constructor(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt_2<
        tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
        tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
        __vs: *mut __move_constructor<
            TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        >,
    ) {
        VisitationBase::__visit_alt_at_tuple(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl VisitAltAt_2<FunctionType, StructType, ArrayType, UnionFunctionType, CtorGenericConstructClosureStructType>
    for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut CtorGenericConstructClosureStructType,
        __vs: *mut __move_constructor<TraitsFunctionType, BaseFunctionType>,
    ) {
        VisitationBase::__visit_alt_at_function_type_traits_move_constructor(__index, __visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt_5<
        monostate,
        VectorRegexpDFAEdgeAllocator,
        VectorASTNodeAllocator,
        UnionMonostateRegexpDFAEdge,
        AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
        *mut AssignmentMonostateRegexpDFAEdge,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut AssignmentGenericAssignClosureMonostateTraitsMoveAssignment,
        __vs: *mut AssignmentMonostateRegexpDFAEdge,
        __vs_4: *mut MoveAssignmentMonostateRegexpDFAEdge,
    ) {
        VisitationBase::__visit_alt_at_monostate___traits___assignment_ref_monostate___traits___move_assignment(
            __index, __visitor, __vs, __vs_4,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAltAt_5<
        FunctionType,
        StructType,
        ArrayType,
        UnionFunctionType,
        AssignmentGenericAssignClosureFunctionType,
        *mut AssignmentFunctionType,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut AssignmentGenericAssignClosureFunctionType,
        __vs: *mut AssignmentFunctionType,
        __vs_4: *mut MoveAssignmentFunctionType,
    ) {
        VisitationBase::__visit_alt_at_function_type_traits_assignment_ref(__index, __visitor, __vs, __vs_4)
    }
}

#[cfg(feature = "fuzzers")]
impl VisitAltAt_6<EqualToVoid, __value_visitor<__convert_to_bool<EqualToVoid>>> for VisitationBase {
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const ImplI32String,
        __vs_4: *const ImplI32String,
    ) -> bool {
        VisitationBase::__visit_alt_at_i32_void_equal_to___convert_to_bool___value_visitor(
            __index, __visitor, __vs, __vs_4,
        )
    }
}

#[cfg(feature = "fuzzers")]
impl VisitAltAt_6<not_equal_to, __value_visitor<__convert_to_bool<not_equal_to>>> for VisitationBase {
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<not_equal_to>>,
        __vs: *const ImplI32String,
        __vs_4: *const ImplI32String,
    ) -> bool {
        VisitationBase::__visit_alt_at_i32_void_not_equal_to___convert_to_bool___value_visitor(
            __index, __visitor, __vs, __vs_4,
        )
    }
}

pub trait VisitAlt<T, U, V, W, X, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt(__visitor: *mut _Visitor, __vs: _Vs0);
}

pub trait VisitAlt_2<T, U, V, W, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt(__visitor: *mut _Visitor, __vs: _Vs0);
}

pub trait VisitAlt_3<T, U, V, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt(__visitor: *mut _Visitor, __vs: _Vs0);
}

#[cfg(feature = "unittests")]
impl
    VisitAlt<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        UnionCopyableAny0CopyableAny,
        DestroyClosure<TraitsCopyableAnyCopyableAny>,
        *mut __dtor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsCopyableAnyCopyableAny>,
        __vs: *mut __dtor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
    ) {
        VisitationBase::__visit_alt_copyable_any(__visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAlt_2<
        CopyableAny,
        tuple<ListCopyableAny>,
        tuple<ListString>,
        UnionCopyableAny0CopyableAnyListTuple,
        DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
        *mut __dtor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsCopyableAnyCopyableAnyListTuple>,
        __vs: *mut __dtor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    ) {
        VisitationBase::__visit_alt_copyable_any_2(__visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAlt<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        VectorWasmType,
        UnionElementOfImplCorpusTypeI8U8,
        DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
        *mut __dtor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU8>,
        __vs: *mut __dtor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
    ) {
        VisitationBase::__visit_alt_element_of_impl_corpus_type(__visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAlt<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        VectorU16Allocator,
        UnionElementOfImplCorpusTypeI8U16,
        DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
        *mut __dtor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsElementOfImplCorpusTypeU16>,
        __vs: *mut __dtor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
    ) {
        VisitationBase::__visit_alt_element_of_impl_corpus_type_2(__visitor, __vs)
    }
}

#[cfg(feature = "fuzzers")]
impl
    VisitAlt_3<
        i32,
        basic_string<i8>,
        UnionI32String,
        DestroyClosure<TraitsI32String>,
        *mut __dtor<TraitsI32String, BaseI32Available>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsI32String>,
        __vs: *mut __dtor<TraitsI32String, BaseI32Available>,
    ) {
        VisitationBase::__visit_alt_i32(__visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAlt_2<
        monostate,
        VectorRegexpDFAEdgeAllocator,
        VectorASTNodeAllocator,
        UnionMonostateRegexpDFAEdge,
        DestroyClosure<TraitsMonostateRegexpDFAEdge>,
        *mut __dtor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsMonostateRegexpDFAEdge>,
        __vs: *mut __dtor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
    ) {
        VisitationBase::__visit_alt_monostate(__visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAlt_2<
        tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
        tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
        DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
        *mut __dtor<
            TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        >,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
        __vs: *mut __dtor<
            TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
            BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
        >,
    ) {
        VisitationBase::__visit_alt_variant(__visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAlt_3<
        tuple_2<ListVariant, ElementOfImplCorpusType>,
        tuple_2<ListVariant, ElementOfImplCorpusType>,
        UnionTupleListTupleVariantTupleListTuple0,
        DestroyClosure<TraitsTuple>,
        *mut __dtor<TraitsTuple, BaseTuple>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(__visitor: *mut DestroyClosure<TraitsTuple>, __vs: *mut __dtor<TraitsTuple, BaseTuple>) {
        VisitationBase::__visit_alt_variant_2(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<basic_string<i8>>,
        Err<TemporalError>,
        UnionStringOk,
        DestroyClosure<TraitsString>,
        *mut __dtor<TraitsString, BaseString>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(__visitor: *mut DestroyClosure<TraitsString>, __vs: *mut __dtor<TraitsString, BaseString>) {
        VisitationBase::__visit_alt_string(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrDuration>,
        Err<TemporalError>,
        UnionDuration,
        DestroyClosure<TraitsDuration>,
        *mut __dtor<TraitsDuration, BaseDuration>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsDuration>,
        __vs: *mut __dtor<TraitsDuration, BaseDuration>,
    ) {
        VisitationBase::__visit_alt_duration(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrInstant>,
        Err<TemporalError>,
        UnionInstant,
        DestroyClosure<TraitsInstant>,
        *mut __dtor<TraitsInstant, BaseInstant>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsInstant>,
        __vs: *mut __dtor<TraitsInstant, BaseInstant>,
    ) {
        VisitationBase::__visit_alt_instant(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrParsedDate>,
        Err<TemporalError>,
        UnionParsedDate,
        DestroyClosure<TraitsParsedDate>,
        *mut __dtor<TraitsParsedDate, BaseParsedDate>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsParsedDate>,
        __vs: *mut __dtor<TraitsParsedDate, BaseParsedDate>,
    ) {
        VisitationBase::__visit_alt_parsed_date(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrParsedDateTime>,
        Err<TemporalError>,
        UnionParsedDateTime,
        DestroyClosure<TraitsParsedDateTime>,
        *mut __dtor<TraitsParsedDateTime, BaseParsedDateTime>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsParsedDateTime>,
        __vs: *mut __dtor<TraitsParsedDateTime, BaseParsedDateTime>,
    ) {
        VisitationBase::__visit_alt_parsed_date_time(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrParsedZonedDateTime>,
        Err<TemporalError>,
        UnionParsedZonedDateTime,
        DestroyClosure<TraitsParsedZonedDateTime>,
        *mut __dtor<TraitsParsedZonedDateTime, BaseParsedZonedDateTime>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsParsedZonedDateTime>,
        __vs: *mut __dtor<TraitsParsedZonedDateTime, BaseParsedZonedDateTime>,
    ) {
        VisitationBase::__visit_alt_parsed_zoned_date_time(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrPlainDate>,
        Err<TemporalError>,
        UnionPlainDate,
        DestroyClosure<TraitsPlainDate>,
        *mut __dtor<TraitsPlainDate, BasePlainDate>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsPlainDate>,
        __vs: *mut __dtor<TraitsPlainDate, BasePlainDate>,
    ) {
        VisitationBase::__visit_alt_plain_date(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrPlainDateTime>,
        Err<TemporalError>,
        UnionPlainDateTime,
        DestroyClosure<TraitsPlainDateTime>,
        *mut __dtor<TraitsPlainDateTime, BasePlainDateTime>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsPlainDateTime>,
        __vs: *mut __dtor<TraitsPlainDateTime, BasePlainDateTime>,
    ) {
        VisitationBase::__visit_alt_plain_date_time(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrPlainMonthDay>,
        Err<TemporalError>,
        UnionPlainMonthDay,
        DestroyClosure<TraitsPlainMonthDay>,
        *mut __dtor<TraitsPlainMonthDay, BasePlainMonthDay>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsPlainMonthDay>,
        __vs: *mut __dtor<TraitsPlainMonthDay, BasePlainMonthDay>,
    ) {
        VisitationBase::__visit_alt_plain_month_day(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrPlainTime>,
        Err<TemporalError>,
        UnionPlainTime,
        DestroyClosure<TraitsPlainTime>,
        *mut __dtor<TraitsPlainTime, BasePlainTime>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsPlainTime>,
        __vs: *mut __dtor<TraitsPlainTime, BasePlainTime>,
    ) {
        VisitationBase::__visit_alt_plain_time(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrPlainYearMonth>,
        Err<TemporalError>,
        UnionPlainYearMonth,
        DestroyClosure<TraitsPlainYearMonth>,
        *mut __dtor<TraitsPlainYearMonth, BasePlainYearMonth>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsPlainYearMonth>,
        __vs: *mut __dtor<TraitsPlainYearMonth, BasePlainYearMonth>,
    ) {
        VisitationBase::__visit_alt_plain_year_month(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrProvider>,
        Err<monostate>,
        UnionProvider,
        DestroyClosure<TraitsProvider>,
        *mut __dtor<TraitsProvider, BaseProvider>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsProvider>,
        __vs: *mut __dtor<TraitsProvider, BaseProvider>,
    ) {
        VisitationBase::__visit_alt_provider(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<UniquePtrZonedDateTime>,
        Err<TemporalError>,
        UnionZonedDateTime,
        DestroyClosure<TraitsZonedDateTime>,
        *mut __dtor<TraitsZonedDateTime, BaseZonedDateTime>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsZonedDateTime>,
        __vs: *mut __dtor<TraitsZonedDateTime, BaseZonedDateTime>,
    ) {
        VisitationBase::__visit_alt_zoned_date_time(__visitor, __vs)
    }
}

impl
    VisitAlt_3<
        Ok<OwnedRelativeTo>,
        Err<TemporalError>,
        UnionOwnedRelativeTo,
        DestroyClosure<TraitsOwnedRelativeTo>,
        *mut __dtor<TraitsOwnedRelativeTo, BaseOwnedRelativeTo>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsOwnedRelativeTo>,
        __vs: *mut __dtor<TraitsOwnedRelativeTo, BaseOwnedRelativeTo>,
    ) {
        VisitationBase::__visit_alt_owned_relative_to(__visitor, __vs)
    }
}

#[cfg(feature = "unittests")]
impl
    VisitAlt_2<
        FunctionType,
        StructType,
        ArrayType,
        UnionFunctionType,
        DestroyClosure<TraitsFunctionType>,
        *mut __dtor<TraitsFunctionType, BaseFunctionType>,
    > for VisitationBase
{
    #[inline(always)]
    unsafe fn __visit_alt(
        __visitor: *mut DestroyClosure<TraitsFunctionType>,
        __vs: *mut __dtor<TraitsFunctionType, BaseFunctionType>,
    ) {
        VisitationBase::__visit_alt_function_type(__visitor, __vs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitationVariant {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __value_visitor<_Visitor> {
    pub __visitor: *mut _Visitor,
}

impl<T: Copy> __value_visitor<__convert_to_bool<T>> {
    #[inline]
    pub unsafe fn call<const N: usize, U: Copy>(this: *const Self, __alts: __alt<N, U>, __alts_2: __alt<N, U>) -> bool
    where
        __convert_to_bool<T>: Invoke_8<U, *const U>,
    {
        <__convert_to_bool<T> as Invoke_8<U, *const U>>::__invoke(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }

    #[inline]
    pub unsafe fn call_2(
        this: *const Self,
        __alts: *const AltStringBasicString1,
        __alts_2: *const AltStringBasicString1,
    ) -> bool
    where
        __convert_to_bool<T>: Invoke_15,
    {
        <__convert_to_bool<T> as Invoke_15>::__invoke(
            *(*this).__visitor,
            &raw const (*__alts).__value,
            &raw const (*__alts_2).__value,
        )
    }
}

impl VisitationVariant {
    #[inline]
    pub unsafe fn __visit_alt_at<T: Copy>(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<T>>,
        __vs: *const VariantString,
        __vs_4: *const VariantString,
    ) -> bool
    where
        VisitationBase: VisitAltAt_6<T, __value_visitor<__convert_to_bool<T>>>,
    {
        <VisitationBase as VisitAltAt_6<T, __value_visitor<__convert_to_bool<T>>>>::__visit_alt_at(
            __index,
            __visitor,
            &raw const (*__vs).__impl,
            &raw const (*__vs_4).__impl,
        )
    }

    #[inline]
    pub unsafe fn __visit_value_at<T: Copy, U: Copy>(
        __index: usize,
        __visitor: *mut __convert_to_bool<T>,
        __vs: *const U,
        __vs_4: *const U,
    ) -> bool
    where
        Self: VisitAltAt_7<T, U, __value_visitor<__convert_to_bool<T>>, *const U>,
    {
        <Self as VisitAltAt_7<T, U, __value_visitor<__convert_to_bool<T>>, *const U>>::__visit_alt_at(
            __index,
            &mut Self::__make_value_visitor::<T>(__visitor),
            __vs,
            __vs_4,
        )
    }

    #[inline]
    pub unsafe fn __make_value_visitor<T: Copy>(
        __visitor: *mut __convert_to_bool<T>,
    ) -> __value_visitor<__convert_to_bool<T>> {
        __value_visitor::<__convert_to_bool<T>> { __visitor }
    }

    #[inline]
    pub unsafe fn __visit_alt_at_void(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const VariantCompareOperationHint,
        __vs_4: *const VariantCompareOperationHint,
    ) -> bool {
        VisitationBase::__visit_alt_at_monostate___impl(
            __index,
            __visitor,
            &raw const (*__vs).__impl,
            &raw const (*__vs_4).__impl,
        )
    }
}

pub trait VisitAltAt_7<T, U, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt_at(__index: usize, __visitor: *mut _Visitor, __vs: _Vs0, __vs_4: _Vs0) -> bool;
}

impl<T: Copy> VisitAltAt_7<T, VariantString, __value_visitor<__convert_to_bool<T>>, *const VariantString>
    for VisitationVariant
where
    VisitationBase: VisitAltAt_6<T, __value_visitor<__convert_to_bool<T>>>,
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<T>>,
        __vs: *const VariantString,
        __vs_4: *const VariantString,
    ) -> bool {
        VisitationVariant::__visit_alt_at::<T>(__index, __visitor, __vs, __vs_4)
    }
}

impl
    VisitAltAt_7<
        EqualToVoid,
        VariantCompareOperationHint,
        __value_visitor<__convert_to_bool<EqualToVoid>>,
        *const VariantCompareOperationHint,
    > for VisitationVariant
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const VariantCompareOperationHint,
        __vs_4: *const VariantCompareOperationHint,
    ) -> bool {
        VisitationVariant::__visit_alt_at_void(__index, __visitor, __vs, __vs_4)
    }
}

impl<const N: usize, U: Copy, T: Copy>
    Call<__alt<N, U>, __alt<N, U>, bool, *const __alt<N, U>, *const __alt<N, U>, 0, 0, 0, 0, 0, 0>
    for __value_visitor<__convert_to_bool<T>>
where
    __convert_to_bool<T>: Invoke_8<U, *const U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __alts: __alt<N, U>, __alts_2: __alt<N, U>) -> bool {
        __value_visitor::<__convert_to_bool<T>>::call::<N, U>(this, __alts, __alts_2)
    }
}

impl<T: Copy>
    Call<
        *const AltStringBasicString1,
        *const AltStringBasicString1,
        bool,
        *const AltStringBasicString1,
        *const AltStringBasicString1,
        0,
        0,
        0,
        0,
        0,
        0,
    > for __value_visitor<__convert_to_bool<T>>
where
    __convert_to_bool<T>: Invoke_15,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __alts: *const AltStringBasicString1,
        __alts_2: *const AltStringBasicString1,
    ) -> bool {
        __value_visitor::<__convert_to_bool<T>>::call_2(this, __alts, __alts_2)
    }
}

// Adding semi-colons in macro expansions helps clang-format to do a better job.
// This macro is used to avoid compilation errors due to "stray" semi-colons.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt<const INDEX: usize, _Tp> {
    pub __value: _Tp,
}

impl<const INDEX: usize, _Tp: Copy> __alt<INDEX, _Tp> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        <_Tp as modules_fuzztest::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_t, __args: _Tp) -> Self { Self { __value: __args } }

    #[inline]
    pub unsafe fn new_2<T: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        Self { __value: <_Tp as modules_fuzztest::New<T, false, (), (), (), false>>::new(__args) }
    }

    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self, p1: in_place_t, __args: T)
    where
        _Tp: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_Tp as json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).__value,
            __args,
        );
    }

    #[inline]
    pub unsafe fn new_move(p1: in_place_t, __args: *mut _Tp) -> Self { Self { __value: *__args } }

    #[inline]
    pub unsafe fn new_3(p1: in_place_t, __args: *const _Tp) -> Self { Self { __value: *__args } }
}

pub type AltElementOfImplCorpusTypeTuple = __alt<0, tuple<usize>>;

#[cfg(feature = "unittests")]
pub type AltElementOfImplCorpusTypeTupleVariantTupleListTuple = __alt<
    0,
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

#[cfg(feature = "unittests")]
pub type AltTupleListTupleVariantTupleListTuple0 = __alt<0, tuple_2<ListVariant, ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
impl<const INDEX: usize> __alt<INDEX, tuple_2<ListVariant, ElementOfImplCorpusType>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        tuple_2::<ListVariant, ElementOfImplCorpusType>::destroy_4(&raw mut (*this).__value);
    }
}

#[cfg(feature = "unittests")]
pub type AltElementOfImplCorpusTypeTupleVariantTuple = __alt<0, tuple<VariantElementOfImplCorpusTypeVariantTuple>>;

pub type AltBool = __alt<0, Ok<bool>>;

pub type AltF64 = __alt<0, Ok<f64>>;

pub type AltIsize = __alt<0, Ok<isize>>;

pub type AltI8 = __alt<0, Ok<i8>>;

pub type AltStringOk = __alt<0, Ok<basic_string<i8>>>;

impl<T: Copy> __alt<0, Ok<T>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        Ok::<T>::destroy_2(&raw mut (*this).__value);
    }
}

pub type AltDuration = __alt<0, Ok<UniquePtrDuration>>;

pub type AltInstant = __alt<0, Ok<UniquePtrInstant>>;

pub type AltParsedDate = __alt<0, Ok<UniquePtrParsedDate>>;

pub type AltParsedDateTime = __alt<0, Ok<UniquePtrParsedDateTime>>;

pub type AltParsedZonedDateTime = __alt<0, Ok<UniquePtrParsedZonedDateTime>>;

pub type AltPlainDate = __alt<0, Ok<UniquePtrPlainDate>>;

pub type AltPlainDateTime = __alt<0, Ok<UniquePtrPlainDateTime>>;

pub type AltPlainMonthDay = __alt<0, Ok<UniquePtrPlainMonthDay>>;

pub type AltPlainTime = __alt<0, Ok<UniquePtrPlainTime>>;

pub type AltPlainYearMonth = __alt<0, Ok<UniquePtrPlainYearMonth>>;

pub type AltProvider = __alt<0, Ok<UniquePtrProvider>>;

pub type AltZonedDateTime = __alt<0, Ok<UniquePtrZonedDateTime>>;

pub type AltOwnedRelativeTo = __alt<0, Ok<OwnedRelativeTo>>;

pub type AltTimeZone = __alt<0, Ok<TimeZone>>;

pub type AltWasmModuleObject = __alt<0, Local<WasmModuleObject>>;

pub type AltPageIterator = __alt<0, PageIteratorImpl<NormalPage, *mut NormalPage>>;

pub type AltOptionMatchWildcard = __alt<0, OptionMatchWildcard<ChangeOpAssumption>>;

pub type AltOptionMatchWildcard_2 = __alt<0, OptionMatchWildcard<ChangeOpKind>>;

pub type AltOptionMatchWildcard_3 = __alt<0, OptionMatchWildcard<RegisterRepresentation>>;

pub type AltOptionMatchWildcard_4 = __alt<0, OptionMatchWildcard<WordBinopOpKind>>;

pub type AltOptionMatchWildcard_5 = __alt<0, OptionMatchWildcard<WordRepresentation>>;

pub type AltValueMatchWildcard = __alt<0, ValueMatchWildcard<FloatWithBits<32>>>;

pub type AltValueMatchWildcard_2 = __alt<0, ValueMatchWildcard<WordWithBits<32>>>;

pub type AltValueMatchWildcard_3 = __alt<0, ValueMatchWildcard<WordWithBits<64>>>;

impl<const INDEX: usize, T: Copy> __alt<INDEX, list<tuple<T>, allocator<tuple<T>>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        list::<tuple<T>, allocator<tuple<T>>>::destroy(&raw mut (*this).__value);
    }
}

pub type AltRegister = __alt<1, pair<Register, ValueKind>>;

pub type AltStringBasicString1 = __alt<1, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type AltCopyableAny = __alt<1, tuple<ListCopyableAny>>;

#[cfg(feature = "unittests")]
pub type AltTupleListTupleVariantTupleListTuple1 = __alt<1, tuple_2<ListVariant, ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type AltTupleVariantTupleVariantTupleListTuple =
    __alt<1, tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>;

pub type AltElementOfImplCorpusTypeTupleTuple = __alt<1, tuple<tuple<usize>>>;

pub type AltMonostate = __alt<1, Err<monostate>>;

pub type AltTemporalError = __alt<1, Err<TemporalError>>;

pub type AltValue = __alt<1, Local<Value>>;

pub type AltLargePageIterator = __alt<1, PageIteratorImpl<LargePage, *mut LargePage>>;

#[cfg(feature = "unittests")]
pub type AltStringTupleListTuple = __alt<2, tuple<ListString>>;

impl<const INDEX: usize, T: Copy> __alt<INDEX, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        vector::<T, allocator<T>>::destroy_2(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn construct_vector_ref(this: *mut Self, p1: in_place_t, __args: *mut vector<T, allocator<T>>)
    where
        vector<T, allocator<T>>:
            json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <vector<T, allocator<T>> as json_parser::ConstructCopy<
            *const vector<T, allocator<T>>,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            0,
        >>::construct_copy(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn from_in_place_t(p1: in_place_t) -> Self { Self { __value: vector::<T, allocator<T>>::new() } }
}

pub type AltStringBasicString3 = __alt<3, basic_string<i8>>;

impl __alt<2, *mut OpIndex> {
    #[inline]
    pub unsafe fn new_v_ptr_ref<T: Copy>(p1: in_place_t, __args: *mut V<T>) -> Self {
        Self { __value: __args as *mut OpIndex }
    }
}

pub trait New_13: Sized {
    unsafe fn new(p1: in_place_t) -> Self;
}

#[cfg(feature = "unittests")]
impl New_13 for __alt<0, monostate> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t) -> Self { __alt::<0, monostate>::from_0(p1) }
}

#[cfg(feature = "unittests")]
impl New_13 for __alt<2, f64> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t) -> Self { __alt::<2, f64>::from_2(p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_3<const DESTRUCTIBLE_TRAIT: i32, const INDEX: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTriviallyAvailable_2<const INDEX: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub __tail: UnionTriviallyAvailable_4<N, _Types1, M>,
    pub _of: std::marker::PhantomData<_Types0>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionTriviallyAvailable_2<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<INDEX, _Types0> { &raw const self.__tail as *mut __alt<INDEX, _Types0> }
}

pub type UnionI8 = UnionTriviallyAvailable_2<0, i8, ElementOfImplCorpusType, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTriviallyAvailable_3<const INDEX: usize, _Types0, _Types1, _Types2, T> {
    pub __tail: T,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    UnionTriviallyAvailable_3<INDEX, _Types0, _Types1, _Types2, T>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<INDEX, _Types0> { &raw const self.__tail as *mut __alt<INDEX, _Types0> }
}

pub type UnionElementOfImplCorpusTypeElementOfImplCorpusType = UnionTriviallyAvailable_3<
    0,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    UnionElementOfImplCorpusTypeElementOfImplCorpusTypeTuple,
>;

pub trait New<const N: usize, T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, __args: T) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTriviallyAvailable<const INDEX: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub __head: __alt<INDEX, _Types0>,
    pub _of: std::marker::PhantomData<_Types1>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionTriviallyAvailable<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionTriviallyAvailable_4<N, _Types1, M> {
        &raw const self.__head as *mut UnionTriviallyAvailable_4<N, _Types1, M>
    }
}

pub type UnionElementOfImplCorpusTypeI32 = UnionTriviallyAvailable<0, ElementOfImplCorpusType, i32, 1, 2>;

pub type UnionElementOfImplCorpusTypeU32 = UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>;

#[cfg(feature = "unittests")]
pub type UnionExitCodeT = UnionTriviallyAvailable<0, ExitCodeT, SignalT, 1, 2>;

pub type UnionI32Register = UnionTriviallyAvailable<0, i32, pair<Register, ValueKind>, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionMonostateCompareOperationHint {
    pub __dummy: i8,
}

impl UnionMonostateCompareOperationHint {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, monostate> { &raw const self.__dummy as *mut __alt<0, monostate> }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionCompareOperationHint {
        &raw const self.__dummy as *mut UnionCompareOperationHint
    }
}

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeTuple0 =
    UnionTriviallyAvailable_2<0, tuple<usize>, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, 1, 2>;

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeTupleVariantTuple =
    UnionTriviallyAvailable<0, tuple<VariantElementOfImplCorpusTypeVariantTuple>, tuple<tuple<usize>>, 1, 2>;

pub type UnionBool = UnionTriviallyAvailable_2<0, Ok<bool>, Err<TemporalError>, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionOk<_Types0> {
    pub bytes: [u64; 4],
    pub _of: std::marker::PhantomData<_Types0>,
}

impl<_Types0: Copy> UnionOk<_Types0> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.bytes as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, _Types0> { &raw const self.bytes as *mut __alt<0, _Types0> }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionTemporalErrorTriviallyAvailable {
        &raw const self.bytes as *mut UnionTemporalErrorTriviallyAvailable
    }
}

pub type UnionI8Ok = UnionTriviallyAvailable_2<0, Ok<i8>, Err<TemporalError>, 1, 2>;

pub type UnionTimeZone = UnionTriviallyAvailable_2<0, Ok<TimeZone>, Err<TemporalError>, 1, 2>;

pub type UnionWasmModuleObject = UnionTriviallyAvailable<0, Local<WasmModuleObject>, Local<Value>, 1, 2>;

pub type UnionHistogramUpdate =
    UnionTriviallyAvailable_3<0, HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate, UnionTimedHistogramUpdate>;

pub type UnionPageIterator = UnionTriviallyAvailable<
    0,
    PageIteratorImpl<NormalPage, *mut NormalPage>,
    PageIteratorImpl<LargePage, *mut LargePage>,
    1,
    2,
>;

pub type UnionZone = UnionTriviallyAvailable<0, *mut Zone, *mut AccountingAllocator, 1, 2>;

pub type UnionOptionMatchWildcardChangeOpAssumption = UnionTriviallyAvailable_3<
    0,
    OptionMatchWildcard<ChangeOpAssumption>,
    ChangeOpAssumption,
    *mut ChangeOpAssumption,
    UnionChangeOpAssumption,
>;

pub type UnionOptionMatchWildcardChangeOpKind =
    UnionTriviallyAvailable_3<0, OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind, UnionChangeOpKind>;

pub type UnionOptionMatchWildcardRegisterRepresentation = UnionTriviallyAvailable_3<
    0,
    OptionMatchWildcard<RegisterRepresentation>,
    RegisterRepresentation,
    *mut RegisterRepresentation,
    UnionRegisterRepresentation,
>;

pub type UnionOptionMatchWildcardWordBinopOpKind = UnionTriviallyAvailable_3<
    0,
    OptionMatchWildcard<WordBinopOpKind>,
    WordBinopOpKind,
    *mut WordBinopOpKind,
    UnionWordBinopOpKind,
>;

pub type UnionOptionMatchWildcardWordRepresentation = UnionTriviallyAvailable_3<
    0,
    OptionMatchWildcard<WordRepresentation>,
    WordRepresentation,
    *mut WordRepresentation,
    UnionWordRepresentation,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionValueMatchWildcard<_Types0, _Types3> {
    pub __tail: UnionTriviallyAvailable_3<
        1,
        OpIndex,
        *mut OpIndex,
        _Types3,
        UnionTriviallyAvailable<2, *mut OpIndex, _Types3, 3, 4>,
    >,
    pub _of: std::marker::PhantomData<(_Types0, _Types3)>,
}

impl<_Types0: Copy, _Types3: Copy> UnionValueMatchWildcard<_Types0, _Types3> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, _Types0> { &raw const self.__tail as *mut __alt<0, _Types0> }
}

pub type UnionValueMatchWildcardF32 = UnionValueMatchWildcard<ValueMatchWildcard<FloatWithBits<32>>, f32>;

pub type UnionValueMatchWildcard_2 =
    UnionTriviallyAvailable_3<0, ValueMatchWildcardWord, OpIndex, *mut OpIndex, UnionOpIndex>;

pub type UnionValueMatchWildcardU32 = UnionValueMatchWildcard<ValueMatchWildcard<WordWithBits<32>>, u32>;

pub type UnionValueMatchWildcardUsize = UnionValueMatchWildcard<ValueMatchWildcard<WordWithBits<64>>, usize>;

pub type UnionFlag = UnionTriviallyAvailable<0, Flag, Flag, 1, 2>;

pub type UnionGenericKind = UnionTriviallyAvailable<0, GenericKind, u32, 1, 2>;

#[cfg(feature = "testing")]
pub type UnionWasmValuePrintSymbol = UnionTriviallyAvailable<0, WasmValue, PrintSymbol, 1, 2>;

pub type UnionWasmValueMessageTemplate = UnionTriviallyAvailable<0, WasmValue, MessageTemplate, 1, 2>;

#[cfg(feature = "unittests")]
pub type UnionNumType = UnionTriviallyAvailable_2<0, NumType, RefType, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTriviallyAvailable_4<const INDEX: usize, _Types0, const N: usize> {
    pub __head: __alt<INDEX, _Types0>,
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionTriviallyAvailable_4<INDEX, _Types0, N> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_3<0, N> { &raw const self.__head as *mut __union_3<0, N> }
}

#[cfg(feature = "testing")]
pub type UnionPrintSymbol = UnionTriviallyAvailable_4<1, PrintSymbol, 2>;

pub type UnionElementOfImplCorpusTypeElementOfImplCorpusTypeTuple =
    UnionTriviallyAvailable_2<1, ElementOfImplCorpusType, TupleElementOfImplCorpusTypeU8U8, 2, 3>;

pub type UnionElementOfImplCorpusType = UnionTriviallyAvailable_4<1, ElementOfImplCorpusType, 2>;

#[cfg(feature = "unittests")]
pub type UnionSignalT = UnionTriviallyAvailable_4<1, SignalT, 2>;

pub type UnionI32 = UnionTriviallyAvailable_4<1, i32, 2>;

pub type UnionRegister = UnionTriviallyAvailable_4<1, pair<Register, ValueKind>, 2>;

pub type UnionElementOfImplCorpusTypeTupleTuple = UnionTriviallyAvailable_4<1, tuple<tuple<usize>>, 2>;

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeVariantTuple =
    UnionTriviallyAvailable_4<1, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, 2>;

pub type UnionTemporalErrorTriviallyAvailable = UnionTriviallyAvailable_4<1, Err<TemporalError>, 2>;

pub type UnionU32_1 = UnionTriviallyAvailable_4<1, u32, 2>;

pub type UnionValue = UnionTriviallyAvailable_4<1, Local<Value>, 2>;

pub type UnionAccountingAllocator = UnionTriviallyAvailable_4<1, *mut AccountingAllocator, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionCompareOperationHint {
    pub __dummy: i8,
}

impl UnionCompareOperationHint {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<1, CompareOperationHint> {
        &raw const self.__dummy as *mut __alt<1, CompareOperationHint>
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionBinaryOperationHint {
        &raw const self.__dummy as *mut UnionBinaryOperationHint
    }
}

pub type UnionTimedHistogramUpdate = UnionTriviallyAvailable<1, TimedHistogramUpdate, StatsCounterUpdate, 2, 3>;

pub type UnionMessageTemplate = UnionTriviallyAvailable_4<1, MessageTemplate, 2>;

pub type UnionLargePageIterator = UnionTriviallyAvailable_4<1, PageIteratorImpl<LargePage, *mut LargePage>, 2>;

pub type UnionChangeOpAssumption = UnionTriviallyAvailable_2<1, ChangeOpAssumption, *mut ChangeOpAssumption, 2, 3>;

pub type UnionChangeOpKind = UnionTriviallyAvailable_2<1, ChangeOpKind, *mut ChangeOpKind, 2, 3>;

pub type UnionOpIndexF32 = UnionTriviallyAvailable_3<1, OpIndex, *mut OpIndex, f32, UnionOpIndexPtrF32>;

pub type UnionOpIndexU32 = UnionTriviallyAvailable_3<1, OpIndex, *mut OpIndex, u32, UnionOpIndexPtrU32>;

pub type UnionOpIndexUsize = UnionTriviallyAvailable_3<1, OpIndex, *mut OpIndex, usize, UnionOpIndexPtrUsize>;

pub type UnionOpIndex = UnionTriviallyAvailable_2<1, OpIndex, *mut OpIndex, 2, 3>;

pub type UnionRegisterRepresentation =
    UnionTriviallyAvailable_2<1, RegisterRepresentation, *mut RegisterRepresentation, 2, 3>;

pub type UnionWordBinopOpKind = UnionTriviallyAvailable_2<1, WordBinopOpKind, *mut WordBinopOpKind, 2, 3>;

pub type UnionWordRepresentation = UnionTriviallyAvailable_2<1, WordRepresentation, *mut WordRepresentation, 2, 3>;

#[cfg(feature = "unittests")]
pub type UnionRefType = UnionTriviallyAvailable_4<1, RefType, 2>;

pub type UnionElementOfImplCorpusTypeTuple2 = UnionTriviallyAvailable_4<2, TupleElementOfImplCorpusTypeU8U8, 3>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionBinaryOperationHint {
    pub __dummy: i8,
}

impl UnionBinaryOperationHint {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<2, BinaryOperationHint> {
        &raw const self.__dummy as *mut __alt<2, BinaryOperationHint>
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_3<0, 3> { &raw const self.__dummy as *mut __union_3<0, 3> }
}

pub type UnionStatsCounterUpdate = UnionTriviallyAvailable_4<2, StatsCounterUpdate, 3>;

pub type UnionChangeOpAssumptionPtr = UnionTriviallyAvailable_4<2, *mut ChangeOpAssumption, 3>;

pub type UnionChangeOpKindPtr = UnionTriviallyAvailable_4<2, *mut ChangeOpKind, 3>;

pub type UnionOpIndexPtrF32 = UnionTriviallyAvailable<2, *mut OpIndex, f32, 3, 4>;

pub type UnionOpIndexPtrU32 = UnionTriviallyAvailable<2, *mut OpIndex, u32, 3, 4>;

pub type UnionOpIndexPtrUsize = UnionTriviallyAvailable<2, *mut OpIndex, usize, 3, 4>;

pub type UnionOpIndexPtr = UnionTriviallyAvailable_4<2, *mut OpIndex, 3>;

pub type UnionRegisterRepresentationPtr = UnionTriviallyAvailable_4<2, *mut RegisterRepresentation, 3>;

pub type UnionWordBinopOpKindPtr = UnionTriviallyAvailable_4<2, *mut WordBinopOpKind, 3>;

pub type UnionWordRepresentationPtr = UnionTriviallyAvailable_4<2, *mut WordRepresentation, 3>;

pub type UnionF32 = UnionTriviallyAvailable_4<3, f32, 4>;

pub type UnionU32_3 = UnionTriviallyAvailable_4<3, u32, 4>;

pub type UnionUsizeTriviallyAvailable = UnionTriviallyAvailable_4<3, usize, 4>;

impl<_Types0: Copy, T: Copy, const INDEX: usize, _Types1: Copy, const N: usize, const M: usize>
    v8_persistent_handle::New<in_place_index_t<0>, _Types0, T>
    for UnionTriviallyAvailable_2<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        UnionTriviallyAvailable_2::<INDEX, _Types0, _Types1, N, M>::new_2(p1, __args)
    }
}

impl<U: Copy, _Args0: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> New<1, U, _Args0>
    for UnionTriviallyAvailable_3<INDEX, _Types0, _Types1, _Types2, T>
where
    T: v8_persistent_handle::New<in_place_index_t<0>, U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: U) -> Self {
        UnionTriviallyAvailable_3::<INDEX, _Types0, _Types1, _Types2, T>::new::<U, _Args0>(p1, __args)
    }
}

impl<U: Copy, _Args0: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> New<2, U, _Args0>
    for UnionTriviallyAvailable_3<INDEX, _Types0, _Types1, _Types2, T>
where
    T: New<1, U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: U) -> Self {
        UnionTriviallyAvailable_3::<INDEX, _Types0, _Types1, _Types2, T>::new_2::<U, _Args0>(p1, __args)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> v8_persistent_handle::New<in_place_index_t<0>, _Types0, _Types0>
    for UnionTriviallyAvailable_3<0, _Types0, _Types1, _Types2, UnionTriviallyAvailable_2<1, _Types1, _Types2, 2, 3>>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        UnionTriviallyAvailable_3::<0, _Types0, _Types1, _Types2, UnionTriviallyAvailable_2<1, _Types1, _Types2, 2, 3>>::new_move(p1, __args)
    }
}

impl<_Types1: Copy, T: Copy, const INDEX: usize, _Types0: Copy, const N: usize, const M: usize> New<1, _Types1, T>
    for UnionTriviallyAvailable<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        UnionTriviallyAvailable::<INDEX, _Types0, _Types1, N, M>::new(p1, __args)
    }
}

impl<_Types0: Copy, T: Copy, _Types1: Copy> v8_persistent_handle::New<in_place_index_t<0>, _Types0, T>
    for UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        UnionTriviallyAvailable::<0, _Types0, _Types1, 1, 2>::new_3(p1, __args)
    }
}

impl New<1, CompareOperationHint, *const CompareOperationHint> for UnionMonostateCompareOperationHint {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: CompareOperationHint) -> Self {
        UnionMonostateCompareOperationHint::new_1(p1, __args)
    }
}

impl New<2, BinaryOperationHint, *const BinaryOperationHint> for UnionMonostateCompareOperationHint {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: BinaryOperationHint) -> Self {
        UnionMonostateCompareOperationHint::new_2(p1, __args)
    }
}

impl v8_persistent_handle::New<in_place_index_t<0>, monostate, monostate> for UnionMonostateCompareOperationHint {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: monostate) -> Self {
        UnionMonostateCompareOperationHint::new_monostate(p1, __args)
    }
}

impl<_Types1: Copy, const INDEX: usize, _Types0: Copy, const N: usize, const M: usize> New<1, *mut _Types1, _Types1>
    for UnionTriviallyAvailable_2<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: *mut _Types1) -> Self {
        UnionTriviallyAvailable_2::<INDEX, _Types0, _Types1, N, M>::new_move(p1, __args)
    }
}

impl<T: Copy> New<1, *mut Err<TemporalError>, Err<TemporalError>> for UnionOk<Ok<T>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: *mut Err<TemporalError>) -> Self {
        UnionOk::<Ok<T>>::new(p1, __args)
    }
}

impl<T: Copy> v8_persistent_handle::New<in_place_index_t<0>, Ok<T>, Ok<T>> for UnionOk<Ok<T>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Ok<T>) -> Self { UnionOk::<Ok<T>>::new_ok(p1, __args) }
}

impl v8_persistent_handle::New<in_place_index_t<0>, *mut HistogramUpdate, HistogramUpdate> for UnionHistogramUpdate {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: *mut HistogramUpdate) -> Self {
        UnionHistogramUpdate::new_move_histogram_update(p1, __args)
    }
}

impl<T: Copy, _Types3: Copy> New<2, *mut V<T>, *mut *mut V<T>>
    for UnionValueMatchWildcard<ValueMatchWildcard<T>, _Types3>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: *mut V<T>) -> Self {
        UnionValueMatchWildcard::<ValueMatchWildcard<T>, _Types3>::new(p1, __args)
    }
}

impl New<3, u32, *mut u32> for UnionValueMatchWildcardU32 {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: u32) -> Self { UnionValueMatchWildcardU32::new_3(p1, __args) }
}

impl<T: Copy, _Types1: Copy> v8_persistent_handle::New<in_place_index_t<0>, *mut V<T>, *mut *mut V<T>>
    for UnionTriviallyAvailable<2, *mut OpIndex, _Types1, 3, 4>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: *mut V<T>) -> Self {
        UnionTriviallyAvailable::<2, *mut OpIndex, _Types1, 3, 4>::new_v_ptr_ref::<T>(p1, __args)
    }
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionTriviallyAvailable_2<INDEX, _Types0, _Types1, N, M>
{
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        Self {
            __tail: UnionTriviallyAvailable_4::<N, _Types1, M>::new_3(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let mut this =
            Self { __tail: rt::room::<UnionTriviallyAvailable_4<N, _Types1, M>>(), _of: std::marker::PhantomData };
        *this.__head() = __alt::<INDEX, _Types0>::new(IN_PLACE, __args);
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: in_place_index_t<1>, __args: *mut _Types1) -> Self {
        Self {
            __tail: UnionTriviallyAvailable_4::<N, _Types1, M>::new(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    UnionTriviallyAvailable_3<INDEX, _Types0, _Types1, _Types2, T>
{
    #[inline]
    pub unsafe fn new<U: Copy, _Args0: Copy>(p1: in_place_index_t<1>, __args: U) -> Self
    where
        T: v8_persistent_handle::New<in_place_index_t<0>, U, _Args0>,
    {
        Self {
            __tail: <T as v8_persistent_handle::New<in_place_index_t<0>, U, _Args0>>::new(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2<U: Copy, _Args0: Copy>(p1: in_place_index_t<2>, __args: U) -> Self
    where
        T: New<1, U, _Args0>,
    {
        Self { __tail: <T as New<1, U, _Args0>>::new(IN_PLACE_INDEX_1, __args), _of: std::marker::PhantomData }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy>
    UnionTriviallyAvailable_3<0, _Types0, _Types1, _Types2, UnionTriviallyAvailable_2<1, _Types1, _Types2, 2, 3>>
{
    #[inline]
    pub unsafe fn new_move(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let mut this = Self {
            __tail: rt::room::<UnionTriviallyAvailable_2<1, _Types1, _Types2, 2, 3>>(),
            _of: std::marker::PhantomData,
        };
        *this.__head() = __alt::<0, _Types0>::new(IN_PLACE, __args);
        this
    }
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionTriviallyAvailable<INDEX, _Types0, _Types1, N, M>
{
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        let mut this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() = UnionTriviallyAvailable_4::<N, _Types1, M>::new_3(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        Self { __head: __alt::<INDEX, _Types0>::new_move(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl<_Types0: Copy, _Types1: Copy> UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2> {
    #[inline]
    pub unsafe fn new_3(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        Self { __head: __alt::<0, _Types0>::new(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl UnionMonostateCompareOperationHint {
    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t<1>, __args: CompareOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__tail() = UnionCompareOperationHint::new_compare_operation_hint(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<2>, __args: BinaryOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__tail() = UnionCompareOperationHint::new(IN_PLACE_INDEX_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_monostate(p1: in_place_index_t<0>, __args: monostate) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt::<0, monostate>::new(IN_PLACE, __args);
        this
    }
}

impl<T: Copy> UnionOk<Ok<T>> {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<1>, __args: *mut Err<TemporalError>) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__tail() = UnionTemporalErrorTriviallyAvailable::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_ok(p1: in_place_index_t<0>, __args: Ok<T>) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, Ok<T>>::new(IN_PLACE, __args);
        this
    }
}

impl UnionTimeZone {
    #[inline]
    pub unsafe fn new_time_zone(p1: in_place_index_t<0>, __args: *mut Ok<TimeZone>) -> Self {
        let mut this = Self { __tail: rt::room!(UnionTemporalErrorTriviallyAvailable), _of: std::marker::PhantomData };
        *this.__head() = AltTimeZone::new_move(IN_PLACE, __args);
        this
    }
}

impl UnionHistogramUpdate {
    #[inline]
    pub unsafe fn new_timed_histogram_update(p1: in_place_index_t<1>, __args: *mut TimedHistogramUpdate) -> Self {
        Self { __tail: UnionTimedHistogramUpdate::new_2(IN_PLACE_INDEX_0, __args), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_stats_counter_update(p1: in_place_index_t<2>, __args: *mut StatsCounterUpdate) -> Self {
        Self {
            __tail: UnionTimedHistogramUpdate::new_stats_counter_update(IN_PLACE_INDEX_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move_histogram_update(p1: in_place_index_t<0>, __args: *mut HistogramUpdate) -> Self {
        let mut this = Self { __tail: rt::room!(UnionTimedHistogramUpdate), _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, HistogramUpdate>::new_move(IN_PLACE, __args);
        this
    }
}

impl<_Types1: Copy>
    UnionTriviallyAvailable_3<
        0,
        OptionMatchWildcard<_Types1>,
        _Types1,
        *mut _Types1,
        UnionTriviallyAvailable_2<1, _Types1, *mut _Types1, 2, 3>,
    >
{
    #[inline]
    pub unsafe fn new_ptr_ref(p1: in_place_index_t<2>, __args: *mut _Types1) -> Self {
        Self {
            __tail: UnionTriviallyAvailable_2::<1, _Types1, *mut _Types1, 2, 3>::new(IN_PLACE_INDEX_1, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, _Types3: Copy> UnionValueMatchWildcard<ValueMatchWildcard<T>, _Types3> {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<2>, __args: *mut V<T>) -> Self {
        Self {
            __tail: UnionTriviallyAvailable_3::<
                1,
                OpIndex,
                *mut OpIndex,
                _Types3,
                UnionTriviallyAvailable<2, *mut OpIndex, _Types3, 3, 4>,
            >::new::<*mut V<T>, *mut *mut V<T>>(IN_PLACE_INDEX_1, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl UnionValueMatchWildcard_2 {
    #[inline]
    pub unsafe fn new_word(p1: in_place_index_t<2>, __args: *mut V<UntaggedUnionWord32>) -> Self {
        Self { __tail: UnionOpIndex::new_1(IN_PLACE_INDEX_1, __args), _of: std::marker::PhantomData }
    }
}

impl UnionValueMatchWildcardU32 {
    #[inline]
    pub unsafe fn new_3(p1: in_place_index_t<3>, __args: u32) -> Self {
        Self {
            __tail: UnionOpIndexU32::new_2::<u32, *mut u32>(IN_PLACE_INDEX_2, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionTriviallyAvailable_4<INDEX, _Types0, N> {
    #[inline]
    pub unsafe fn new_3(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        Self { __head: __alt::<INDEX, _Types0>::new(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        Self { __head: __alt::<INDEX, _Types0>::new_move(IN_PLACE, __args) }
    }
}

impl UnionCompareOperationHint {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<1>, __args: BinaryOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__tail() = UnionBinaryOperationHint::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_compare_operation_hint(p1: in_place_index_t<0>, __args: CompareOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt::<1, CompareOperationHint>::new(IN_PLACE, __args);
        this
    }
}

impl UnionTimedHistogramUpdate {
    #[inline]
    pub unsafe fn new_stats_counter_update(p1: in_place_index_t<1>, __args: *mut StatsCounterUpdate) -> Self {
        let mut this = Self { __head: rt::room!(__alt<1, TimedHistogramUpdate>), _of: std::marker::PhantomData };
        *this.__tail() = UnionStatsCounterUpdate::new(IN_PLACE_INDEX_0, __args);
        this
    }
}

impl UnionOpIndex {
    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t<1>, __args: *mut V<UntaggedUnionWord32>) -> Self {
        Self { __tail: UnionOpIndexPtr::new_2(IN_PLACE_INDEX_0, __args), _of: std::marker::PhantomData }
    }
}

impl UnionBinaryOperationHint {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: BinaryOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt::<2, BinaryOperationHint>::new(IN_PLACE, __args);
        this
    }
}

impl<_Types1: Copy> UnionTriviallyAvailable<2, *mut OpIndex, _Types1, 3, 4> {
    #[inline]
    pub unsafe fn new_v_ptr_ref<T: Copy>(p1: in_place_index_t<0>, __args: *mut V<T>) -> Self {
        Self { __head: __alt::<2, *mut OpIndex>::new_v_ptr_ref::<T>(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl UnionOpIndexPtr {
    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, __args: *mut V<UntaggedUnionWord32>) -> Self {
        Self { __head: __alt::<2, *mut OpIndex>::new_v_ptr_ref::<UntaggedUnionWord32>(IN_PLACE, __args) }
    }
}

pub trait New_4: Sized {
    unsafe fn new(p1: __valueless_t) -> Self;
}

pub trait Destroy_5: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable<const INDEX: usize, _Types0, _Types1, _Types2, const N: usize, const M: usize, const K: usize>
{
    pub __tail: UnionAvailable_2<N, _Types1, _Types2, UnionAvailable_5<M, _Types2, K>>,
    pub _of: std::marker::PhantomData<(_Types0, _Types2)>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, const N: usize, const M: usize, const K: usize>
    UnionAvailable<INDEX, _Types0, _Types1, _Types2, N, M, K>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<INDEX, _Types0> { &raw const self.__tail as *mut __alt<INDEX, _Types0> }
}

#[cfg(feature = "unittests")]
pub type UnionCopyableAny0CopyableAnyListTuple =
    UnionAvailable<0, CopyableAny, tuple<ListCopyableAny>, tuple<ListString>, 1, 2, 3>;

pub trait New_5: Sized {
    unsafe fn new(p1: __valueless_t) -> Self;
}

pub trait Construct<const N: usize, T, _Args0>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<N>, __args: T);
}

pub trait Destroy_4: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union<
    const INDEX: usize,
    _Types1,
    _Types2,
    _Types3,
    T = UnionAvailable_3<
        1,
        _Types1,
        _Types2,
        _Types3,
        UnionAvailable_2<2, _Types2, _Types3, UnionAvailable_5<3, _Types3, 4>>,
    >,
> {
    pub __tail: T,
    pub _of: std::marker::PhantomData<(_Types1, _Types2, _Types3)>,
}

impl<const INDEX: usize, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    __union<INDEX, _Types1, _Types2, _Types3, T>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<INDEX, usize> { &raw const self.__tail as *mut __alt<INDEX, usize> }
}

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeI8U8 =
    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, VectorWasmType>;

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeI8U16 =
    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, VectorU16Allocator>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_2<const INDEX: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub __tail: UnionAvailable_5<N, _Types1, M>,
    pub _of: std::marker::PhantomData<_Types0>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __union_2<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<INDEX, _Types0> { &raw const self.__tail as *mut __alt<INDEX, _Types0> }
}

pub type UnionI32String = __union_2<0, i32, basic_string<i8>, 1, 2>;

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "unittests")]
pub type UnionMonostateRegexpDFAEdge =
    UnionAvailable<0, monostate, VectorRegexpDFAEdgeAllocator, VectorASTNodeAllocator, 1, 2, 3>;

pub trait New_11<const N: usize>: Sized {
    unsafe fn new(p1: in_place_index_t<N>) -> Self;
}

pub trait Construct_4<T, _Args0>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>, __args: T);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable_2<const INDEX: usize, _Types0, _Types1, T> {
    pub __head: __alt<INDEX, _Types0>,
    pub _of: std::marker::PhantomData<(_Types1, T)>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, T: Copy> UnionAvailable_2<INDEX, _Types0, _Types1, T> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut T { &raw const self.__head as *mut T }
}

#[cfg(feature = "unittests")]
pub type UnionTupleListTupleVariantTupleListTuple0 = UnionAvailable_2<
    0,
    tuple_2<ListVariant, ElementOfImplCorpusType>,
    tuple_2<ListVariant, ElementOfImplCorpusType>,
    UnionTupleListTupleVariantTupleListTuple1,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable_4<const INDEX: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub bytes: [u64; 4],
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionAvailable_4<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.bytes as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<INDEX, _Types0> { &raw const self.bytes as *mut __alt<INDEX, _Types0> }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionAvailable_5<N, _Types1, M> {
        &raw const self.bytes as *mut UnionAvailable_5<N, _Types1, M>
    }
}

pub type UnionStringOk = UnionAvailable_4<0, Ok<basic_string<i8>>, Err<TemporalError>, 1, 2>;

pub type UnionDuration = UnionAvailable_4<0, Ok<UniquePtrDuration>, Err<TemporalError>, 1, 2>;

pub type UnionInstant = UnionAvailable_4<0, Ok<UniquePtrInstant>, Err<TemporalError>, 1, 2>;

pub type UnionParsedDate = UnionAvailable_4<0, Ok<UniquePtrParsedDate>, Err<TemporalError>, 1, 2>;

pub type UnionParsedDateTime = UnionAvailable_4<0, Ok<UniquePtrParsedDateTime>, Err<TemporalError>, 1, 2>;

pub type UnionParsedZonedDateTime = UnionAvailable_4<0, Ok<UniquePtrParsedZonedDateTime>, Err<TemporalError>, 1, 2>;

pub type UnionPlainDate = UnionAvailable_4<0, Ok<UniquePtrPlainDate>, Err<TemporalError>, 1, 2>;

pub type UnionPlainDateTime = UnionAvailable_4<0, Ok<UniquePtrPlainDateTime>, Err<TemporalError>, 1, 2>;

pub type UnionPlainMonthDay = UnionAvailable_4<0, Ok<UniquePtrPlainMonthDay>, Err<TemporalError>, 1, 2>;

pub type UnionPlainTime = UnionAvailable_4<0, Ok<UniquePtrPlainTime>, Err<TemporalError>, 1, 2>;

pub type UnionPlainYearMonth = UnionAvailable_4<0, Ok<UniquePtrPlainYearMonth>, Err<TemporalError>, 1, 2>;

pub type UnionProvider = UnionAvailable_2<0, Ok<UniquePtrProvider>, Err<monostate>, UnionMonostateErr>;

pub type UnionZonedDateTime = UnionAvailable_4<0, Ok<UniquePtrZonedDateTime>, Err<TemporalError>, 1, 2>;

pub type UnionOwnedRelativeTo = UnionAvailable_4<0, Ok<OwnedRelativeTo>, Err<TemporalError>, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable_3<
    const INDEX: usize,
    _Types0,
    _Types1,
    _Types2,
    T = UnionAvailable_2<2, _Types1, _Types2, UnionAvailable_5<3, _Types2, 4>>,
> {
    pub __head: __alt<INDEX, _Types0>,
    pub _of: std::marker::PhantomData<(_Types1, _Types2, T)>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    UnionAvailable_3<INDEX, _Types0, _Types1, _Types2, T>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut T { &raw const self.__head as *mut T }
}

#[cfg(feature = "unittests")]
pub type UnionFunctionType = UnionAvailable_3<0, FunctionType, StructType, ArrayType, UnionStructType>;

#[cfg(feature = "unittests")]
pub type UnionCopyableAny1 = UnionAvailable_3<1, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny2>;

#[cfg(feature = "unittests")]
pub type UnionI8VariantTupleListU8 =
    UnionAvailable_3<1, ListI8VariantTupleAllocator, ListI8TupleAllocator, VectorWasmType>;

#[cfg(feature = "unittests")]
pub type UnionI8VariantTupleListU16 =
    UnionAvailable_3<1, ListI8VariantTupleAllocator, ListI8TupleAllocator, VectorU16Allocator>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable_5<const INDEX: usize, _Types0, const N: usize> {
    pub __head: __alt<INDEX, _Types0>,
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionAvailable_5<INDEX, _Types0, N> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_3<1, N> { &raw const self.__head as *mut __union_3<1, N> }
}

pub type UnionStringBasicString1 = UnionAvailable_5<1, basic_string<i8>, 2>;

#[cfg(feature = "unittests")]
pub type UnionCopyableAnyListTuple =
    UnionAvailable_2<1, tuple<ListCopyableAny>, tuple<ListString>, UnionStringTupleListTuple>;

#[cfg(feature = "unittests")]
pub type UnionTupleListTupleVariantTupleListTuple1 =
    UnionAvailable_5<1, tuple_2<ListVariant, ElementOfImplCorpusType>, 2>;

#[cfg(feature = "unittests")]
pub type UnionTupleVariantTupleVariantTupleListTuple = __union_2<
    1,
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    2,
    3,
>;

#[cfg(feature = "unittests")]
pub type UnionRegexpDFAEdge = UnionAvailable_2<1, VectorRegexpDFAEdgeAllocator, VectorASTNodeAllocator, UnionASTNode>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionMonostateErr {
    pub __dummy: i8,
}

impl UnionMonostateErr {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut AltMonostate { &raw const self.__dummy as *mut AltMonostate }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_3<1, 2> { &raw const self.__dummy as *mut __union_3<1, 2> }
}

pub trait New_14<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self;
}

pub type UnionTemporalErrorAvailable = UnionAvailable_5<1, Err<TemporalError>, 2>;

pub trait New_8<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self;
}

#[cfg(feature = "unittests")]
pub type UnionUsizeAvailable = __union<1, f64, basic_string<i8>, VectorIRObject, UnionF64>;

#[cfg(feature = "unittests")]
pub type UnionStructType = UnionAvailable_4<1, StructType, ArrayType, 2, 3>;

#[cfg(feature = "unittests")]
pub type UnionF64 = UnionAvailable<2, f64, basic_string<i8>, VectorIRObject, 3, 4, 5>;

#[cfg(feature = "unittests")]
pub type UnionCopyableAny2 = UnionAvailable_2<2, CopyableAny, CopyableAny, UnionCopyableAny3>;

pub type UnionI8TupleListU8 = UnionAvailable_2<2, ListI8TupleAllocator, VectorWasmType, UnionU8>;

pub type UnionI8TupleListU16 = UnionAvailable_2<2, ListI8TupleAllocator, VectorU16Allocator, UnionU16>;

#[cfg(feature = "unittests")]
pub type UnionStringTupleListTuple = UnionAvailable_5<2, tuple<ListString>, 3>;

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple =
    UnionAvailable_5<2, TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType, 3>;

#[cfg(feature = "unittests")]
pub type UnionASTNode = UnionAvailable_5<2, VectorASTNodeAllocator, 3>;

#[cfg(feature = "unittests")]
pub type UnionArrayType = UnionAvailable_5<2, ArrayType, 3>;

#[cfg(feature = "unittests")]
pub type UnionCopyableAny3 = UnionAvailable_5<3, CopyableAny, 4>;

#[cfg(feature = "unittests")]
pub type UnionStringBasicString3 = UnionAvailable_2<3, basic_string<i8>, VectorIRObject, UnionIRObject>;

pub type UnionU8 = UnionAvailable_5<3, VectorWasmType, 4>;

pub type UnionU16 = UnionAvailable_5<3, VectorU16Allocator, 4>;

#[cfg(feature = "unittests")]
pub type UnionIRObject = UnionAvailable_5<4, VectorIRObject, 5>;

#[cfg(feature = "unittests")]
impl New_4 for UnionCopyableAny0CopyableAny {
    #[inline(always)]
    unsafe fn new(p1: __valueless_t) -> Self { UnionCopyableAny0CopyableAny::new(p1) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> New<1, T, U> for UnionCopyableAny0CopyableAny
where
    CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: T) -> Self {
        UnionCopyableAny0CopyableAny::new_in_place_index_t::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Args0: Copy> New<2, T, _Args0> for UnionCopyableAny0CopyableAny
where
    CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: T) -> Self {
        UnionCopyableAny0CopyableAny::new_in_place_index_t_2::<T, _Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Args0: Copy> New<3, T, _Args0> for UnionCopyableAny0CopyableAny
where
    CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: T) -> Self {
        UnionCopyableAny0CopyableAny::new_in_place_index_t_3::<T, _Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> v8_persistent_handle::New<in_place_index_t<0>, T, U> for UnionCopyableAny0CopyableAny
where
    CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self {
        UnionCopyableAny0CopyableAny::new_in_place_index_t_copyable_any::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl Destroy_5 for UnionCopyableAny0CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnionCopyableAny0CopyableAny::destroy(this) }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> New_5 for UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3> {
    #[inline(always)]
    unsafe fn new(p1: __valueless_t) -> Self { UnionAvailable::<0, _Types0, _Types1, _Types2, 1, 2, 3>::new(p1) }
}

impl<
    T: Copy,
    U: Copy,
    const INDEX: usize,
    _Types0: Copy,
    _Types1: Copy,
    _Types2: Copy,
    const N: usize,
    const M: usize,
    const K: usize,
> Construct<1, T, U> for UnionAvailable<INDEX, _Types0, _Types1, _Types2, N, M, K>
where
    _Types1: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: T) {
        UnionAvailable::<INDEX, _Types0, _Types1, _Types2, N, M, K>::construct_with_args_1::<T>(this, p1, __args)
    }
}

impl<
    T: Copy,
    U: Copy,
    const INDEX: usize,
    _Types0: Copy,
    _Types1: Copy,
    _Types2: Copy,
    const N: usize,
    const M: usize,
    const K: usize,
> Construct<2, T, U> for UnionAvailable<INDEX, _Types0, _Types1, _Types2, N, M, K>
where
    _Types2: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: T) {
        UnionAvailable::<INDEX, _Types0, _Types1, _Types2, N, M, K>::construct_with_args::<T>(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> v8_persistent_handle::New<in_place_index_t<0>, T, U> for UnionCopyableAny0CopyableAnyListTuple
where
    CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self {
        UnionCopyableAny0CopyableAnyListTuple::new_in_place_index_t_copyable_any::<T>(p1, __args)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> Destroy_4 for UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnionAvailable::<0, _Types0, _Types1, _Types2, 1, 2, 3>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> New_4 for __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn new(p1: __valueless_t) -> Self {
        <__union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>>::new(p1)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, T_2: Copy> Construct<1, U, T>
    for __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T_2, allocator<T_2>>>
where
    ListI8VariantTupleAllocator: json_parser::ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: U) {
        <__union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T_2, allocator<T_2>>>>::construct_with_args_1::<U>(this, p1, __args)
    }
}

impl<V: Copy, _Args0: Copy, const INDEX: usize, _Types1: Copy, _Types2: Copy, T: Copy, U: Copy> Construct<2, V, _Args0>
    for __union<INDEX, _Types1, _Types2, vector<T, allocator<T>>, U>
where
    U: Construct<1, V, _Args0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: V) {
        __union::<INDEX, _Types1, _Types2, vector<T, allocator<T>>, U>::construct_with_args::<V, _Args0>(
            this, p1, __args,
        )
    }
}

impl<T: Copy, const INDEX: usize, _Types1: Copy, _Types2: Copy, U: Copy>
    Construct<3, *const vector<T, allocator<T>>, *const vector<T, allocator<T>>>
    for __union<INDEX, _Types1, _Types2, vector<T, allocator<T>>, U>
where
    U: Construct<2, *const vector<T, allocator<T>>, *const vector<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<3>, __args: *const vector<T, allocator<T>>) {
        __union::<INDEX, _Types1, _Types2, vector<T, allocator<T>>, U>::construct_with_args_3(this, p1, __args)
    }
}

impl<T: Copy, const INDEX: usize, _Types1: Copy, _Types2: Copy, U: Copy>
    New<3, *mut vector<T, allocator<T>>, vector<T, allocator<T>>>
    for __union<INDEX, _Types1, _Types2, vector<T, allocator<T>>, U>
where
    U: New<2, *mut vector<T, allocator<T>>, vector<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: *mut vector<T, allocator<T>>) -> Self {
        __union::<INDEX, _Types1, _Types2, vector<T, allocator<T>>, U>::new_in_place_index_t(p1, __args)
    }
}

impl<T: Copy, const INDEX: usize, _Types1: Copy, _Types2: Copy, T_2: Copy, U: Copy>
    v8_persistent_handle::New<in_place_index_t<0>, usize, T>
    for __union<INDEX, _Types1, _Types2, vector<T_2, allocator<T_2>>, U>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: usize) -> Self {
        __union::<INDEX, _Types1, _Types2, vector<T_2, allocator<T_2>>, U>::new_in_place_index_t_2(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy_5 for __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        <__union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>>::destroy(this)
    }
}

#[cfg(feature = "fuzzers")]
impl Construct<1, *const i8, *const i8> for UnionI32String {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *const i8) {
        UnionI32String::construct_str(this, p1, __args)
    }
}

#[cfg(feature = "fuzzers")]
impl Construct<1, *mut basic_string<i8>, basic_string<i8>> for UnionI32String {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut basic_string<i8>) {
        UnionI32String::construct_string(this, p1, __args)
    }
}

#[cfg(feature = "fuzzers")]
impl v8_persistent_handle::New<in_place_index_t<0>, i32, *mut i32> for UnionI32String {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: i32) -> Self { UnionI32String::with_args(p1, __args) }
}

#[cfg(feature = "fuzzers")]
impl Destroy for UnionI32String {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnionI32String::destroy(this) }
}

#[cfg(feature = "unittests")]
impl New<1, *mut VectorRegexpDFAEdgeAllocator, VectorRegexpDFAEdgeAllocator> for UnionMonostateRegexpDFAEdge {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: *mut VectorRegexpDFAEdgeAllocator) -> Self {
        UnionMonostateRegexpDFAEdge::new_in_place_index_t_vector_1(p1, __args)
    }
}

impl<T: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize, const K: usize>
    New<2, *mut vector<T, allocator<T>>, vector<T, allocator<T>>>
    for UnionAvailable<INDEX, _Types0, _Types1, vector<T, allocator<T>>, N, M, K>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: *mut vector<T, allocator<T>>) -> Self {
        UnionAvailable::<INDEX, _Types0, _Types1, vector<T, allocator<T>>, N, M, K>::new_in_place_index_t_vector(
            p1, __args,
        )
    }
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, T: Copy, const N: usize, const M: usize, const K: usize>
    New_11<2> for UnionAvailable<INDEX, _Types0, _Types1, vector<T, allocator<T>>, N, M, K>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>) -> Self {
        UnionAvailable::<INDEX, _Types0, _Types1, vector<T, allocator<T>>, N, M, K>::from_in_place_index_t(p1)
    }
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, T: Copy, const N: usize, const M: usize, const K: usize>
    modules_fuzztest::New<in_place_index_t<0>, false, (), (), (), false>
    for UnionAvailable<INDEX, _Types0, _Types1, vector<T, allocator<T>>, N, M, K>
where
    __alt<INDEX, _Types0>: New_13,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>) -> Self {
        UnionAvailable::<INDEX, _Types0, _Types1, vector<T, allocator<T>>, N, M, K>::from_in_place_index_t_2(p1)
    }
}

impl<
    _Types0: Copy,
    T: Copy,
    const INDEX: usize,
    _Types1: Copy,
    T_2: Copy,
    const N: usize,
    const M: usize,
    const K: usize,
> v8_persistent_handle::New<in_place_index_t<0>, _Types0, T>
    for UnionAvailable<INDEX, _Types0, _Types1, vector<T_2, allocator<T_2>>, N, M, K>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        UnionAvailable::<INDEX, _Types0, _Types1, vector<T_2, allocator<T_2>>, N, M, K>::new_in_place_index_t(
            p1, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> New<1, usize, T> for UnionMonostateUsize {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: usize) -> Self {
        UnionMonostateUsize::new_in_place_index_t(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_11<1> for UnionMonostateUsize {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>) -> Self { UnionMonostateUsize::from_in_place_index_t_1(p1) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> New<2, f64, T> for UnionMonostateUsize {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: f64) -> Self {
        UnionMonostateUsize::new_in_place_index_t_2(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_11<2> for UnionMonostateUsize {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>) -> Self { UnionMonostateUsize::from_in_place_index_t_2(p1) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Args0: Copy> Construct<3, T, _Args0> for UnionMonostateUsize
where
    basic_string<i8>: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<3>, __args: T) {
        UnionMonostateUsize::construct_with_args::<T, _Args0>(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl Construct<4, *const VectorIRObject, *const VectorIRObject> for UnionMonostateUsize {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<4>, __args: *const VectorIRObject) {
        UnionMonostateUsize::construct_with_args_4(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New<4, *mut VectorIRObject, VectorIRObject> for UnionMonostateUsize {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<4>, __args: *mut VectorIRObject) -> Self {
        UnionMonostateUsize::new_in_place_index_t_4(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_11<4> for UnionMonostateUsize {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<4>) -> Self { UnionMonostateUsize::from_in_place_index_t_4(p1) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> v8_persistent_handle::New<in_place_index_t<0>, monostate, T> for UnionMonostateUsize {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: monostate) -> Self {
        UnionMonostateUsize::new_in_place_index_t_monostate(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_5 for UnionElementOfImplCorpusTypeTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn new(p1: __valueless_t) -> Self { UnionElementOfImplCorpusTypeTupleVariantTupleListTuple::new(p1) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Construct<1, T, U> for UnionElementOfImplCorpusTypeTupleVariantTupleListTuple
where
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>:
        json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: T) {
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple::construct::<T>(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Args0: Copy> New<2, T, _Args0> for UnionElementOfImplCorpusTypeTupleVariantTupleListTuple
where
    UnionElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple: New_8<T, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: T) -> Self {
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple::new_in_place_index_t::<T, _Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Construct_4<T, U> for UnionElementOfImplCorpusTypeTupleVariantTupleListTuple
where
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>, __args: T) {
        UnionElementOfImplCorpusTypeTupleVariantTupleListTuple::construct_element_of_impl_corpus_type::<T>(
            this, p1, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl Destroy_4 for UnionElementOfImplCorpusTypeTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnionElementOfImplCorpusTypeTupleVariantTupleListTuple::destroy(this) }
}

impl<T: Copy, U: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    Construct<1, T, U> for UnionAvailable_2<INDEX, _Types0, _Types1, UnionAvailable_5<N, _Types1, M>>
where
    _Types1: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: T) {
        UnionAvailable_2::<INDEX, _Types0, _Types1, UnionAvailable_5<N, _Types1, M>>::construct_with_args::<T>(
            this, p1, __args,
        )
    }
}

impl<T: Copy, U: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    Construct_4<T, U> for UnionAvailable_2<INDEX, _Types0, _Types1, UnionAvailable_5<N, _Types1, M>>
where
    _Types0: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>, __args: T) {
        UnionAvailable_2::<INDEX, _Types0, _Types1, UnionAvailable_5<N, _Types1, M>>::construct_with_args_2::<T>(
            this, p1, __args,
        )
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> Destroy for UnionAvailable_2<0, _Types0, _Types1, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnionAvailable_2::<0, _Types0, _Types1, T>::destroy(this) }
}

impl<T: Copy, _Args0: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    New<1, T, _Args0> for UnionAvailable_4<INDEX, _Types0, _Types1, N, M>
where
    UnionAvailable_5<N, _Types1, M>: New_8<T, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: T) -> Self {
        UnionAvailable_4::<INDEX, _Types0, _Types1, N, M>::new::<T, _Args0>(p1, __args)
    }
}

impl<T: Copy, U: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    Construct_4<T, U> for UnionAvailable_4<INDEX, _Types0, _Types1, N, M>
where
    _Types0: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>, __args: T) {
        UnionAvailable_4::<INDEX, _Types0, _Types1, N, M>::construct::<T>(this, p1, __args)
    }
}

impl<T: Copy> Destroy for UnionAvailable_4<0, Ok<T>, Err<TemporalError>, 1, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnionAvailable_4::<0, Ok<T>, Err<TemporalError>, 1, 2>::destroy(this) }
}

impl<_Types0: Copy, const INDEX: usize, _Types1: Copy, const N: usize, const M: usize>
    v8_persistent_handle::New<in_place_index_t<0>, *mut _Types0, _Types0>
    for UnionAvailable_4<INDEX, _Types0, _Types1, N, M>
where
    _Types0: modules_fuzztest::New<*mut _Types0, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        UnionAvailable_4::<INDEX, _Types0, _Types1, N, M>::new_move(p1, __args)
    }
}

impl<U: Copy, _Args0: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, T: Copy> New<1, U, _Args0>
    for UnionAvailable_2<INDEX, _Types0, _Types1, T>
where
    T: New_14<U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: U) -> Self {
        UnionAvailable_2::<INDEX, _Types0, _Types1, T>::new_in_place_index_t::<U, _Args0>(p1, __args)
    }
}

impl<U: Copy, T: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, T_2: Copy>
    v8_persistent_handle::New<in_place_index_t<0>, U, T> for UnionAvailable_2<INDEX, _Types0, _Types1, T_2>
where
    _Types0: modules_fuzztest::New<U, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: U) -> Self {
        UnionAvailable_2::<INDEX, _Types0, _Types1, T_2>::new_in_place_index_t_2::<U>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_5 for UnionFunctionType {
    #[inline(always)]
    unsafe fn new(p1: __valueless_t) -> Self { UnionFunctionType::new(p1) }
}

impl<U: Copy, _Args0: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    Construct<1, U, _Args0> for UnionAvailable_3<INDEX, _Types0, _Types1, _Types2, T>
where
    T: Construct_4<U, _Args0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: U) {
        UnionAvailable_3::<INDEX, _Types0, _Types1, _Types2, T>::construct::<U, _Args0>(this, p1, __args)
    }
}

impl<U: Copy, _Args0: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> New<1, U, _Args0>
    for UnionAvailable_3<INDEX, _Types0, _Types1, _Types2, T>
where
    T: v8_persistent_handle::New<in_place_index_t<0>, U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: U) -> Self {
        UnionAvailable_3::<INDEX, _Types0, _Types1, _Types2, T>::new_in_place_index_t_1::<U, _Args0>(p1, __args)
    }
}

impl<U: Copy, _Args0: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> New<2, U, _Args0>
    for UnionAvailable_3<INDEX, _Types0, _Types1, _Types2, T>
where
    T: New<1, U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: U) -> Self {
        UnionAvailable_3::<INDEX, _Types0, _Types1, _Types2, T>::new_in_place_index_t::<U, _Args0>(p1, __args)
    }
}

impl<U: Copy, T: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T_2: Copy> Construct_4<U, T>
    for UnionAvailable_3<INDEX, _Types0, _Types1, _Types2, T_2>
where
    _Types0: json_parser::ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>, __args: U) {
        UnionAvailable_3::<INDEX, _Types0, _Types1, _Types2, T_2>::construct_3::<U>(this, p1, __args)
    }
}

impl<U: Copy, T: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T_2: Copy>
    v8_persistent_handle::New<in_place_index_t<0>, U, T> for UnionAvailable_3<INDEX, _Types0, _Types1, _Types2, T_2>
where
    _Types0: modules_fuzztest::New<U, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: U) -> Self {
        UnionAvailable_3::<INDEX, _Types0, _Types1, _Types2, T_2>::new_in_place_index_t_2::<U>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl Destroy_4 for UnionFunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnionFunctionType::destroy(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Construct<2, *const vector<T, allocator<T>>, *const vector<T, allocator<T>>>
    for UnionAvailable_3<1, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>
where
    vector<T, allocator<T>>:
        json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: *const vector<T, allocator<T>>) {
        <UnionAvailable_3<1, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>>::construct_2(
            this, p1, __args,
        )
    }
}

impl New_14<Err<monostate>, Err<monostate>> for UnionMonostateErr {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Err<monostate>) -> Self { UnionMonostateErr::new(p1, __args) }
}

impl<_Types0: Copy, const INDEX: usize, const N: usize> New_8<*mut _Types0, _Types0>
    for UnionAvailable_5<INDEX, _Types0, N>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        UnionAvailable_5::<INDEX, _Types0, N>::with_args_move(p1, __args)
    }
}

impl<_Types0: Copy> New_8<*const _Types0, *const _Types0> for UnionAvailable_5<2, _Types0, 3> {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: *const _Types0) -> Self {
        UnionAvailable_5::<2, _Types0, 3>::with_args_2(p1, __args)
    }
}

impl<T: Copy, U: Copy, const INDEX: usize, _Types0: Copy, const N: usize> New_14<T, U>
    for UnionAvailable_5<INDEX, _Types0, N>
where
    _Types0: modules_fuzztest::New<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self {
        UnionAvailable_5::<INDEX, _Types0, N>::with_args::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl UnionCopyableAny0CopyableAny {
    #[inline]
    pub unsafe fn new_in_place_index_t<T: Copy>(p1: in_place_index_t<1>, __args: T) -> Self
    where
        CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() = UnionCopyableAny1::new_in_place_index_t_2::<T>(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2<T: Copy, _Args0: Copy>(p1: in_place_index_t<2>, __args: T) -> Self
    where
        CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() = UnionCopyableAny1::new_in_place_index_t_1::<T, _Args0>(IN_PLACE_INDEX_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3<T: Copy, _Args0: Copy>(p1: in_place_index_t<3>, __args: T) -> Self
    where
        CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() = UnionCopyableAny1::new_in_place_index_t::<T, _Args0>(IN_PLACE_INDEX_2, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        Self { __head: __alt::<0, CopyableAny>::new_2::<T>(IN_PLACE, __args) }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3> {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self {
            __tail: rt::room::<UnionAvailable_2<1, _Types1, _Types2, UnionAvailable_5<2, _Types2, 3>>>(),
            _of: std::marker::PhantomData,
        };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, const N: usize, const M: usize, const K: usize>
    UnionAvailable<INDEX, _Types0, _Types1, _Types2, N, M, K>
{
    #[inline]
    pub unsafe fn construct_with_args_1<T: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: T)
    where
        _Types1: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        UnionAvailable_2::<N, _Types1, _Types2, UnionAvailable_5<M, _Types2, K>>::construct_with_args_2::<T>(
            &raw mut (*this).__tail,
            IN_PLACE_INDEX_0,
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_with_args<T: Copy>(this: *mut Self, p1: in_place_index_t<2>, __args: T)
    where
        _Types2: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        UnionAvailable_2::<N, _Types1, _Types2, UnionAvailable_5<M, _Types2, K>>::construct_with_args::<T>(
            &raw mut (*this).__tail,
            IN_PLACE_INDEX_1,
            __args,
        );
    }
}

#[cfg(feature = "unittests")]
impl UnionCopyableAny0CopyableAnyListTuple {
    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        let mut this = Self { __tail: rt::room!(UnionCopyableAnyListTuple), _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, CopyableAny>::new_2::<T>(IN_PLACE, __args);
        this
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self {
            __tail: rt::room::<
                UnionAvailable_3<1, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >(),
            _of: std::marker::PhantomData,
        };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn construct_with_args_1<U: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: U)
    where
        ListI8VariantTupleAllocator: json_parser::ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <UnionAvailable_3<1, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>>::construct_3::<
            U,
        >(&raw mut (*this).__tail, IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl<const INDEX: usize, _Types1: Copy, _Types2: Copy, T: Copy, U: Copy>
    __union<INDEX, _Types1, _Types2, vector<T, allocator<T>>, U>
{
    #[inline]
    pub unsafe fn construct_with_args<V: Copy, _Args0: Copy>(this: *mut Self, p1: in_place_index_t<2>, __args: V)
    where
        U: Construct<1, V, _Args0>,
    {
        <U as Construct<1, V, _Args0>>::construct(&raw mut (*this).__tail, IN_PLACE_INDEX_1, __args);
    }

    #[inline]
    pub unsafe fn construct_with_args_3(
        this: *mut Self,
        p1: in_place_index_t<3>,
        __args: *const vector<T, allocator<T>>,
    ) where
        U: Construct<2, *const vector<T, allocator<T>>, *const vector<T, allocator<T>>>,
    {
        <U as Construct<2, *const vector<T, allocator<T>>, *const vector<T, allocator<T>>>>::construct(
            &raw mut (*this).__tail,
            IN_PLACE_INDEX_2,
            __args,
        );
    }

    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<3>, __args: *mut vector<T, allocator<T>>) -> Self
    where
        U: New<2, *mut vector<T, allocator<T>>, vector<T, allocator<T>>>,
    {
        Self {
            __tail: <U as New<2, *mut vector<T, allocator<T>>, vector<T, allocator<T>>>>::new(IN_PLACE_INDEX_2, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<0>, __args: usize) -> Self {
        let mut this = Self { __tail: rt::room::<U>(), _of: std::marker::PhantomData };
        *this.__head() = __alt::<INDEX, usize>::new(IN_PLACE, __args);
        this
    }
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, T: Copy, const N: usize, const M: usize, const K: usize>
    UnionAvailable<INDEX, _Types0, _Types1, vector<T, allocator<T>>, N, M, K>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_vector(p1: in_place_index_t<2>, __args: *mut vector<T, allocator<T>>) -> Self {
        Self {
            __tail: UnionAvailable_2::<
                N,
                _Types1,
                vector<T, allocator<T>>,
                UnionAvailable_5<M, vector<T, allocator<T>>, K>,
            >::new_in_place_index_t::<*mut vector<T, allocator<T>>, vector<T, allocator<T>>>(
                IN_PLACE_INDEX_1, __args
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<2>) -> Self {
        Self {
            __tail: UnionAvailable_2::<
                N,
                _Types1,
                vector<T, allocator<T>>,
                UnionAvailable_5<M, vector<T, allocator<T>>, K>,
            >::from_in_place_index_t(IN_PLACE_INDEX_1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_2(p1: in_place_index_t<0>) -> Self
    where
        __alt<INDEX, _Types0>: New_13,
    {
        let mut this = Self {
            __tail: rt::room::<
                UnionAvailable_2<N, _Types1, vector<T, allocator<T>>, UnionAvailable_5<M, vector<T, allocator<T>>, K>>,
            >(),
            _of: std::marker::PhantomData,
        };
        *this.__head() = <__alt<INDEX, _Types0> as New_13>::new(IN_PLACE);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let mut this = Self {
            __tail: rt::room::<
                UnionAvailable_2<N, _Types1, vector<T, allocator<T>>, UnionAvailable_5<M, vector<T, allocator<T>>, K>>,
            >(),
            _of: std::marker::PhantomData,
        };
        *this.__head() = __alt::<INDEX, _Types0>::new(IN_PLACE, __args);
        this
    }
}

#[cfg(feature = "unittests")]
impl UnionMonostateUsize {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<1>, __args: usize) -> Self {
        Self { __tail: UnionUsizeAvailable::new_in_place_index_t_2(IN_PLACE_INDEX_0, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<2>, __args: f64) -> Self {
        Self { __tail: UnionUsizeAvailable::new_in_place_index_t_1(IN_PLACE_INDEX_1, __args) }
    }

    #[inline]
    pub unsafe fn construct_with_args<T: Copy, _Args0: Copy>(this: *mut Self, p1: in_place_index_t<3>, __args: T)
    where
        basic_string<i8>: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        UnionUsizeAvailable::construct_with_args::<T, _Args0>(&raw mut (*this).__tail, IN_PLACE_INDEX_2, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_monostate(p1: in_place_index_t<0>, __args: monostate) -> Self {
        let mut this = Self { __tail: rt::room!(UnionUsizeAvailable) };
        *this.__head() = __alt::<0, monostate>::new(IN_PLACE, __args);
        this
    }
}

#[cfg(feature = "unittests")]
impl UnionElementOfImplCorpusTypeTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: T)
    where
        tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>:
            json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        UnionTupleVariantTupleVariantTupleListTuple::construct_args::<T>((*this).__tail(), IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t<T: Copy, _Args0: Copy>(p1: in_place_index_t<2>, __args: T) -> Self
    where
        UnionElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple: New_8<T, _Args0>,
    {
        let mut this = Self { bytes: [0; 9] };
        *this.__tail() =
            UnionTupleVariantTupleVariantTupleListTuple::with_args_args::<T, _Args0>(IN_PLACE_INDEX_1, __args);
        this
    }

    #[inline]
    pub unsafe fn construct_element_of_impl_corpus_type<T: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: T)
    where
        tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        AltElementOfImplCorpusTypeTupleVariantTupleListTuple::construct::<T>((*this).__head(), IN_PLACE, __args);
    }
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionAvailable_2<INDEX, _Types0, _Types1, UnionAvailable_5<N, _Types1, M>>
{
    #[inline]
    pub unsafe fn construct_with_args<T: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: T)
    where
        _Types1: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        UnionAvailable_5::<N, _Types1, M>::construct::<T>((*this).__tail(), IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_with_args_2<T: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: T)
    where
        _Types0: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __alt::<INDEX, _Types0>::construct::<T>(&raw mut (*this).__head, IN_PLACE, __args);
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> UnionAvailable_2<0, _Types0, _Types1, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionAvailable_4<INDEX, _Types0, _Types1, N, M>
{
    #[inline]
    pub unsafe fn new<T: Copy, _Args0: Copy>(p1: in_place_index_t<1>, __args: T) -> Self
    where
        UnionAvailable_5<N, _Types1, M>: New_8<T, _Args0>,
    {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__tail() = <UnionAvailable_5<N, _Types1, M> as New_8<T, _Args0>>::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: T)
    where
        _Types0: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __alt::<INDEX, _Types0>::construct::<T>((*this).__head(), IN_PLACE, __args);
    }

    #[inline]
    pub unsafe fn new_move(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self
    where
        _Types0: modules_fuzztest::New<*mut _Types0, false, (), (), (), false>,
    {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__head() = __alt::<INDEX, _Types0>::new_2::<*mut _Types0>(IN_PLACE, __args);
        this
    }
}

impl<T: Copy> UnionAvailable_4<0, Ok<T>, Err<TemporalError>, 1, 2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, T: Copy> UnionAvailable_2<INDEX, _Types0, _Types1, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<U: Copy, _Args0: Copy>(p1: in_place_index_t<1>, __args: U) -> Self
    where
        T: New_14<U, _Args0>,
    {
        let mut this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() = <T as New_14<U, _Args0>>::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2<U: Copy>(p1: in_place_index_t<0>, __args: U) -> Self
    where
        _Types0: modules_fuzztest::New<U, false, (), (), (), false>,
    {
        Self { __head: __alt::<INDEX, _Types0>::new_2::<U>(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    UnionAvailable_3<INDEX, _Types0, _Types1, _Types2, T>
{
    #[inline]
    pub unsafe fn construct<U: Copy, _Args0: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: U)
    where
        T: Construct_4<U, _Args0>,
    {
        <T as Construct_4<U, _Args0>>::construct((*this).__tail(), IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1<U: Copy, _Args0: Copy>(p1: in_place_index_t<1>, __args: U) -> Self
    where
        T: v8_persistent_handle::New<in_place_index_t<0>, U, _Args0>,
    {
        let mut this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() =
            <T as v8_persistent_handle::New<in_place_index_t<0>, U, _Args0>>::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t<U: Copy, _Args0: Copy>(p1: in_place_index_t<2>, __args: U) -> Self
    where
        T: New<1, U, _Args0>,
    {
        let mut this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() = <T as New<1, U, _Args0>>::new(IN_PLACE_INDEX_1, __args);
        this
    }

    #[inline]
    pub unsafe fn construct_3<U: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: U)
    where
        _Types0: json_parser::ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __alt::<INDEX, _Types0>::construct::<U>(&raw mut (*this).__head, IN_PLACE, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2<U: Copy>(p1: in_place_index_t<0>, __args: U) -> Self
    where
        _Types0: modules_fuzztest::New<U, false, (), (), (), false>,
    {
        Self { __head: __alt::<INDEX, _Types0>::new_2::<U>(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> UnionAvailable_3<1, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn construct_2(this: *mut Self, p1: in_place_index_t<2>, __args: *const vector<T, allocator<T>>)
    where
        vector<T, allocator<T>>:
            json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        UnionAvailable_2::<
            2,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            UnionAvailable_5<3, vector<T, allocator<T>>, 4>,
        >::construct_with_args::<*const vector<T, allocator<T>>>((*this).__tail(), IN_PLACE_INDEX_1, __args);
    }
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionAvailable_5<INDEX, _Types0, N> {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: T)
    where
        _Types0: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __alt::<INDEX, _Types0>::construct::<T>(&raw mut (*this).__head, IN_PLACE, __args);
    }

    #[inline]
    pub unsafe fn with_args_move(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        Self { __head: __alt::<INDEX, _Types0>::new_move(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn with_args<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        _Types0: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        Self { __head: __alt::<INDEX, _Types0>::new_2::<T>(IN_PLACE, __args) }
    }
}

#[cfg(feature = "unittests")]
impl UnionTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn with_args_args<T: Copy, _Args0: Copy>(p1: in_place_index_t<1>, __args: T) -> Self
    where
        UnionElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple: New_8<T, _Args0>,
    {
        Self {
            __tail: <UnionElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple as New_8<T, _Args0>>::new(
                IN_PLACE_INDEX_0,
                __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_args<T: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: T)
    where
        tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>:
            json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        AltTupleVariantTupleVariantTupleListTuple::construct::<T>((*this).__head(), IN_PLACE, __args);
    }
}

impl<const INDEX: usize, _Types0: Copy, T: Copy, const N: usize, const M: usize>
    UnionAvailable_2<INDEX, _Types0, vector<T, allocator<T>>, UnionAvailable_5<N, vector<T, allocator<T>>, M>>
{
    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<1>) -> Self {
        let mut this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() = UnionAvailable_5::<N, vector<T, allocator<T>>, M>::new(IN_PLACE_INDEX_0);
        this
    }
}

impl UnionMonostateErr {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: Err<monostate>) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = AltMonostate::new(IN_PLACE, __args);
        this
    }
}

#[cfg(feature = "unittests")]
impl UnionUsizeAvailable {
    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: f64) -> Self {
        Self { __tail: UnionF64::new_in_place_index_t(IN_PLACE_INDEX_0, __args), _of: std::marker::PhantomData }
    }
}

impl<_Types0: Copy> UnionAvailable_5<2, _Types0, 3> {
    #[inline]
    pub unsafe fn with_args_2(p1: in_place_index_t<0>, __args: *const _Types0) -> Self {
        Self { __head: __alt::<2, _Types0>::new_3(IN_PLACE, __args) }
    }
}

impl<const INDEX: usize, T: Copy, const N: usize> UnionAvailable_5<INDEX, vector<T, allocator<T>>, N> {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        Self { __head: __alt::<INDEX, vector<T, allocator<T>>>::from_in_place_t(IN_PLACE) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_3<
    const DESTRUCTIBLE_TRAIT: i32,
    _Types0,
    _Types1,
    _Types2,
    _Types3,
    T = UnionValueMatchWildcard<_Types0, _Types3>,
> {
    pub __data: T,
    pub __index: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2, _Types3)>,
}

#[cfg(feature = "unittests")]
pub type BaseCopyableAnyCopyableAny =
    __base_3<1, CopyableAny, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny0CopyableAny>;

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_5,
    {
        <T as Destroy_5>::destroy(&raw mut (*this).__data);
    }

    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self
    where
        T: New_4,
    {
        Self { __data: <T as New_4>::new(__tag), __index: 255, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0<U: Copy>(p1: in_place_index_t<0>, __args: U) -> Self
    where
        T: v8_persistent_handle::New<in_place_index_t<0>, U, _Types0>,
    {
        Self {
            __data: <T as v8_persistent_handle::New<in_place_index_t<0>, U, _Types0>>::new(IN_PLACE_INDEX_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == VARIANT_NPOS }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { VARIANT_NPOS } else { (*this).__index as usize }
    }

    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_2(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base<const DESTRUCTIBLE_TRAIT: i32, _Types0, _Types1, _Types2, T> {
    pub __data: T,
    pub __index: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type BaseCopyableAnyCopyableAnyListTuple =
    __base<1, CopyableAny, tuple<ListCopyableAny>, tuple<ListString>, UnionCopyableAny0CopyableAnyListTuple>;

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> __base<1, _Types0, _Types1, _Types2, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_4,
    {
        <T as Destroy_4>::destroy(&raw mut (*this).__data);
    }

    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self
    where
        T: New_5,
    {
        Self { __data: <T as New_5>::new(__tag), __index: 255, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_2(this: *mut Self) -> *mut Self { this }
}

#[cfg(feature = "unittests")]
pub type BaseElementOfImplCorpusTypeI8U8 = __base_3<
    1,
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorWasmType,
    UnionElementOfImplCorpusTypeI8U8,
>;

#[cfg(feature = "unittests")]
pub type BaseElementOfImplCorpusTypeI8U16 = __base_3<
    1,
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorU16Allocator,
    UnionElementOfImplCorpusTypeI8U16,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_2<const DESTRUCTIBLE_TRAIT: i32, _Types0, _Types1, T = UnionAvailable_4<0, _Types0, _Types1, 1, 2>> {
    pub __data: T,
    pub __index: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

pub type BaseI32Available = __base_2<1, i32, basic_string<i8>, UnionI32String>;

impl<_Types0: Copy, _Types1: Copy, T: Copy> __base_2<1, _Types0, _Types1, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(&raw mut (*this).__data);
    }

    #[inline]
    pub unsafe fn construct<U: Copy, _Args0: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: U)
    where
        T: Construct<1, U, _Args0>,
    {
        <T as Construct<1, U, _Args0>>::construct(&raw mut (*this).__data, IN_PLACE_INDEX_1, __args);
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn construct_0(this: *mut Self, p1: in_place_index_t<0>, __args: *mut _Types0)
    where
        T: Construct_4<*mut _Types0, _Types0>,
    {
        <T as Construct_4<*mut _Types0, _Types0>>::construct(&raw mut (*this).__data, IN_PLACE_INDEX_0, __args);
        (*this).__index = 0;
    }

    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

#[cfg(feature = "unittests")]
pub type BaseMonostateRegexpDFAEdge =
    __base<1, monostate, VectorRegexpDFAEdgeAllocator, VectorASTNodeAllocator, UnionMonostateRegexpDFAEdge>;

#[cfg(feature = "unittests")]
pub type BaseElementOfImplCorpusTypeTupleVariantTupleListTuple = __base<
    1,
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    UnionElementOfImplCorpusTypeTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type BaseTuple = __base_2<
    1,
    tuple_2<ListVariant, ElementOfImplCorpusType>,
    tuple_2<ListVariant, ElementOfImplCorpusType>,
    UnionTupleListTupleVariantTupleListTuple0,
>;

pub type BaseString = __base_2<1, Ok<basic_string<i8>>, Err<TemporalError>>;

pub type BaseDuration = __base_2<1, Ok<UniquePtrDuration>, Err<TemporalError>>;

pub type BaseInstant = __base_2<1, Ok<UniquePtrInstant>, Err<TemporalError>>;

pub type BaseParsedDate = __base_2<1, Ok<UniquePtrParsedDate>, Err<TemporalError>>;

pub type BaseParsedDateTime = __base_2<1, Ok<UniquePtrParsedDateTime>, Err<TemporalError>>;

pub type BaseParsedZonedDateTime = __base_2<1, Ok<UniquePtrParsedZonedDateTime>, Err<TemporalError>>;

pub type BasePlainDate = __base_2<1, Ok<UniquePtrPlainDate>, Err<TemporalError>>;

pub type BasePlainDateTime = __base_2<1, Ok<UniquePtrPlainDateTime>, Err<TemporalError>>;

pub type BasePlainMonthDay = __base_2<1, Ok<UniquePtrPlainMonthDay>, Err<TemporalError>>;

pub type BasePlainTime = __base_2<1, Ok<UniquePtrPlainTime>, Err<TemporalError>>;

pub type BasePlainYearMonth = __base_2<1, Ok<UniquePtrPlainYearMonth>, Err<TemporalError>>;

pub type BaseProvider = __base_2<1, Ok<UniquePtrProvider>, Err<monostate>, UnionProvider>;

pub type BaseZonedDateTime = __base_2<1, Ok<UniquePtrZonedDateTime>, Err<TemporalError>>;

pub type BaseOwnedRelativeTo = __base_2<1, Ok<OwnedRelativeTo>, Err<TemporalError>>;

#[cfg(feature = "unittests")]
pub type BaseFunctionType = __base<1, FunctionType, StructType, ArrayType, UnionFunctionType>;

pub type BaseI8 = __base_2<0, i8, ElementOfImplCorpusType, UnionI8>;

pub type BaseElementOfImplCorpusTypeElementOfImplCorpusType = __base<
    0,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    UnionElementOfImplCorpusTypeElementOfImplCorpusType,
>;

pub type BaseElementOfImplCorpusTypeI32 = __base_2<0, ElementOfImplCorpusType, i32, UnionElementOfImplCorpusTypeI32>;

pub type BaseElementOfImplCorpusTypeU32 = __base_2<0, ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32>;

#[cfg(feature = "unittests")]
pub type BaseExitCodeT = __base_2<0, ExitCodeT, SignalT, UnionExitCodeT>;

pub type BaseI32TriviallyAvailable = __base_2<0, i32, pair<Register, ValueKind>, UnionI32Register>;

pub type BaseMonostateCompareOperationHint =
    __base<0, monostate, CompareOperationHint, BinaryOperationHint, UnionMonostateCompareOperationHint>;

#[cfg(feature = "unittests")]
pub type BaseElementOfImplCorpusTypeTuple = __base_2<
    0,
    tuple<usize>,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    UnionElementOfImplCorpusTypeTuple0,
>;

#[cfg(feature = "unittests")]
pub type BaseElementOfImplCorpusTypeTupleVariantTuple = __base_2<
    0,
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    tuple<tuple<usize>>,
    UnionElementOfImplCorpusTypeTupleVariantTuple,
>;

pub type BaseBool = __base_2<0, Ok<bool>, Err<TemporalError>, UnionBool>;

pub type BaseF64 = __base_2<0, Ok<f64>, Err<TemporalError>, UnionOk<Ok<f64>>>;

pub type BaseIsize = __base_2<0, Ok<isize>, Err<TemporalError>, UnionOk<Ok<isize>>>;

pub type BaseI8Ok = __base_2<0, Ok<i8>, Err<TemporalError>, UnionI8Ok>;

pub type BaseTimeZone = __base_2<0, Ok<TimeZone>, Err<TemporalError>, UnionTimeZone>;

pub type BaseWasmModuleObject = __base_2<0, Local<WasmModuleObject>, Local<Value>, UnionWasmModuleObject>;

pub type BaseHistogramUpdate =
    __base<0, HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate, UnionHistogramUpdate>;

pub type BasePageIterator = __base_2<
    0,
    PageIteratorImpl<NormalPage, *mut NormalPage>,
    PageIteratorImpl<LargePage, *mut LargePage>,
    UnionPageIterator,
>;

pub type BaseZone = __base_2<0, *mut Zone, *mut AccountingAllocator, UnionZone>;

pub type BaseOptionMatchWildcardChangeOpAssumption = __base<
    0,
    OptionMatchWildcard<ChangeOpAssumption>,
    ChangeOpAssumption,
    *mut ChangeOpAssumption,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type BaseOptionMatchWildcardChangeOpKind =
    __base<0, OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind, UnionOptionMatchWildcardChangeOpKind>;

pub type BaseOptionMatchWildcardRegisterRepresentation = __base<
    0,
    OptionMatchWildcard<RegisterRepresentation>,
    RegisterRepresentation,
    *mut RegisterRepresentation,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type BaseOptionMatchWildcardWordBinopOpKind = __base<
    0,
    OptionMatchWildcard<WordBinopOpKind>,
    WordBinopOpKind,
    *mut WordBinopOpKind,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type BaseOptionMatchWildcardWordRepresentation = __base<
    0,
    OptionMatchWildcard<WordRepresentation>,
    WordRepresentation,
    *mut WordRepresentation,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type BaseValueMatchWildcardF32 = __base_3<0, ValueMatchWildcard<FloatWithBits<32>>, OpIndex, *mut OpIndex, f32>;

pub type BaseValueMatchWildcard = __base<0, ValueMatchWildcardWord, OpIndex, *mut OpIndex, UnionValueMatchWildcard_2>;

pub type BaseValueMatchWildcardU32 = __base_3<0, ValueMatchWildcard<WordWithBits<32>>, OpIndex, *mut OpIndex, u32>;

pub type BaseValueMatchWildcardUsize = __base_3<0, ValueMatchWildcard<WordWithBits<64>>, OpIndex, *mut OpIndex, usize>;

pub type BaseFlag = __base_2<0, Flag, Flag, UnionFlag>;

pub type BaseGenericKind = __base_2<0, GenericKind, u32, UnionGenericKind>;

#[cfg(feature = "testing")]
pub type BaseWasmValuePrintSymbol = __base_2<0, WasmValue, PrintSymbol, UnionWasmValuePrintSymbol>;

pub type BaseWasmValueMessageTemplate = __base_2<0, WasmValue, MessageTemplate, UnionWasmValueMessageTemplate>;

#[cfg(feature = "unittests")]
pub type BaseNumType = __base_2<0, NumType, RefType, UnionNumType>;

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy> Destroy_2
    for __base_3<1, _Types0, _Types1, _Types2, _Types3, T>
where
    T: Destroy_5,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __base_3::<1, _Types0, _Types1, _Types2, _Types3, T>::destroy(this) }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> Destroy_2 for __base<1, _Types0, _Types1, _Types2, T>
where
    T: Destroy_4,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __base::<1, _Types0, _Types1, _Types2, T>::destroy(this) }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> Destroy_2 for __base_2<1, _Types0, _Types1, T>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __base_2::<1, _Types0, _Types1, T>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Destroy_2 for BaseMonostateUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BaseMonostateUsize::destroy(this) }
}

impl<const DESTRUCTIBLE_TRAIT: i32, _Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    __base_3<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, _Types3, T>
{
    #[inline]
    pub unsafe fn new_in_place_index_t<U: Copy, _Args0: Copy>(p1: in_place_index_t<2>, __args: *mut U) -> Self
    where
        T: New<2, *mut U, _Args0>,
    {
        Self {
            __data: <T as New<2, *mut U, _Args0>>::new(IN_PLACE_INDEX_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3<U: Copy, _Args0: Copy>(p1: in_place_index_t<3>, __args: U) -> Self
    where
        T: New<3, U, _Args0>,
    {
        Self {
            __data: <T as New<3, U, _Args0>>::new(IN_PLACE_INDEX_3, __args),
            __index: 3,
            _of: std::marker::PhantomData,
        }
    }
}

impl<const DESTRUCTIBLE_TRAIT: i32, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    __base<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, T>
{
    #[inline]
    pub unsafe fn from_in_place_index_t<U: Copy>(p1: in_place_index_t<0>, __args: U) -> Self
    where
        T: v8_persistent_handle::New<in_place_index_t<0>, U, _Types0>,
    {
        Self {
            __data: <T as v8_persistent_handle::New<in_place_index_t<0>, U, _Types0>>::new(IN_PLACE_INDEX_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_1<U: Copy, _Args0: Copy>(p1: in_place_index_t<1>, __args: U) -> Self
    where
        T: New<1, U, _Args0>,
    {
        Self {
            __data: <T as New<1, U, _Args0>>::new(IN_PLACE_INDEX_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_2<U: Copy, _Args0: Copy>(p1: in_place_index_t<2>, __args: U) -> Self
    where
        T: New<2, U, _Args0>,
    {
        Self {
            __data: <T as New<2, U, _Args0>>::new(IN_PLACE_INDEX_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == VARIANT_NPOS }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { VARIANT_NPOS } else { (*this).__index as usize }
    }

    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl<_Types0: Copy, T: Copy, U: Copy, V: Copy> __base<1, _Types0, tuple<list<T, allocator<T>>>, tuple<U>, V> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut tuple<list<T, allocator<T>>>)
    where
        V: Construct<1, *mut tuple<list<T, allocator<T>>>, tuple<list<T, allocator<T>>>>,
    {
        <V as Construct<1, *mut tuple<list<T, allocator<T>>>, tuple<list<T, allocator<T>>>>>::construct(
            &raw mut (*this).__data,
            IN_PLACE_INDEX_1,
            __args,
        );
        (*this).__index = 1;
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __base_3<
        1,
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<T, allocator<T>>,
        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut ListI8VariantTupleAllocator) {
        <__union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>>::construct_with_args_1::<
            *mut ListI8VariantTupleAllocator,
        >(&raw mut (*this).__data, IN_PLACE_INDEX_1, __args);
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn construct_2(this: *mut Self, p1: in_place_index_t<2>, __args: *mut ListI8TupleAllocator) {
        <__union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>>::construct_with_args::<
            *mut ListI8TupleAllocator,
            ListI8TupleAllocator,
        >(&raw mut (*this).__data, IN_PLACE_INDEX_2, __args);
        (*this).__index = 2;
    }
}

impl<const DESTRUCTIBLE_TRAIT: i32, _Types0: Copy, _Types1: Copy, T: Copy>
    __base_2<DESTRUCTIBLE_TRAIT, _Types0, _Types1, T>
{
    #[inline]
    pub unsafe fn from_in_place_index_t_2<U: Copy, _Args0: Copy>(p1: in_place_index_t<0>, __args: U) -> Self
    where
        T: v8_persistent_handle::New<in_place_index_t<0>, U, _Args0>,
    {
        Self {
            __data: <T as v8_persistent_handle::New<in_place_index_t<0>, U, _Args0>>::new(IN_PLACE_INDEX_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t<U: Copy>(p1: in_place_index_t<1>, __args: U) -> Self
    where
        T: New<1, U, _Types1>,
    {
        Self {
            __data: <T as New<1, U, _Types1>>::new(IN_PLACE_INDEX_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == VARIANT_NPOS }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { VARIANT_NPOS } else { (*this).__index as usize }
    }
}

#[cfg(feature = "unittests")]
impl BaseMonostateUsize {
    #[inline]
    pub unsafe fn construct<T: Copy, _Args0: Copy>(this: *mut Self, p1: in_place_index_t<3>, __args: T)
    where
        basic_string<i8>: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        UnionMonostateUsize::construct_with_args::<T, _Args0>(&raw mut (*this).__data, IN_PLACE_INDEX_3, __args);
        (*this).__index = 3;
    }
}

impl<_Types0: Copy, _Types1: Copy> __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>> {
    #[inline]
    pub unsafe fn from_in_place_index_t_move(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        Self {
            __data: UnionTriviallyAvailable::<0, _Types0, _Types1, 1, 2>::new_2(IN_PLACE_INDEX_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl BaseTimeZone {
    #[inline]
    pub unsafe fn from_in_place_index_t_time_zone(p1: in_place_index_t<0>, __args: *mut Ok<TimeZone>) -> Self {
        Self {
            __data: UnionTimeZone::new_time_zone(IN_PLACE_INDEX_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl BaseHistogramUpdate {
    #[inline]
    pub unsafe fn from_in_place_index_t_timed_histogram_update(
        p1: in_place_index_t<1>,
        __args: *mut TimedHistogramUpdate,
    ) -> Self {
        Self {
            __data: UnionHistogramUpdate::new_timed_histogram_update(IN_PLACE_INDEX_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_stats_counter_update(
        p1: in_place_index_t<2>,
        __args: *mut StatsCounterUpdate,
    ) -> Self {
        Self {
            __data: UnionHistogramUpdate::new_stats_counter_update(IN_PLACE_INDEX_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types1: Copy>
    __base<
        0,
        OptionMatchWildcard<_Types1>,
        _Types1,
        *mut _Types1,
        UnionTriviallyAvailable_3<
            0,
            OptionMatchWildcard<_Types1>,
            _Types1,
            *mut _Types1,
            UnionTriviallyAvailable_2<1, _Types1, *mut _Types1, 2, 3>,
        >,
    >
{
    #[inline]
    pub unsafe fn from_in_place_index_t_ptr_ref(p1: in_place_index_t<2>, __args: *mut _Types1) -> Self {
        Self {
            __data: UnionTriviallyAvailable_3::<
                0,
                OptionMatchWildcard<_Types1>,
                _Types1,
                *mut _Types1,
                UnionTriviallyAvailable_2<1, _Types1, *mut _Types1, 2, 3>,
            >::new_ptr_ref(IN_PLACE_INDEX_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl BaseValueMatchWildcard {
    #[inline]
    pub unsafe fn from_in_place_index_t_word(p1: in_place_index_t<2>, __args: *mut V<UntaggedUnionWord32>) -> Self {
        Self {
            __data: UnionValueMatchWildcard_2::new_word(IN_PLACE_INDEX_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> __base_2<0, _Types0, _Types1, T> {
    #[inline]
    pub unsafe fn valueless_by_exception_2(self) -> bool { self.index_2() == VARIANT_NPOS }

    #[inline]
    pub unsafe fn index_2(self) -> usize { if self.__index == 255 { VARIANT_NPOS } else { self.__index as usize } }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> __base<0, _Types0, _Types1, _Types2, T> {
    #[inline]
    pub unsafe fn valueless_by_exception_2(self) -> bool { self.index_2() == VARIANT_NPOS }

    #[inline]
    pub unsafe fn index_2(self) -> usize { if self.__index == 255 { VARIANT_NPOS } else { self.__index as usize } }
}

impl<T: Copy, _Types3: Copy> __base_3<0, ValueMatchWildcard<T>, OpIndex, *mut OpIndex, _Types3> {
    #[inline]
    pub unsafe fn valueless_by_exception_2(self) -> bool { self.index_2() == VARIANT_NPOS }

    #[inline]
    pub unsafe fn index_2(self) -> usize { if self.__index == 255 { VARIANT_NPOS } else { self.__index as usize } }
}

pub trait New_10: Sized {
    unsafe fn new(__tag: __valueless_t) -> Self;
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy> New_10
    for __base_3<1, _Types0, _Types1, _Types2, _Types3, T>
where
    T: New_4,
{
    #[inline(always)]
    unsafe fn new(__tag: __valueless_t) -> Self { __base_3::<1, _Types0, _Types1, _Types2, _Types3, T>::new(__tag) }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> New_10 for __base<1, _Types0, _Types1, _Types2, T>
where
    T: New_5,
{
    #[inline(always)]
    unsafe fn new(__tag: __valueless_t) -> Self { __base::<1, _Types0, _Types1, _Types2, T>::new(__tag) }
}

#[cfg(feature = "unittests")]
impl New_10 for BaseMonostateUsize {
    #[inline(always)]
    unsafe fn new(__tag: __valueless_t) -> Self { BaseMonostateUsize::new(__tag) }
}

#[cfg(feature = "unittests")]
impl New_10 for BaseTuple {
    #[inline(always)]
    unsafe fn new(__tag: __valueless_t) -> Self { BaseTuple::new(__tag) }
}

pub trait New_2<const N: usize, T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, __args: T) -> Self;
}

pub trait Construct_2<const N: usize, T, _Args0>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<N>, __args: T);
}

pub trait New_9: Sized {
    unsafe fn new(p1: in_place_index_t<0>) -> Self;
}

impl<U: Copy, _Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy> New_2<0, U, _Types0>
    for __base_3<1, _Types0, _Types1, _Types2, _Types3, T>
where
    T: v8_persistent_handle::New<in_place_index_t<0>, U, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: U) -> Self {
        __base_3::<1, _Types0, _Types1, _Types2, _Types3, T>::new_in_place_index_t_0::<U>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_2<1, *mut CopyableAny, CopyableAny> for BaseCopyableAnyCopyableAny {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: *mut CopyableAny) -> Self {
        BaseCopyableAnyCopyableAny::new_in_place_index_t_1(p1, __args)
    }
}

impl<
    U: Copy,
    _Args0: Copy,
    const DESTRUCTIBLE_TRAIT: i32,
    _Types0: Copy,
    _Types1: Copy,
    _Types2: Copy,
    _Types3: Copy,
    T: Copy,
> New_2<2, *mut U, _Args0> for __base_3<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, _Types3, T>
where
    T: New<2, *mut U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: *mut U) -> Self {
        __base_3::<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, _Types3, T>::new_in_place_index_t::<U, _Args0>(
            p1, __args,
        )
    }
}

impl<
    U: Copy,
    _Args0: Copy,
    const DESTRUCTIBLE_TRAIT: i32,
    _Types0: Copy,
    _Types1: Copy,
    _Types2: Copy,
    _Types3: Copy,
    T: Copy,
> New_2<3, U, _Args0> for __base_3<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, _Types3, T>
where
    T: New<3, U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: U) -> Self {
        __base_3::<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, _Types3, T>::new_in_place_index_t_3::<U, _Args0>(
            p1, __args,
        )
    }
}

impl<U: Copy, _Types0: Copy, const DESTRUCTIBLE_TRAIT: i32, _Types1: Copy, _Types2: Copy, T: Copy> New_2<0, U, _Types0>
    for __base<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, T>
where
    T: v8_persistent_handle::New<in_place_index_t<0>, U, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: U) -> Self {
        __base::<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, T>::from_in_place_index_t::<U>(p1, __args)
    }
}

impl<T: Copy, _Types0: Copy, U: Copy, V: Copy>
    Construct_2<1, *mut tuple<list<T, allocator<T>>>, tuple<list<T, allocator<T>>>>
    for __base<1, _Types0, tuple<list<T, allocator<T>>>, tuple<U>, V>
where
    V: Construct<1, *mut tuple<list<T, allocator<T>>>, tuple<list<T, allocator<T>>>>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut tuple<list<T, allocator<T>>>) {
        __base::<1, _Types0, tuple<list<T, allocator<T>>>, tuple<U>, V>::construct(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl Construct_2<2, *mut tuple<ListString>, tuple<ListString>> for BaseCopyableAnyCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: *mut tuple<ListString>) {
        BaseCopyableAnyCopyableAnyListTuple::construct_string(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Construct_2<1, *mut ListI8VariantTupleAllocator, ListI8VariantTupleAllocator>
    for __base_3<
        1,
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<T, allocator<T>>,
        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
    >
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut ListI8VariantTupleAllocator) {
        __base_3::<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >::construct(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Construct_2<2, *mut ListI8TupleAllocator, ListI8TupleAllocator>
    for __base_3<
        1,
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<T, allocator<T>>,
        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
    >
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: *mut ListI8TupleAllocator) {
        __base_3::<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >::construct_2(this, p1, __args)
    }
}

impl<U: Copy, _Args0: Copy, const DESTRUCTIBLE_TRAIT: i32, _Types0: Copy, _Types1: Copy, T: Copy> New_2<0, U, _Args0>
    for __base_2<DESTRUCTIBLE_TRAIT, _Types0, _Types1, T>
where
    T: v8_persistent_handle::New<in_place_index_t<0>, U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: U) -> Self {
        __base_2::<DESTRUCTIBLE_TRAIT, _Types0, _Types1, T>::from_in_place_index_t_2::<U, _Args0>(p1, __args)
    }
}

#[cfg(feature = "fuzzers")]
impl New_9 for BaseI32Available {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>) -> Self { BaseI32Available::from_in_place_index_t_string(p1) }
}

impl<U: Copy, _Args0: Copy, _Types0: Copy, _Types1: Copy, T: Copy> Construct_2<1, U, _Args0>
    for __base_2<1, _Types0, _Types1, T>
where
    T: Construct<1, U, _Args0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: U) {
        __base_2::<1, _Types0, _Types1, T>::construct::<U, _Args0>(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_9 for BaseMonostateRegexpDFAEdge {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>) -> Self { BaseMonostateRegexpDFAEdge::from_in_place_index_t_available(p1) }
}

impl<U: Copy, _Args0: Copy, const DESTRUCTIBLE_TRAIT: i32, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    New_2<1, U, _Args0> for __base<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, T>
where
    T: New<1, U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: U) -> Self {
        __base::<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, T>::from_in_place_index_t_1::<U, _Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl Construct_2<2, *mut VectorASTNodeAllocator, *mut VectorASTNodeAllocator> for BaseMonostateRegexpDFAEdge {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: *mut VectorASTNodeAllocator) {
        BaseMonostateRegexpDFAEdge::construct_ast_node(this, p1, __args)
    }
}

impl<U: Copy, _Args0: Copy, const DESTRUCTIBLE_TRAIT: i32, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    New_2<2, U, _Args0> for __base<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, T>
where
    T: New<2, U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: U) -> Self {
        __base::<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, T>::from_in_place_index_t_2::<U, _Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_9 for BaseMonostateUsize {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>) -> Self { BaseMonostateUsize::from_in_place_index_t_0(p1) }
}

#[cfg(feature = "unittests")]
impl New_2<1, usize, usize> for BaseMonostateUsize {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: usize) -> Self {
        BaseMonostateUsize::from_in_place_index_t_1(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_2<2, f64, f64> for BaseMonostateUsize {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: f64) -> Self {
        BaseMonostateUsize::from_in_place_index_t_2(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Args0: Copy> Construct_2<3, T, _Args0> for BaseMonostateUsize
where
    basic_string<i8>: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<3>, __args: T) {
        BaseMonostateUsize::construct::<T, _Args0>(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl
    Construct_2<
        0,
        *mut tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
        tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
    > for BaseElementOfImplCorpusTypeTupleVariantTupleListTuple
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
    ) {
        BaseElementOfImplCorpusTypeTupleVariantTupleListTuple::construct_element_of_impl_corpus_type(this, p1, __args)
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> Construct_2<0, *mut _Types0, _Types0> for __base_2<1, _Types0, _Types1, T>
where
    T: Construct_4<*mut _Types0, _Types0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>, __args: *mut _Types0) {
        __base_2::<1, _Types0, _Types1, T>::construct_0(this, p1, __args)
    }
}

impl<U: Copy, _Types1: Copy, const DESTRUCTIBLE_TRAIT: i32, _Types0: Copy, T: Copy> New_2<1, U, _Types1>
    for __base_2<DESTRUCTIBLE_TRAIT, _Types0, _Types1, T>
where
    T: New<1, U, _Types1>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: U) -> Self {
        __base_2::<DESTRUCTIBLE_TRAIT, _Types0, _Types1, T>::from_in_place_index_t::<U>(p1, __args)
    }
}

pub trait Index_2: Sized {
    unsafe fn index(this: *const Self) -> usize;
}

impl<const DESTRUCTIBLE_TRAIT: i32, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> Index_2
    for __base<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, T>
{
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize {
        __base::<DESTRUCTIBLE_TRAIT, _Types0, _Types1, _Types2, T>::index(this)
    }
}

impl<const DESTRUCTIBLE_TRAIT: i32, _Types0: Copy, _Types1: Copy, T: Copy> Index_2
    for __base_2<DESTRUCTIBLE_TRAIT, _Types0, _Types1, T>
{
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { __base_2::<DESTRUCTIBLE_TRAIT, _Types0, _Types1, T>::index(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DtorTriviallyAvailable<_Traits, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type DtorElementOfImplCorpusType = DtorTriviallyAvailable<__traits_3<i8, ElementOfImplCorpusType>, BaseI8>;

impl<_Traits: Copy, T: Copy> DtorTriviallyAvailable<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_2<N, U, V>,
    {
        Self { base: <T as New_2<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }
}

pub trait New_16<const N: usize, T, U>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, p2: T) -> Self;
}

pub type DtorI32 = DtorTriviallyAvailable<__traits_3<ElementOfImplCorpusType, i32>, BaseElementOfImplCorpusTypeI32>;

pub type DtorU32ElementOfImplCorpusType =
    DtorTriviallyAvailable<__traits_3<ElementOfImplCorpusType, u32>, BaseElementOfImplCorpusTypeU32>;

#[cfg(feature = "unittests")]
pub type DtorSignalT = DtorTriviallyAvailable<__traits_3<ExitCodeT, SignalT>, BaseExitCodeT>;

impl<T: Copy, U: Copy>
    DtorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_move(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: __base_2::<0, T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>::from_in_place_index_t_move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl DtorTriviallyAvailable<TraitsTimeZone, BaseTimeZone> {
    #[inline]
    pub unsafe fn new_time_zone(p1: in_place_index_t<0>, p2: *mut Ok<TimeZone>) -> Self {
        Self { base: BaseTimeZone::from_in_place_index_t_time_zone(p1, p2), _of: std::marker::PhantomData }
    }
}

impl DtorTriviallyAvailable<TraitsHistogramUpdate, BaseHistogramUpdate> {
    #[inline]
    pub unsafe fn new_histogram_update_stats_counter_update(
        p1: in_place_index_t<2>,
        p2: *mut StatsCounterUpdate,
    ) -> Self {
        Self {
            base: BaseHistogramUpdate::from_in_place_index_t_stats_counter_update(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_histogram_update_timed_histogram_update(
        p1: in_place_index_t<1>,
        p2: *mut TimedHistogramUpdate,
    ) -> Self {
        Self {
            base: BaseHistogramUpdate::from_in_place_index_t_timed_histogram_update(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type DtorAccountingAllocator = DtorTriviallyAvailable<__traits_3<*mut Zone, *mut AccountingAllocator>, BaseZone>;

impl<T: Copy>
    DtorTriviallyAvailable<
        __traits_2<OptionMatchWildcard<T>, T, *mut T>,
        __base<
            0,
            OptionMatchWildcard<T>,
            T,
            *mut T,
            UnionTriviallyAvailable_3<
                0,
                OptionMatchWildcard<T>,
                T,
                *mut T,
                UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_ptr_ref(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: __base::<
                0,
                OptionMatchWildcard<T>,
                T,
                *mut T,
                UnionTriviallyAvailable_3<
                    0,
                    OptionMatchWildcard<T>,
                    T,
                    *mut T,
                    UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                >,
            >::from_in_place_index_t_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl DtorTriviallyAvailable<TraitsValueMatchWildcard, BaseValueMatchWildcard> {
    #[inline]
    pub unsafe fn new_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<UntaggedUnionWord32>) -> Self {
        Self { base: BaseValueMatchWildcard::from_in_place_index_t_word(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type DtorFlag = DtorTriviallyAvailable<__traits_3<Flag, Flag>, BaseFlag>;

pub type DtorU32GenericKind = DtorTriviallyAvailable<__traits_3<GenericKind, u32>, BaseGenericKind>;

#[cfg(feature = "testing")]
pub type DtorPrintSymbol = DtorTriviallyAvailable<__traits_3<WasmValue, PrintSymbol>, BaseWasmValuePrintSymbol>;

pub type DtorMessageTemplate =
    DtorTriviallyAvailable<__traits_3<WasmValue, MessageTemplate>, BaseWasmValueMessageTemplate>;

#[cfg(feature = "unittests")]
pub type DtorRefType = DtorTriviallyAvailable<__traits_3<NumType, RefType>, BaseNumType>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> New_16<N, U, V> for DtorTriviallyAvailable<_Traits, T>
where
    T: New_2<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self {
        DtorTriviallyAvailable::<_Traits, T>::new::<N, U, V>(p1, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy> DtorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>> {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) { (*this).base.__index = 255; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor<_Traits, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy, T: Copy> __dtor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_2<N, U, V>,
    {
        Self { base: <T as New_2<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self
    where
        T: New_10,
    {
        Self { base: <T as New_10>::new(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: U)
    where
        T: Construct_2<N, U, V>,
    {
        <T as Construct_2<N, U, V>>::construct(this as *mut T, p1, p2);
    }

    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<0>) -> Self
    where
        T: New_9,
    {
        Self { base: <T as New_9>::new(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: Destroy_3,
        T: Destroy_2,
    {
        <Self as Destroy_3>::__destroy(this);
        <T as Destroy_2>::destroy(this as *mut T);
    }
}

pub trait New_12<T>: Sized {
    unsafe fn new(p1: T) -> Self;
}

pub trait Destroy_3: Sized {
    unsafe fn __destroy(this: *mut Self);
}

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> New_16<N, U, V> for __dtor<_Traits, T>
where
    T: New_2<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self {
        __dtor::<_Traits, T>::new_in_place_index_t::<N, U, V>(p1, p2)
    }
}

impl<_Traits: Copy, T: Copy> New_12<__valueless_t> for __dtor<_Traits, T>
where
    T: New_10,
{
    #[inline(always)]
    unsafe fn new(p1: __valueless_t) -> Self { __dtor::<_Traits, T>::new(p1) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Destroy_3 for __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>
where
    VisitationBase: VisitAlt<T, U, V, W, X, DestroyClosure<__traits<T, U, V, W>>, *mut Self>,
{
    #[inline(always)]
    unsafe fn __destroy(this: *mut Self) {
        __dtor::<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>::__destroy_2(this)
    }
}

impl<const N: usize, T: Copy, _Traits: Copy> js_operator::Call<*mut __alt<N, T>, __alt<N, T>, 0, 0, ()>
    for DestroyClosure<_Traits>
where
    T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __alt: *mut __alt<N, T>) { DestroyClosure::<_Traits>::call::<N, T>(this, __alt) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Destroy_3 for __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>
where
    VisitationBase: VisitAlt_2<T, U, V, W, DestroyClosure<__traits_2<T, U, V>>, *mut Self>,
{
    #[inline(always)]
    unsafe fn __destroy(this: *mut Self) { __dtor::<__traits_2<T, U, V>, __base<1, T, U, V, W>>::__destroy(this) }
}

impl<_Traits: Copy, T: Copy> New_12<in_place_index_t<0>> for __dtor<_Traits, T>
where
    T: New_9,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>) -> Self { __dtor::<_Traits, T>::from_in_place_index_t(p1) }
}

impl<T: Copy, U: Copy, V: Copy> Destroy_3 for __dtor<__traits_3<T, U>, __base_2<1, T, U, V>>
where
    VisitationBase: VisitAlt_3<T, U, V, DestroyClosure<__traits_3<T, U>>, *mut Self>,
{
    #[inline(always)]
    unsafe fn __destroy(this: *mut Self) { __dtor::<__traits_3<T, U>, __base_2<1, T, U, V>>::__destroy_3(this) }
}

#[cfg(feature = "unittests")]
impl Destroy_3 for __dtor<TraitsMonostateUsize, BaseMonostateUsize> {
    #[inline(always)]
    unsafe fn __destroy(this: *mut Self) {
        __dtor::<TraitsMonostateUsize, BaseMonostateUsize>::__destroy_monostate(this)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>> {
    #[inline]
    pub unsafe fn __destroy_2(this: *mut Self)
    where
        VisitationBase: VisitAlt<T, U, V, W, X, DestroyClosure<__traits<T, U, V, W>>, *mut Self>,
    {
        if !__base_3::<1, T, U, V, W, X>::valueless_by_exception(this as *const __base_3<1, T, U, V, W, X>) {
            <VisitationBase as VisitAlt<T, U, V, W, X, DestroyClosure<__traits<T, U, V, W>>, *mut Self>>::__visit_alt(
                &mut DestroyClosure::<__traits<T, U, V, W>> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>> {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt_2<T, U, V, W, DestroyClosure<__traits_2<T, U, V>>, *mut Self>,
    {
        if !__base::<1, T, U, V, W>::valueless_by_exception(this as *const __base<1, T, U, V, W>) {
            <VisitationBase as VisitAlt_2<T, U, V, W, DestroyClosure<__traits_2<T, U, V>>, *mut Self>>::__visit_alt(
                &mut DestroyClosure::<__traits_2<T, U, V>> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }
}

impl<T: Copy, U: Copy, V: Copy> __dtor<__traits_3<T, U>, __base_2<1, T, U, V>> {
    #[inline]
    pub unsafe fn __destroy_3(this: *mut Self)
    where
        VisitationBase: VisitAlt_3<T, U, V, DestroyClosure<__traits_3<T, U>>, *mut Self>,
    {
        if !__base_2::<1, T, U, V>::valueless_by_exception(this as *const __base_2<1, T, U, V>) {
            <VisitationBase as VisitAlt_3<T, U, V, DestroyClosure<__traits_3<T, U>>, *mut Self>>::__visit_alt(
                &mut DestroyClosure::<__traits_3<T, U>> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DestroyClosure<_Traits> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy> DestroyClosure<_Traits> {
    #[inline]
    pub unsafe fn call<const N: usize, T: Copy>(this: *const Self, __alt: *mut __alt<N, T>)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __alt::<N, T>::destroy(__alt);
    }

    #[inline]
    pub unsafe fn call_alt_2<const N: usize, T: Copy>(this: *const Self, __alt: *mut __alt<N, vector<T, allocator<T>>>)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __alt::<N, vector<T, allocator<T>>>::destroy_5(__alt);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    DestroyClosure<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn call_alt<const N: usize, U: Copy>(
        this: *const Self,
        __alt: *mut __alt<N, list<tuple<U>, allocator<tuple<U>>>>,
    ) {
        __alt::<N, list<tuple<U>, allocator<tuple<U>>>>::destroy_4(__alt);
    }
}

#[cfg(feature = "unittests")]
impl DestroyClosure<TraitsTuple> {
    #[inline]
    pub unsafe fn call_alt_3<const N: usize>(
        this: *const Self,
        __alt: *mut __alt<N, tuple_2<ListVariant, ElementOfImplCorpusType>>,
    ) {
        __alt::<N, tuple_2<ListVariant, ElementOfImplCorpusType>>::destroy_2(__alt);
    }
}

impl<T: Copy> DestroyClosure<__traits_3<Ok<T>, Err<TemporalError>>> {
    #[inline]
    pub unsafe fn call_alt_4(this: *const Self, __alt: *mut __alt<0, Ok<T>>)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __alt::<0, Ok<T>>::destroy_3(__alt);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor<_Traits, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type CtorI8Traits = __ctor<__traits_3<i8, ElementOfImplCorpusType>, DtorElementOfImplCorpusType>;

impl<_Traits: Copy, T: Copy> __ctor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_16<N, U, V>,
    {
        Self { base: <T as New_16<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type CtorCopyableAnyCopyableAny =
    __ctor<TraitsCopyableAnyCopyableAny, __dtor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>>;

impl<_Traits: Copy, T: Copy> __ctor<_Traits, __dtor<_Traits, T>> {
    #[inline]
    pub unsafe fn new<U: Copy>(p1: U) -> Self
    where
        __dtor<_Traits, T>: New_12<U>,
    {
        Self { base: <__dtor<_Traits, T> as New_12<U>>::new(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __dtor<_Traits, T>: Destroy_3,
        T: Destroy_2,
    {
        __dtor::<_Traits, T>::destroy(this as *mut __dtor<_Traits, T>);
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: U)
    where
        T: Construct_2<N, U, V>,
    {
        __dtor::<_Traits, T>::construct::<N, U, V>(this as *mut __dtor<_Traits, T>, p1, p2);
    }
}

#[cfg(feature = "unittests")]
pub type CtorCopyableAnyCopyableAnyListTuple = __ctor<
    TraitsCopyableAnyCopyableAnyListTuple,
    __dtor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
>;

pub type CtorElementOfImplCorpusTypeTraitsElementOfImplCorpusType = __ctor<
    TraitsElementOfImplCorpusType,
    DtorTriviallyAvailable<TraitsElementOfImplCorpusType, BaseElementOfImplCorpusTypeElementOfImplCorpusType>,
>;

pub type CtorElementOfImplCorpusTypeTraitsI32 = __ctor<__traits_3<ElementOfImplCorpusType, i32>, DtorI32>;

#[cfg(feature = "unittests")]
pub type CtorElementOfImplCorpusTypeTraitsI8U8 =
    __ctor<TraitsElementOfImplCorpusTypeU8, __dtor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>>;

#[cfg(feature = "unittests")]
pub type CtorElementOfImplCorpusTypeTraitsI8U16 = __ctor<
    TraitsElementOfImplCorpusTypeU16,
    __dtor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
>;

pub type CtorElementOfImplCorpusTypeTraitsU32 =
    __ctor<__traits_3<ElementOfImplCorpusType, u32>, DtorU32ElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type CtorExitCodeT = __ctor<__traits_3<ExitCodeT, SignalT>, DtorSignalT>;

pub type CtorI32Register =
    __ctor<TraitsI32Register, DtorTriviallyAvailable<TraitsI32Register, BaseI32TriviallyAvailable>>;

pub type CtorI32String = __ctor<TraitsI32String, __dtor<TraitsI32String, BaseI32Available>>;

#[cfg(feature = "unittests")]
pub type CtorMonostateRegexpDFAEdge =
    __ctor<TraitsMonostateRegexpDFAEdge, __dtor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>>;

#[cfg(feature = "unittests")]
pub type CtorMonostateUsize = __ctor<TraitsMonostateUsize, __dtor<TraitsMonostateUsize, BaseMonostateUsize>>;

pub type CtorMonostateCompareOperationHint = __ctor<
    TraitsMonostateCompareOperationHint,
    DtorTriviallyAvailable<TraitsMonostateCompareOperationHint, BaseMonostateCompareOperationHint>,
>;

#[cfg(feature = "unittests")]
pub type CtorElementOfImplCorpusTypeTupleTraits = __ctor<
    TraitsElementOfImplCorpusTypeTuple,
    DtorTriviallyAvailable<TraitsElementOfImplCorpusTypeTuple, BaseElementOfImplCorpusTypeTuple>,
>;

#[cfg(feature = "unittests")]
pub type CtorElementOfImplCorpusTypeTupleVariantTupleListTupleTraits = __ctor<
    TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
    __dtor<
        TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
        BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    >,
>;

#[cfg(feature = "unittests")]
pub type CtorList = __ctor<TraitsTuple, __dtor<TraitsTuple, BaseTuple>>;

#[cfg(feature = "unittests")]
pub type CtorElementOfImplCorpusTypeTupleVariantTupleTraits = __ctor<
    TraitsElementOfImplCorpusTypeTupleVariantTuple,
    DtorTriviallyAvailable<
        TraitsElementOfImplCorpusTypeTupleVariantTuple,
        BaseElementOfImplCorpusTypeTupleVariantTuple,
    >,
>;

impl<T: Copy, U: Copy>
    __ctor<
        __traits_3<T, U>,
        DtorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_in_place_index_t_move(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self { base: DtorTriviallyAvailable::<__traits_3<T, U>, __base_2<0, T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>::new_in_place_index_t_move(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CtorBool = __ctor<TraitsBool, DtorTriviallyAvailable<TraitsBool, BaseBool>>;

pub type CtorF64 = __ctor<TraitsF64, DtorTriviallyAvailable<TraitsF64, BaseF64>>;

pub type CtorIsize = __ctor<TraitsIsize, DtorTriviallyAvailable<TraitsIsize, BaseIsize>>;

pub type CtorI8OkTraits = __ctor<TraitsI8, DtorTriviallyAvailable<TraitsI8, BaseI8Ok>>;

pub type CtorString = __ctor<TraitsString, __dtor<TraitsString, BaseString>>;

pub type CtorDuration = __ctor<TraitsDuration, __dtor<TraitsDuration, BaseDuration>>;

pub type CtorInstant = __ctor<TraitsInstant, __dtor<TraitsInstant, BaseInstant>>;

pub type CtorParsedDate = __ctor<TraitsParsedDate, __dtor<TraitsParsedDate, BaseParsedDate>>;

pub type CtorParsedDateTime = __ctor<TraitsParsedDateTime, __dtor<TraitsParsedDateTime, BaseParsedDateTime>>;

pub type CtorParsedZonedDateTime =
    __ctor<TraitsParsedZonedDateTime, __dtor<TraitsParsedZonedDateTime, BaseParsedZonedDateTime>>;

pub type CtorPlainDate = __ctor<TraitsPlainDate, __dtor<TraitsPlainDate, BasePlainDate>>;

pub type CtorPlainDateTime = __ctor<TraitsPlainDateTime, __dtor<TraitsPlainDateTime, BasePlainDateTime>>;

pub type CtorPlainMonthDay = __ctor<TraitsPlainMonthDay, __dtor<TraitsPlainMonthDay, BasePlainMonthDay>>;

pub type CtorPlainTime = __ctor<TraitsPlainTime, __dtor<TraitsPlainTime, BasePlainTime>>;

pub type CtorPlainYearMonth = __ctor<TraitsPlainYearMonth, __dtor<TraitsPlainYearMonth, BasePlainYearMonth>>;

pub type CtorProvider = __ctor<TraitsProvider, __dtor<TraitsProvider, BaseProvider>>;

pub type CtorZonedDateTime = __ctor<TraitsZonedDateTime, __dtor<TraitsZonedDateTime, BaseZonedDateTime>>;

pub type CtorOwnedRelativeTo = __ctor<TraitsOwnedRelativeTo, __dtor<TraitsOwnedRelativeTo, BaseOwnedRelativeTo>>;

pub type CtorTimeZone = __ctor<TraitsTimeZone, DtorTriviallyAvailable<TraitsTimeZone, BaseTimeZone>>;

impl CtorTimeZone {
    #[inline]
    pub unsafe fn new_in_place_index_t_time_zone(p1: in_place_index_t<0>, p2: *mut Ok<TimeZone>) -> Self {
        Self {
            base: DtorTriviallyAvailable::<TraitsTimeZone, BaseTimeZone>::new_time_zone(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type CtorWasmModuleObject =
    __ctor<TraitsWasmModuleObject, DtorTriviallyAvailable<TraitsWasmModuleObject, BaseWasmModuleObject>>;

pub type CtorHistogramUpdate =
    __ctor<TraitsHistogramUpdate, DtorTriviallyAvailable<TraitsHistogramUpdate, BaseHistogramUpdate>>;

impl CtorHistogramUpdate {
    #[inline]
    pub unsafe fn new_in_place_index_t_histogram_update_stats_counter_update(
        p1: in_place_index_t<2>,
        p2: *mut StatsCounterUpdate,
    ) -> Self {
        Self { base: DtorTriviallyAvailable::<TraitsHistogramUpdate, BaseHistogramUpdate>::new_histogram_update_stats_counter_update(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_histogram_update_timed_histogram_update(
        p1: in_place_index_t<1>,
        p2: *mut TimedHistogramUpdate,
    ) -> Self {
        Self { base: DtorTriviallyAvailable::<TraitsHistogramUpdate, BaseHistogramUpdate>::new_histogram_update_timed_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CtorPageIterator = __ctor<TraitsPageIterator, DtorTriviallyAvailable<TraitsPageIterator, BasePageIterator>>;

pub type CtorZone = __ctor<__traits_3<*mut Zone, *mut AccountingAllocator>, DtorAccountingAllocator>;

pub type CtorOptionMatchWildcardChangeOpAssumption = __ctor<
    TraitsOptionMatchWildcardChangeOpAssumption,
    DtorTriviallyAvailable<TraitsOptionMatchWildcardChangeOpAssumption, BaseOptionMatchWildcardChangeOpAssumption>,
>;

pub type CtorOptionMatchWildcardChangeOpKind = __ctor<
    TraitsOptionMatchWildcardChangeOpKind,
    DtorTriviallyAvailable<TraitsOptionMatchWildcardChangeOpKind, BaseOptionMatchWildcardChangeOpKind>,
>;

pub type CtorOptionMatchWildcardRegisterRepresentation = __ctor<
    TraitsOptionMatchWildcardRegisterRepresentation,
    DtorTriviallyAvailable<
        TraitsOptionMatchWildcardRegisterRepresentation,
        BaseOptionMatchWildcardRegisterRepresentation,
    >,
>;

pub type CtorOptionMatchWildcardWordBinopOpKind = __ctor<
    TraitsOptionMatchWildcardWordBinopOpKind,
    DtorTriviallyAvailable<TraitsOptionMatchWildcardWordBinopOpKind, BaseOptionMatchWildcardWordBinopOpKind>,
>;

impl<T: Copy>
    __ctor<
        __traits_2<OptionMatchWildcard<T>, T, *mut T>,
        DtorTriviallyAvailable<
            __traits_2<OptionMatchWildcard<T>, T, *mut T>,
            __base<
                0,
                OptionMatchWildcard<T>,
                T,
                *mut T,
                UnionTriviallyAvailable_3<
                    0,
                    OptionMatchWildcard<T>,
                    T,
                    *mut T,
                    UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_in_place_index_t_ptr_ref(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: DtorTriviallyAvailable::<
                __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                __base<
                    0,
                    OptionMatchWildcard<T>,
                    T,
                    *mut T,
                    UnionTriviallyAvailable_3<
                        0,
                        OptionMatchWildcard<T>,
                        T,
                        *mut T,
                        UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                    >,
                >,
            >::new_in_place_index_t_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type CtorOptionMatchWildcardWordRepresentation = __ctor<
    TraitsOptionMatchWildcardWordRepresentation,
    DtorTriviallyAvailable<TraitsOptionMatchWildcardWordRepresentation, BaseOptionMatchWildcardWordRepresentation>,
>;

pub type CtorValueMatchWildcardF32 =
    __ctor<TraitsValueMatchWildcardF32, DtorTriviallyAvailable<TraitsValueMatchWildcardF32, BaseValueMatchWildcardF32>>;

pub type CtorValueMatchWildcard =
    __ctor<TraitsValueMatchWildcard, DtorTriviallyAvailable<TraitsValueMatchWildcard, BaseValueMatchWildcard>>;

impl CtorValueMatchWildcard {
    #[inline]
    pub unsafe fn new_in_place_index_t_value_match_wildcard(
        p1: in_place_index_t<2>,
        p2: *mut V<UntaggedUnionWord32>,
    ) -> Self {
        Self {
            base: DtorTriviallyAvailable::<TraitsValueMatchWildcard, BaseValueMatchWildcard>::new_value_match_wildcard(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

pub type CtorValueMatchWildcardU32 =
    __ctor<TraitsValueMatchWildcardU32, DtorTriviallyAvailable<TraitsValueMatchWildcardU32, BaseValueMatchWildcardU32>>;

pub type CtorValueMatchWildcardUsize = __ctor<
    TraitsValueMatchWildcardUsize,
    DtorTriviallyAvailable<TraitsValueMatchWildcardUsize, BaseValueMatchWildcardUsize>,
>;

pub type CtorFlag = __ctor<__traits_3<Flag, Flag>, DtorFlag>;

pub type CtorGenericKind = __ctor<__traits_3<GenericKind, u32>, DtorU32GenericKind>;

#[cfg(feature = "testing")]
pub type CtorWasmValuePrintSymbol = __ctor<__traits_3<WasmValue, PrintSymbol>, DtorPrintSymbol>;

pub type CtorWasmValueMessageTemplate = __ctor<__traits_3<WasmValue, MessageTemplate>, DtorMessageTemplate>;

#[cfg(feature = "unittests")]
pub type CtorFunctionType = __ctor<TraitsFunctionType, __dtor<TraitsFunctionType, BaseFunctionType>>;

#[cfg(feature = "unittests")]
pub type CtorNumType = __ctor<__traits_3<NumType, RefType>, DtorRefType>;

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    __ctor<__traits<T, U, V, W>, __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>>
{
    #[inline]
    pub unsafe fn __generic_construct_traits___copy_constructor(
        __lhs: *mut Self,
        __rhs: *const __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
    ) where
        VisitationBase: VisitAlt<
                T,
                U,
                V,
                W,
                X,
                DestroyClosure<__traits<T, U, V, W>>,
                *mut __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            > + VisitAltAt_3<
                T,
                U,
                V,
                W,
                X,
                CtorGenericConstructClosure<
                    __traits<T, U, V, W>,
                    *const __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    __base_3<1, T, U, V, W, X>,
                >,
            >,
    {
        __dtor::<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>::__destroy_2(
            __lhs as *mut __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
        );
        if !__base_3::<1, T, U, V, W, X>::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base_3::<1, T, U, V, W, X>::index(&raw const (*__rhs).base.base.base.base);
            <VisitationBase as VisitAltAt_3<
                T,
                U,
                V,
                W,
                X,
                CtorGenericConstructClosure<
                    __traits<T, U, V, W>,
                    *const __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    __base_3<1, T, U, V, W, X>,
                >,
            >>::__visit_alt_at(
                rhs_index,
                &mut CtorGenericConstructClosure::<
                    __traits<T, U, V, W>,
                    *const __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    __base_3<1, T, U, V, W, X>,
                > {
                    __lhs,
                    _of: std::marker::PhantomData,
                },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct_traits___move_constructor(
        __lhs: *mut Self,
        __rhs: *mut __move_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
    ) where
        VisitationBase: VisitAlt<
                T,
                U,
                V,
                W,
                X,
                DestroyClosure<__traits<T, U, V, W>>,
                *mut __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            > + VisitAltAt<
                T,
                U,
                V,
                W,
                X,
                CtorGenericConstructClosure<
                    __traits<T, U, V, W>,
                    __move_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    __base_3<1, T, U, V, W, X>,
                >,
            >,
    {
        __dtor::<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>::__destroy_2(
            __lhs as *mut __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
        );
        if !__base_3::<1, T, U, V, W, X>::valueless_by_exception(__rhs as *const __base_3<1, T, U, V, W, X>) {
            let rhs_index = __base_3::<1, T, U, V, W, X>::index(__rhs as *const __base_3<1, T, U, V, W, X>);
            <VisitationBase as VisitAltAt<
                T,
                U,
                V,
                W,
                X,
                CtorGenericConstructClosure<
                    __traits<T, U, V, W>,
                    __move_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    __base_3<1, T, U, V, W, X>,
                >,
            >>::__visit_alt_at(
                rhs_index,
                &mut CtorGenericConstructClosure::<
                    __traits<T, U, V, W>,
                    __move_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    __base_3<1, T, U, V, W, X>,
                > {
                    __lhs,
                    _of: std::marker::PhantomData,
                },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __ctor<__traits_2<T, U, V>, __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>
{
    #[inline]
    pub unsafe fn __generic_construct_traits___copy_constructor_2(
        __lhs: *mut Self,
        __rhs: *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
    ) where
        VisitationBase: VisitAlt_2<
                T,
                U,
                V,
                W,
                DestroyClosure<__traits_2<T, U, V>>,
                *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            > + VisitAltAt_4<
                T,
                U,
                V,
                W,
                CtorGenericConstructClosure<
                    __traits_2<T, U, V>,
                    *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    __base<1, T, U, V, W>,
                >,
            >,
    {
        __dtor::<__traits_2<T, U, V>, __base<1, T, U, V, W>>::__destroy(
            __lhs as *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        );
        if !__base::<1, T, U, V, W>::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base::<1, T, U, V, W>::index(&raw const (*__rhs).base.base.base.base);
            <VisitationBase as VisitAltAt_4<
                T,
                U,
                V,
                W,
                CtorGenericConstructClosure<
                    __traits_2<T, U, V>,
                    *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    __base<1, T, U, V, W>,
                >,
            >>::__visit_alt_at(
                rhs_index,
                &mut CtorGenericConstructClosure::<
                    __traits_2<T, U, V>,
                    *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    __base<1, T, U, V, W>,
                > {
                    __lhs,
                    _of: std::marker::PhantomData,
                },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct(
        __lhs: *mut Self,
        __rhs: *mut __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
    ) where
        VisitationBase: VisitAlt_2<
                T,
                U,
                V,
                W,
                DestroyClosure<__traits_2<T, U, V>>,
                *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            > + VisitAltAt_2<
                T,
                U,
                V,
                W,
                CtorGenericConstructClosure<
                    __traits_2<T, U, V>,
                    __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    __base<1, T, U, V, W>,
                >,
            >,
    {
        __dtor::<__traits_2<T, U, V>, __base<1, T, U, V, W>>::__destroy(
            __lhs as *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        );
        if !__base::<1, T, U, V, W>::valueless_by_exception(__rhs as *const __base<1, T, U, V, W>) {
            let rhs_index = __base::<1, T, U, V, W>::index(__rhs as *const __base<1, T, U, V, W>);
            <VisitationBase as VisitAltAt_2<
                T,
                U,
                V,
                W,
                CtorGenericConstructClosure<
                    __traits_2<T, U, V>,
                    __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    __base<1, T, U, V, W>,
                >,
            >>::__visit_alt_at(
                rhs_index,
                &mut CtorGenericConstructClosure::<
                    __traits_2<T, U, V>,
                    __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    __base<1, T, U, V, W>,
                > {
                    __lhs,
                    _of: std::marker::PhantomData,
                },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CtorGenericConstructClosure<_Traits, _Rhs, T> {
    pub __lhs: *mut __ctor<_Traits, __dtor<_Traits, T>>,
    pub _of: std::marker::PhantomData<(_Traits, _Rhs)>,
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    CtorGenericConstructClosure<
        __traits<T, U, V, W>,
        __move_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
        __base_3<1, T, U, V, W, X>,
    >
{
    #[inline]
    pub unsafe fn call_alt_move(this: *const Self, __rhs_alt: *mut __alt<3, W>)
    where
        X: New<3, *mut W, W>,
    {
        __construct_at_in_place_index_t_union::<X, 3, *mut W, W>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_3,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    CtorGenericConstructClosure<
        __traits_2<T, U, V>,
        *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        __base<1, T, U, V, W>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *const Self, __rhs_alt: *const __alt<1, U>)
    where
        W: Construct<1, *const U, *const U>,
    {
        __construct_at_in_place_index_t_union_2::<W, 1, *const U, *const U>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_alt_5(this: *const Self, __rhs_alt: *const __alt<0, T>)
    where
        W: Construct_4<*const T, *const T>,
    {
        __construct_at_in_place_index_t_union_3::<W, *const T, *const T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_0,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_6(this: *const Self, __rhs_alt: *const __alt<2, V>)
    where
        W: New<2, *const V, *const V>,
    {
        __construct_at_in_place_index_t_union::<W, 2, *const V, *const V>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy>
    CtorGenericConstructClosure<
        __traits_2<T, U, V>,
        *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, UnionAvailable<0, T, U, V, 1, 2, 3>>>,
        __base<1, T, U, V, UnionAvailable<0, T, U, V, 1, 2, 3>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_alt(this: *const Self, __rhs_alt: *const __alt<2, V>)
    where
        V: json_parser::ConstructCopy<*const V, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __construct_at_in_place_index_t_union_2::<UnionAvailable<0, T, U, V, 1, 2, 3>, 2, *const V, *const V>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    CtorGenericConstructClosure<
        __traits_2<T, U, V>,
        __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        __base<1, T, U, V, W>,
    >
{
    #[inline]
    pub unsafe fn call_alt_move_2(this: *const Self, __rhs_alt: *mut __alt<0, T>)
    where
        W: v8_persistent_handle::New<in_place_index_t<0>, *mut T, T>,
    {
        __construct_at_ptr_ptr_3::<W, in_place_index_t<0>, *mut T, T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_move_6(this: *const Self, __rhs_alt: *mut __alt<1, U>)
    where
        W: New<1, *mut U, U>,
    {
        __construct_at_in_place_index_t_union::<W, 1, *mut U, U>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_move_7(this: *const Self, __rhs_alt: *mut __alt<2, V>)
    where
        W: New<2, *mut V, V>,
    {
        __construct_at_in_place_index_t_union::<W, 2, *mut V, V>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    CtorGenericConstructClosure<
        __traits_2<T, tuple<list<U, allocator<U>>>, tuple<V>>,
        __move_constructor<
            __traits_2<T, tuple<list<U, allocator<U>>>, tuple<V>>,
            __base<1, T, tuple<list<U, allocator<U>>>, tuple<V>, W>,
        >,
        __base<1, T, tuple<list<U, allocator<U>>>, tuple<V>, W>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_alt_move_3(this: *const Self, __rhs_alt: *mut __alt<1, tuple<list<U, allocator<U>>>>)
    where
        W: Construct<1, *mut tuple<list<U, allocator<U>>>, tuple<list<U, allocator<U>>>>,
    {
        __construct_at_in_place_index_t_union_2::<W, 1, *mut tuple<list<U, allocator<U>>>, tuple<list<U, allocator<U>>>>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy>
    CtorGenericConstructClosure<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        _Rhs,
        __base_3<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_2<U: Copy>(this: *const Self, __rhs_alt: __alt<0, ElementOfImplCorpusType>) {
        __construct_at_ptr_ptr_3::<
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            in_place_index_t<0>,
            ElementOfImplCorpusType,
            U,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_0, __rhs_alt.__value);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    CtorGenericConstructClosure<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        *const __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
        __base_3<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_alt_2(this: *const Self, __rhs_alt: *const __alt<1, ListI8VariantTupleAllocator>) {
        __construct_at_in_place_index_t_union_2::<
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            1,
            *const ListI8VariantTupleAllocator,
            *const ListI8VariantTupleAllocator,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_1, &raw const (*__rhs_alt).__value);
    }

    #[inline]
    pub unsafe fn call_alt_3(this: *const Self, __rhs_alt: *const __alt<2, ListI8TupleAllocator>) {
        __construct_at_in_place_index_t_union_2::<
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            2,
            *const ListI8TupleAllocator,
            *const ListI8TupleAllocator,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_2, &raw const (*__rhs_alt).__value);
    }

    #[inline]
    pub unsafe fn call_alt_4(this: *const Self, __rhs_alt: *const __alt<3, vector<T, allocator<T>>>)
    where
        vector<T, allocator<T>>:
            json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __construct_at_in_place_index_t_union_2::<
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            3,
            *const vector<T, allocator<T>>,
            *const vector<T, allocator<T>>,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_3, &raw const (*__rhs_alt).__value);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    CtorGenericConstructClosure<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        __move_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
        __base_3<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_alt_move_4(this: *const Self, __rhs_alt: *mut __alt<1, ListI8VariantTupleAllocator>) {
        __construct_at_in_place_index_t_union_2::<
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            1,
            *mut ListI8VariantTupleAllocator,
            ListI8VariantTupleAllocator,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_1, &raw mut (*__rhs_alt).__value);
    }

    #[inline]
    pub unsafe fn call_alt_move_5(this: *const Self, __rhs_alt: *mut __alt<2, ListI8TupleAllocator>) {
        __construct_at_in_place_index_t_union_2::<
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            2,
            *mut ListI8TupleAllocator,
            ListI8TupleAllocator,
        >(&raw mut (*(*this).__lhs).base.base.__data, IN_PLACE_INDEX_2, &raw mut (*__rhs_alt).__value);
    }
}

#[cfg(feature = "unittests")]
impl<_Rhs: Copy> CtorGenericConstructClosure<TraitsMonostateRegexpDFAEdge, _Rhs, BaseMonostateRegexpDFAEdge> {
    #[inline]
    pub unsafe fn call_3<T: Copy>(this: *const Self, __rhs_alt: __alt<0, monostate>) {
        __construct_at_ptr_ptr_3::<UnionMonostateRegexpDFAEdge, in_place_index_t<0>, monostate, T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_0,
            __rhs_alt.__value,
        );
    }
}

#[cfg(feature = "unittests")]
impl<_Rhs: Copy> CtorGenericConstructClosure<TraitsMonostateUsize, _Rhs, BaseMonostateUsize> {
    #[inline]
    pub unsafe fn call_4<T: Copy>(this: *const Self, __rhs_alt: __alt<0, monostate>) {
        __construct_at_ptr_ptr_3::<UnionMonostateUsize, in_place_index_t<0>, monostate, T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_0,
            __rhs_alt.__value,
        );
    }

    #[inline]
    pub unsafe fn call_5<T: Copy>(this: *const Self, __rhs_alt: __alt<1, usize>) {
        __construct_at_in_place_index_t_union::<UnionMonostateUsize, 1, usize, T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            __rhs_alt.__value,
        );
    }

    #[inline]
    pub unsafe fn call_6<T: Copy>(this: *const Self, __rhs_alt: __alt<2, f64>) {
        __construct_at_in_place_index_t_union::<UnionMonostateUsize, 2, f64, T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            __rhs_alt.__value,
        );
    }
}

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureString = CtorGenericConstructClosure<
    TraitsMonostateUsize,
    *const __copy_constructor<TraitsMonostateUsize, BaseMonostateUsize>,
    BaseMonostateUsize,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureUsize = CtorGenericConstructClosure<
    TraitsMonostateUsize,
    __move_constructor<TraitsMonostateUsize, BaseMonostateUsize>,
    BaseMonostateUsize,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple = CtorGenericConstructClosure<
    TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
    __move_constructor<
        TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
        BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    >,
    BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureElementOfImplCorpusTypeTupleVariantTupleList = CtorGenericConstructClosure<
    TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
    *const __copy_constructor<
        TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
        BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    >,
    BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureU8 = CtorGenericConstructClosure<
    TraitsElementOfImplCorpusTypeU8,
    *const __copy_constructor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
    BaseElementOfImplCorpusTypeI8U8,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureI8U8 = CtorGenericConstructClosure<
    TraitsElementOfImplCorpusTypeU8,
    __move_constructor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
    BaseElementOfImplCorpusTypeI8U8,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureRegexpDFAEdgeVector = CtorGenericConstructClosure<
    TraitsMonostateRegexpDFAEdge,
    __move_constructor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
    BaseMonostateRegexpDFAEdge,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureRegexpDFAEdge = CtorGenericConstructClosure<
    TraitsMonostateRegexpDFAEdge,
    *const __copy_constructor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
    BaseMonostateRegexpDFAEdge,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureU16 = CtorGenericConstructClosure<
    TraitsElementOfImplCorpusTypeU16,
    *const __copy_constructor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
    BaseElementOfImplCorpusTypeI8U16,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureI8U16 = CtorGenericConstructClosure<
    TraitsElementOfImplCorpusTypeU16,
    __move_constructor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
    BaseElementOfImplCorpusTypeI8U16,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor = CtorGenericConstructClosure<
    TraitsCopyableAnyCopyableAny,
    *const __copy_constructor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
    BaseCopyableAnyCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor = CtorGenericConstructClosure<
    TraitsCopyableAnyCopyableAny,
    __move_constructor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
    BaseCopyableAnyCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureCopyableAnyList = CtorGenericConstructClosure<
    TraitsCopyableAnyCopyableAnyListTuple,
    *const __copy_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    BaseCopyableAnyCopyableAnyListTuple,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureCopyableAnyListTuple = CtorGenericConstructClosure<
    TraitsCopyableAnyCopyableAnyListTuple,
    __move_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    BaseCopyableAnyCopyableAnyListTuple,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureStructType = CtorGenericConstructClosure<
    TraitsFunctionType,
    __move_constructor<TraitsFunctionType, BaseFunctionType>,
    BaseFunctionType,
>;

#[cfg(feature = "unittests")]
pub type CtorGenericConstructClosureFunctionType = CtorGenericConstructClosure<
    TraitsFunctionType,
    *const __copy_constructor<TraitsFunctionType, BaseFunctionType>,
    BaseFunctionType,
>;

#[cfg(feature = "unittests")]
impl js_operator::Call<*const __alt<0, CopyableAny>, *const __alt<0, CopyableAny>, 0, 0, ()>
    for CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<0, CopyableAny>) {
        CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor::call_copyable_any_traits_copy_constructor_copyable_any(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*const __alt<1, CopyableAny>, *const __alt<1, CopyableAny>, 0, 0, ()>
    for CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<1, CopyableAny>) {
        CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor::call_copyable_any_traits_copy_constructor_copyable_any_2(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*const __alt<2, CopyableAny>, *const __alt<2, CopyableAny>, 0, 0, ()>
    for CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<2, CopyableAny>) {
        CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor::call_copyable_any_traits_copy_constructor_copyable_any_3(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*const __alt<3, CopyableAny>, *const __alt<3, CopyableAny>, 0, 0, ()>
    for CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<3, CopyableAny>) {
        CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsCopyConstructor::call_copyable_any_traits_copy_constructor_copyable_any_4(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*mut __alt<0, CopyableAny>, __alt<0, CopyableAny>, 0, 0, ()>
    for CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<0, CopyableAny>) {
        CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor::call_copyable_any_traits_move_constructor_copyable_any(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*mut __alt<1, CopyableAny>, __alt<1, CopyableAny>, 0, 0, ()>
    for CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<1, CopyableAny>) {
        CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor::call_copyable_any_traits_move_constructor_copyable_any_2(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*mut __alt<2, CopyableAny>, __alt<2, CopyableAny>, 0, 0, ()>
    for CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<2, CopyableAny>) {
        CtorGenericConstructClosureCopyableAnyCopyableAnyTraitsMoveConstructor::call_copyable_any_traits_move_constructor_copyable_any_3(this, __rhs_alt)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> js_operator::Call<*mut __alt<3, W>, __alt<3, W>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits<T, U, V, W>,
        __move_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
        __base_3<1, T, U, V, W, X>,
    >
where
    X: New<3, *mut W, W>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<3, W>) {
        CtorGenericConstructClosure::<
            __traits<T, U, V, W>,
            __move_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            __base_3<1, T, U, V, W, X>,
        >::call_alt_move(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, V: Copy, W: Copy> js_operator::Call<*const __alt<1, U>, *const __alt<1, U>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits_2<T, U, V>,
        *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        __base<1, T, U, V, W>,
    >
where
    W: Construct<1, *const U, *const U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<1, U>) {
        CtorGenericConstructClosure::<
            __traits_2<T, U, V>,
            *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            __base<1, T, U, V, W>,
        >::call(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<V: Copy, T: Copy, U: Copy> js_operator::Call<*const __alt<2, V>, *const __alt<2, V>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits_2<T, U, V>,
        *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, UnionAvailable<0, T, U, V, 1, 2, 3>>>,
        __base<1, T, U, V, UnionAvailable<0, T, U, V, 1, 2, 3>>,
    >
where
    V: json_parser::ConstructCopy<*const V, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<2, V>) {
        CtorGenericConstructClosure::<
            __traits_2<T, U, V>,
            *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, UnionAvailable<0, T, U, V, 1, 2, 3>>>,
            __base<1, T, U, V, UnionAvailable<0, T, U, V, 1, 2, 3>>,
        >::call_alt(this, __rhs_alt)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> js_operator::Call<*mut __alt<0, T>, __alt<0, T>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits_2<T, U, V>,
        __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        __base<1, T, U, V, W>,
    >
where
    W: v8_persistent_handle::New<in_place_index_t<0>, *mut T, T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<0, T>) {
        CtorGenericConstructClosure::<
            __traits_2<T, U, V>,
            __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            __base<1, T, U, V, W>,
        >::call_alt_move_2(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, V: Copy, W: Copy>
    js_operator::Call<*mut __alt<1, tuple<list<U, allocator<U>>>>, __alt<1, tuple<list<U, allocator<U>>>>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits_2<T, tuple<list<U, allocator<U>>>, tuple<V>>,
        __move_constructor<
            __traits_2<T, tuple<list<U, allocator<U>>>, tuple<V>>,
            __base<1, T, tuple<list<U, allocator<U>>>, tuple<V>, W>,
        >,
        __base<1, T, tuple<list<U, allocator<U>>>, tuple<V>, W>,
    >
where
    W: Construct<1, *mut tuple<list<U, allocator<U>>>, tuple<list<U, allocator<U>>>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<1, tuple<list<U, allocator<U>>>>) {
        CtorGenericConstructClosure::<
            __traits_2<T, tuple<list<U, allocator<U>>>, tuple<V>>,
            __move_constructor<
                __traits_2<T, tuple<list<U, allocator<U>>>, tuple<V>>,
                __base<1, T, tuple<list<U, allocator<U>>>, tuple<V>, W>,
            >,
            __base<1, T, tuple<list<U, allocator<U>>>, tuple<V>, W>,
        >::call_alt_move_3(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy, _Rhs: Copy, U: Copy> js_operator::Call<__alt<0, ElementOfImplCorpusType>, T, 0, 0, U>
    for CtorGenericConstructClosure<
        __traits<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T_2, allocator<T_2>>,
        >,
        _Rhs,
        __base_3<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T_2, allocator<T_2>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T_2, allocator<T_2>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: __alt<0, ElementOfImplCorpusType>) {
        CtorGenericConstructClosure::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T_2, allocator<T_2>>,
            >,
            _Rhs,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T_2, allocator<T_2>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T_2, allocator<T_2>>>,
            >,
        >::call_2::<U>(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    js_operator::Call<
        *const __alt<1, ListI8VariantTupleAllocator>,
        *const __alt<1, ListI8VariantTupleAllocator>,
        0,
        0,
        (),
    >
    for CtorGenericConstructClosure<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        *const __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
        __base_3<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<1, ListI8VariantTupleAllocator>) {
        CtorGenericConstructClosure::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            *const __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >::call_alt_2(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> js_operator::Call<*const __alt<2, ListI8TupleAllocator>, *const __alt<2, ListI8TupleAllocator>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        *const __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
        __base_3<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<2, ListI8TupleAllocator>) {
        CtorGenericConstructClosure::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            *const __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >::call_alt_3(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    js_operator::Call<*const __alt<3, vector<T, allocator<T>>>, *const __alt<3, vector<T, allocator<T>>>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        *const __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
        __base_3<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >,
    >
where
    vector<T, allocator<T>>:
        json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<3, vector<T, allocator<T>>>) {
        CtorGenericConstructClosure::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            *const __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >::call_alt_4(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    js_operator::Call<*mut __alt<1, ListI8VariantTupleAllocator>, __alt<1, ListI8VariantTupleAllocator>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        __move_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
        __base_3<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<1, ListI8VariantTupleAllocator>) {
        CtorGenericConstructClosure::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __move_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >::call_alt_move_4(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> js_operator::Call<*mut __alt<2, ListI8TupleAllocator>, __alt<2, ListI8TupleAllocator>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        __move_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
        __base_3<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<2, ListI8TupleAllocator>) {
        CtorGenericConstructClosure::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __move_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >::call_alt_move_5(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy, T_2: Copy> js_operator::Call<__alt<0, monostate>, T, 0, 0, T_2>
    for CtorGenericConstructClosure<TraitsMonostateRegexpDFAEdge, _Rhs, BaseMonostateRegexpDFAEdge>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: __alt<0, monostate>) {
        CtorGenericConstructClosure::<TraitsMonostateRegexpDFAEdge, _Rhs, BaseMonostateRegexpDFAEdge>::call_3::<T_2>(
            this, __rhs_alt,
        )
    }
}

impl<V: Copy, T: Copy, U: Copy, W: Copy> js_operator::Call<*mut __alt<2, V>, __alt<2, V>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits_2<T, U, V>,
        __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        __base<1, T, U, V, W>,
    >
where
    W: New<2, *mut V, V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<2, V>) {
        CtorGenericConstructClosure::<
            __traits_2<T, U, V>,
            __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            __base<1, T, U, V, W>,
        >::call_alt_move_7(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy, T_2: Copy> js_operator::Call<__alt<0, monostate>, T, 0, 0, T_2>
    for CtorGenericConstructClosure<TraitsMonostateUsize, _Rhs, BaseMonostateUsize>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: __alt<0, monostate>) {
        CtorGenericConstructClosure::<TraitsMonostateUsize, _Rhs, BaseMonostateUsize>::call_4::<T_2>(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy, T_2: Copy> js_operator::Call<__alt<1, usize>, T, 0, 0, T_2>
    for CtorGenericConstructClosure<TraitsMonostateUsize, _Rhs, BaseMonostateUsize>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: __alt<1, usize>) {
        CtorGenericConstructClosure::<TraitsMonostateUsize, _Rhs, BaseMonostateUsize>::call_5::<T_2>(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy, T_2: Copy> js_operator::Call<__alt<2, f64>, T, 0, 0, T_2>
    for CtorGenericConstructClosure<TraitsMonostateUsize, _Rhs, BaseMonostateUsize>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: __alt<2, f64>) {
        CtorGenericConstructClosure::<TraitsMonostateUsize, _Rhs, BaseMonostateUsize>::call_6::<T_2>(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*const AltStringBasicString3, *const AltStringBasicString3, 0, 0, ()>
    for CtorGenericConstructClosureString
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const AltStringBasicString3) {
        CtorGenericConstructClosureString::call_monostate___traits___copy_constructor(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*const __alt<4, VectorIRObject>, *const __alt<4, VectorIRObject>, 0, 0, ()>
    for CtorGenericConstructClosureString
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<4, VectorIRObject>) {
        CtorGenericConstructClosureString::call_monostate___traits___copy_constructor_2(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*mut AltStringBasicString3, AltStringBasicString3, 0, 0, ()>
    for CtorGenericConstructClosureUsize
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut AltStringBasicString3) {
        CtorGenericConstructClosureUsize::call_monostate___traits___move_constructor(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*mut __alt<4, VectorIRObject>, __alt<4, VectorIRObject>, 0, 0, ()>
    for CtorGenericConstructClosureUsize
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<4, VectorIRObject>) {
        CtorGenericConstructClosureUsize::call_monostate___traits___move_constructor_2(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> js_operator::Call<*const __alt<0, T>, *const __alt<0, T>, 0, 0, ()>
    for CtorGenericConstructClosure<
        __traits_2<T, U, V>,
        *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        __base<1, T, U, V, W>,
    >
where
    W: Construct_4<*const T, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<0, T>) {
        CtorGenericConstructClosure::<
            __traits_2<T, U, V>,
            *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            __base<1, T, U, V, W>,
        >::call_alt_5(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl
    js_operator::Call<
        *const AltTupleListTupleVariantTupleListTuple0,
        *const AltTupleListTupleVariantTupleListTuple0,
        0,
        0,
        (),
    > for CtorGenericConstructClosureElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const AltTupleListTupleVariantTupleListTuple0) {
        CtorGenericConstructClosureElementOfImplCorpusType::call(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl
    js_operator::Call<
        *const AltTupleListTupleVariantTupleListTuple1,
        *const AltTupleListTupleVariantTupleListTuple1,
        0,
        0,
        (),
    > for CtorGenericConstructClosureElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const AltTupleListTupleVariantTupleListTuple1) {
        CtorGenericConstructClosureElementOfImplCorpusType::call_2(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*mut AltTupleListTupleVariantTupleListTuple0, AltTupleListTupleVariantTupleListTuple0, 0, 0, ()>
    for CtorGenericConstructClosureTupleListTupleVariantTupleListTuple
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut AltTupleListTupleVariantTupleListTuple0) {
        CtorGenericConstructClosureTupleListTupleVariantTupleListTuple::call(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl js_operator::Call<*mut AltTupleListTupleVariantTupleListTuple1, AltTupleListTupleVariantTupleListTuple1, 0, 0, ()>
    for CtorGenericConstructClosureTupleListTupleVariantTupleListTuple
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut AltTupleListTupleVariantTupleListTuple1) {
        CtorGenericConstructClosureTupleListTupleVariantTupleListTuple::call_2(this, __rhs_alt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveConstructorTriviallyAvailable<_Traits, T> {
    pub base: __ctor<_Traits, DtorTriviallyAvailable<_Traits, T>>,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type MoveConstructorElementOfImplCorpusType =
    MoveConstructorTriviallyAvailable<__traits_3<i8, ElementOfImplCorpusType>, BaseI8>;

impl<_Traits: Copy, T: Copy> MoveConstructorTriviallyAvailable<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_2<N, U, V>,
    {
        Self {
            base: __ctor::<_Traits, DtorTriviallyAvailable<_Traits, T>>::new_in_place_index_t::<N, U, V>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveConstructorI32 =
    MoveConstructorTriviallyAvailable<__traits_3<ElementOfImplCorpusType, i32>, BaseElementOfImplCorpusTypeI32>;

pub type MoveConstructorU32ElementOfImplCorpusType =
    MoveConstructorTriviallyAvailable<__traits_3<ElementOfImplCorpusType, u32>, BaseElementOfImplCorpusTypeU32>;

#[cfg(feature = "unittests")]
pub type MoveConstructorSignalT = MoveConstructorTriviallyAvailable<__traits_3<ExitCodeT, SignalT>, BaseExitCodeT>;

impl<T: Copy, U: Copy>
    MoveConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_move(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: __ctor::<
                __traits_3<T, U>,
                DtorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>,
            >::new_in_place_index_t_in_place_index_t_move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl MoveConstructorTriviallyAvailable<TraitsTimeZone, BaseTimeZone> {
    #[inline]
    pub unsafe fn new_time_zone(p1: in_place_index_t<0>, p2: *mut Ok<TimeZone>) -> Self {
        Self { base: CtorTimeZone::new_in_place_index_t_time_zone(p1, p2), _of: std::marker::PhantomData }
    }
}

impl MoveConstructorTriviallyAvailable<TraitsHistogramUpdate, BaseHistogramUpdate> {
    #[inline]
    pub unsafe fn new_histogram_update_stats_counter_update(
        p1: in_place_index_t<2>,
        p2: *mut StatsCounterUpdate,
    ) -> Self {
        Self {
            base: CtorHistogramUpdate::new_in_place_index_t_histogram_update_stats_counter_update(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_histogram_update_timed_histogram_update(
        p1: in_place_index_t<1>,
        p2: *mut TimedHistogramUpdate,
    ) -> Self {
        Self {
            base: CtorHistogramUpdate::new_in_place_index_t_histogram_update_timed_histogram_update(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveConstructorAccountingAllocator =
    MoveConstructorTriviallyAvailable<__traits_3<*mut Zone, *mut AccountingAllocator>, BaseZone>;

impl<T: Copy>
    MoveConstructorTriviallyAvailable<
        __traits_2<OptionMatchWildcard<T>, T, *mut T>,
        __base<
            0,
            OptionMatchWildcard<T>,
            T,
            *mut T,
            UnionTriviallyAvailable_3<
                0,
                OptionMatchWildcard<T>,
                T,
                *mut T,
                UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_ptr_ref(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: __ctor::<
                __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                DtorTriviallyAvailable<
                    __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                    __base<
                        0,
                        OptionMatchWildcard<T>,
                        T,
                        *mut T,
                        UnionTriviallyAvailable_3<
                            0,
                            OptionMatchWildcard<T>,
                            T,
                            *mut T,
                            UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::new_in_place_index_t_in_place_index_t_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl MoveConstructorTriviallyAvailable<TraitsValueMatchWildcard, BaseValueMatchWildcard> {
    #[inline]
    pub unsafe fn new_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<UntaggedUnionWord32>) -> Self {
        Self {
            base: CtorValueMatchWildcard::new_in_place_index_t_value_match_wildcard(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveConstructorFlag = MoveConstructorTriviallyAvailable<__traits_3<Flag, Flag>, BaseFlag>;

pub type MoveConstructorU32GenericKind =
    MoveConstructorTriviallyAvailable<__traits_3<GenericKind, u32>, BaseGenericKind>;

#[cfg(feature = "testing")]
pub type MoveConstructorPrintSymbol =
    MoveConstructorTriviallyAvailable<__traits_3<WasmValue, PrintSymbol>, BaseWasmValuePrintSymbol>;

pub type MoveConstructorMessageTemplate =
    MoveConstructorTriviallyAvailable<__traits_3<WasmValue, MessageTemplate>, BaseWasmValueMessageTemplate>;

#[cfg(feature = "unittests")]
pub type MoveConstructorRefType = MoveConstructorTriviallyAvailable<__traits_3<NumType, RefType>, BaseNumType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor<_Traits, T> {
    pub base: __ctor<_Traits, __dtor<_Traits, T>>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy, T: Copy> __move_constructor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_2<N, U, V>,
    {
        Self {
            base: __ctor::<_Traits, __dtor<_Traits, T>>::new_in_place_index_t::<N, U, V>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new<U: Copy>(p1: U) -> Self
    where
        __dtor<_Traits, T>: New_12<U>,
    {
        Self { base: __ctor::<_Traits, __dtor<_Traits, T>>::new::<U>(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: U)
    where
        T: Construct_2<N, U, V>,
    {
        __ctor::<_Traits, __dtor<_Traits, T>>::construct::<N, U, V>(
            this as *mut __ctor<_Traits, __dtor<_Traits, T>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __dtor<_Traits, T>: Destroy_3,
        T: Destroy_2,
    {
        __ctor::<_Traits, __dtor<_Traits, T>>::destroy(this as *mut __ctor<_Traits, __dtor<_Traits, T>>);
    }
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, __that: *mut Self);
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructMove
    for __move_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>
where
    X: New_4,
    VisitationBase: VisitAlt<
            T,
            U,
            V,
            W,
            X,
            DestroyClosure<__traits<T, U, V, W>>,
            *mut __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
        > + VisitAltAt<T, U, V, W, X, CtorGenericConstructClosure<__traits<T, U, V, W>, Self, __base_3<1, T, U, V, W, X>>>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, __that: *mut Self) {
        __move_constructor::<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>::construct_move_traits___move_constructor_move(this, __that)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ConstructMove
    for __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>
where
    W: New_5,
    VisitationBase: VisitAlt_2<
            T,
            U,
            V,
            W,
            DestroyClosure<__traits_2<T, U, V>>,
            *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        > + VisitAltAt_2<T, U, V, W, CtorGenericConstructClosure<__traits_2<T, U, V>, Self, __base<1, T, U, V, W>>>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, __that: *mut Self) {
        __move_constructor::<__traits_2<T, U, V>, __base<1, T, U, V, W>>::construct_move(this, __that)
    }
}

#[cfg(feature = "unittests")]
impl ConstructMove for __move_constructor<TraitsMonostateUsize, BaseMonostateUsize> {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, __that: *mut Self) {
        __move_constructor::<TraitsMonostateUsize, BaseMonostateUsize>::construct_move_monostate(this, __that)
    }
}

#[cfg(feature = "unittests")]
impl ConstructMove for __move_constructor<TraitsTuple, BaseTuple> {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, __that: *mut Self) {
        __move_constructor::<TraitsTuple, BaseTuple>::construct_move_list(this, __that)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> __move_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>> {
    #[inline]
    pub unsafe fn construct_move_traits___move_constructor_move(this: *mut Self, __that: *mut Self)
    where
        X: New_4,
        VisitationBase: VisitAlt<
                T,
                U,
                V,
                W,
                X,
                DestroyClosure<__traits<T, U, V, W>>,
                *mut __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            > + VisitAltAt<
                T,
                U,
                V,
                W,
                X,
                CtorGenericConstructClosure<__traits<T, U, V, W>, Self, __base_3<1, T, U, V, W, X>>,
            >,
    {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor::<__traits<T, U, V, W>, __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>>::__generic_construct_traits___move_constructor(this as *mut __ctor<__traits<T, U, V, W>, __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>>, __that);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __that: *mut Self)
    where
        W: New_5,
        VisitationBase: VisitAlt_2<
                T,
                U,
                V,
                W,
                DestroyClosure<__traits_2<T, U, V>>,
                *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            > + VisitAltAt_2<T, U, V, W, CtorGenericConstructClosure<__traits_2<T, U, V>, Self, __base<1, T, U, V, W>>>,
    {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor::<__traits_2<T, U, V>, __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>::__generic_construct(
            this as *mut __ctor<__traits_2<T, U, V>, __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
            __that,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyConstructorTriviallyAvailable<_Traits, T> {
    pub base: MoveConstructorTriviallyAvailable<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type CopyConstructorElementOfImplCorpusType =
    CopyConstructorTriviallyAvailable<__traits_3<i8, ElementOfImplCorpusType>, BaseI8>;

impl<_Traits: Copy, T: Copy> CopyConstructorTriviallyAvailable<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_2<N, U, V>,
    {
        Self {
            base: MoveConstructorTriviallyAvailable::<_Traits, T>::new::<N, U, V>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub trait New_6<const N: usize, T, U>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, p2: T) -> Self;
}

pub type CopyConstructorI32 =
    CopyConstructorTriviallyAvailable<__traits_3<ElementOfImplCorpusType, i32>, BaseElementOfImplCorpusTypeI32>;

pub type CopyConstructorU32ElementOfImplCorpusType =
    CopyConstructorTriviallyAvailable<__traits_3<ElementOfImplCorpusType, u32>, BaseElementOfImplCorpusTypeU32>;

#[cfg(feature = "unittests")]
pub type CopyConstructorSignalT = CopyConstructorTriviallyAvailable<__traits_3<ExitCodeT, SignalT>, BaseExitCodeT>;

impl<T: Copy, U: Copy>
    CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_move(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: MoveConstructorTriviallyAvailable::<
                __traits_3<T, U>,
                __base_2<0, T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>,
            >::new_in_place_index_t_move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl CopyConstructorTriviallyAvailable<TraitsTimeZone, BaseTimeZone> {
    #[inline]
    pub unsafe fn new_time_zone(p1: in_place_index_t<0>, p2: *mut Ok<TimeZone>) -> Self {
        Self {
            base: MoveConstructorTriviallyAvailable::<TraitsTimeZone, BaseTimeZone>::new_time_zone(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl CopyConstructorTriviallyAvailable<TraitsHistogramUpdate, BaseHistogramUpdate> {
    #[inline]
    pub unsafe fn new_histogram_update_stats_counter_update(
        p1: in_place_index_t<2>,
        p2: *mut StatsCounterUpdate,
    ) -> Self {
        Self { base: MoveConstructorTriviallyAvailable::<TraitsHistogramUpdate, BaseHistogramUpdate>::new_histogram_update_stats_counter_update(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_histogram_update_timed_histogram_update(
        p1: in_place_index_t<1>,
        p2: *mut TimedHistogramUpdate,
    ) -> Self {
        Self { base: MoveConstructorTriviallyAvailable::<TraitsHistogramUpdate, BaseHistogramUpdate>::new_histogram_update_timed_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CopyConstructorAccountingAllocator =
    CopyConstructorTriviallyAvailable<__traits_3<*mut Zone, *mut AccountingAllocator>, BaseZone>;

impl<T: Copy>
    CopyConstructorTriviallyAvailable<
        __traits_2<OptionMatchWildcard<T>, T, *mut T>,
        __base<
            0,
            OptionMatchWildcard<T>,
            T,
            *mut T,
            UnionTriviallyAvailable_3<
                0,
                OptionMatchWildcard<T>,
                T,
                *mut T,
                UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_ptr_ref(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: MoveConstructorTriviallyAvailable::<
                __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                __base<
                    0,
                    OptionMatchWildcard<T>,
                    T,
                    *mut T,
                    UnionTriviallyAvailable_3<
                        0,
                        OptionMatchWildcard<T>,
                        T,
                        *mut T,
                        UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                    >,
                >,
            >::new_in_place_index_t_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl CopyConstructorTriviallyAvailable<TraitsValueMatchWildcard, BaseValueMatchWildcard> {
    #[inline]
    pub unsafe fn new_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<UntaggedUnionWord32>) -> Self {
        Self { base: MoveConstructorTriviallyAvailable::<TraitsValueMatchWildcard, BaseValueMatchWildcard>::new_value_match_wildcard(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CopyConstructorFlag = CopyConstructorTriviallyAvailable<__traits_3<Flag, Flag>, BaseFlag>;

pub type CopyConstructorU32GenericKind =
    CopyConstructorTriviallyAvailable<__traits_3<GenericKind, u32>, BaseGenericKind>;

#[cfg(feature = "testing")]
pub type CopyConstructorPrintSymbol =
    CopyConstructorTriviallyAvailable<__traits_3<WasmValue, PrintSymbol>, BaseWasmValuePrintSymbol>;

pub type CopyConstructorMessageTemplate =
    CopyConstructorTriviallyAvailable<__traits_3<WasmValue, MessageTemplate>, BaseWasmValueMessageTemplate>;

#[cfg(feature = "unittests")]
pub type CopyConstructorRefType = CopyConstructorTriviallyAvailable<__traits_3<NumType, RefType>, BaseNumType>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> New_6<N, U, V>
    for CopyConstructorTriviallyAvailable<_Traits, T>
where
    T: New_2<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self {
        CopyConstructorTriviallyAvailable::<_Traits, T>::new::<N, U, V>(p1, p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor<_Traits, T> {
    pub base: __move_constructor<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy, T: Copy> __copy_constructor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_2<N, U, V>,
    {
        Self {
            base: __move_constructor::<_Traits, T>::new_in_place_index_t::<N, U, V>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new<U: Copy>(p1: U) -> Self
    where
        __dtor<_Traits, T>: New_12<U>,
    {
        Self { base: __move_constructor::<_Traits, T>::new::<U>(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: U)
    where
        T: Construct_2<N, U, V>,
    {
        __move_constructor::<_Traits, T>::construct::<N, U, V>(this as *mut __move_constructor<_Traits, T>, p1, p2);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __move_constructor<_Traits, T>: ConstructMove,
    {
        <__move_constructor<_Traits, T> as ConstructMove>::construct_move(
            this as *mut __move_constructor<_Traits, T>,
            p1 as *mut __move_constructor<_Traits, T>,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __dtor<_Traits, T>: Destroy_3,
        T: Destroy_2,
    {
        __move_constructor::<_Traits, T>::destroy(this as *mut __move_constructor<_Traits, T>);
    }
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, __that: *const Self);
}

pub trait Destroy_6: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> New_6<N, U, V> for __copy_constructor<_Traits, T>
where
    T: New_2<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self {
        __copy_constructor::<_Traits, T>::new_in_place_index_t::<N, U, V>(p1, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructCopy
    for __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>
where
    X: New_4,
    VisitationBase: VisitAlt<
            T,
            U,
            V,
            W,
            X,
            DestroyClosure<__traits<T, U, V, W>>,
            *mut __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
        > + VisitAltAt_3<
            T,
            U,
            V,
            W,
            X,
            CtorGenericConstructClosure<__traits<T, U, V, W>, *const Self, __base_3<1, T, U, V, W, X>>,
        >,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __that: *const Self) {
        __copy_constructor::<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>::construct_copy(this, __that)
    }
}

impl<_Traits: Copy, T: Copy> Destroy_6 for __copy_constructor<_Traits, T>
where
    __dtor<_Traits, T>: Destroy_3,
    T: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __copy_constructor::<_Traits, T>::destroy(this) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ConstructCopy
    for __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>
where
    W: New_5,
    VisitationBase: VisitAlt_2<
            T,
            U,
            V,
            W,
            DestroyClosure<__traits_2<T, U, V>>,
            *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        > + VisitAltAt_4<T, U, V, W, CtorGenericConstructClosure<__traits_2<T, U, V>, *const Self, __base<1, T, U, V, W>>>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __that: *const Self) {
        __copy_constructor::<__traits_2<T, U, V>, __base<1, T, U, V, W>>::construct_copy_traits___copy_constructor(
            this, __that,
        )
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy for __copy_constructor<TraitsMonostateUsize, BaseMonostateUsize> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __that: *const Self) {
        __copy_constructor::<TraitsMonostateUsize, BaseMonostateUsize>::construct_copy_monostate(this, __that)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy for __copy_constructor<TraitsTuple, BaseTuple> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __that: *const Self) {
        __copy_constructor::<TraitsTuple, BaseTuple>::construct_copy_list(this, __that)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __that: *const Self)
    where
        X: New_4,
        VisitationBase: VisitAlt<
                T,
                U,
                V,
                W,
                X,
                DestroyClosure<__traits<T, U, V, W>>,
                *mut __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            > + VisitAltAt_3<
                T,
                U,
                V,
                W,
                X,
                CtorGenericConstructClosure<__traits<T, U, V, W>, *const Self, __base_3<1, T, U, V, W, X>>,
            >,
    {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor::<__traits<T, U, V, W>, __dtor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>>::__generic_construct_traits___copy_constructor(&raw mut (*this).base.base, __that);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>> {
    #[inline]
    pub unsafe fn construct_copy_traits___copy_constructor(this: *mut Self, __that: *const Self)
    where
        W: New_5,
        VisitationBase: VisitAlt_2<
                T,
                U,
                V,
                W,
                DestroyClosure<__traits_2<T, U, V>>,
                *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            > + VisitAltAt_4<
                T,
                U,
                V,
                W,
                CtorGenericConstructClosure<__traits_2<T, U, V>, *const Self, __base<1, T, U, V, W>>,
            >,
    {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor::<__traits_2<T, U, V>, __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>::__generic_construct_traits___copy_constructor_2(&raw mut (*this).base.base, __that);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyConstructorErr<T, U = TemporalError, V = UnionAvailable_4<0, Ok<T>, Err<U>, 1, 2>> {
    pub base: __move_constructor<__traits_3<Ok<T>, Err<U>>, __base_2<1, Ok<T>, Err<U>, V>>,
    pub _of: std::marker::PhantomData<(T, U)>,
}

impl<T: Copy, U: Copy, V: Copy> CopyConstructorErr<T, U, V> {
    #[inline]
    pub unsafe fn new<const N: usize, W: Copy, X: Copy>(p1: in_place_index_t<N>, p2: W) -> Self
    where
        __base_2<1, Ok<T>, Err<U>, V>: New_2<N, W, X>,
    {
        Self {
            base: __move_constructor::<__traits_3<Ok<T>, Err<U>>, __base_2<1, Ok<T>, Err<U>, V>>::new_in_place_index_t::<
                N,
                W,
                X,
            >(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt_3<
                Ok<T>,
                Err<U>,
                V,
                DestroyClosure<__traits_3<Ok<T>, Err<U>>>,
                *mut __dtor<__traits_3<Ok<T>, Err<U>>, __base_2<1, Ok<T>, Err<U>, V>>,
            >,
        V: Destroy,
    {
        __move_constructor::<__traits_3<Ok<T>, Err<U>>, __base_2<1, Ok<T>, Err<U>, V>>::destroy(
            this as *mut __move_constructor<__traits_3<Ok<T>, Err<U>>, __base_2<1, Ok<T>, Err<U>, V>>,
        );
    }
}

pub type CopyConstructorMonostate = CopyConstructorErr<UniquePtrProvider, monostate, UnionProvider>;

impl<const N: usize, W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> New_6<N, W, X> for CopyConstructorErr<T, U, V>
where
    __base_2<1, Ok<T>, Err<U>, V>: New_2<N, W, X>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: W) -> Self { CopyConstructorErr::<T, U, V>::new::<N, W, X>(p1, p2) }
}

impl<T: Copy, U: Copy, V: Copy> Destroy_6 for CopyConstructorErr<T, U, V>
where
    VisitationBase: VisitAlt_3<
            Ok<T>,
            Err<U>,
            V,
            DestroyClosure<__traits_3<Ok<T>, Err<U>>>,
            *mut __dtor<__traits_3<Ok<T>, Err<U>>, __base_2<1, Ok<T>, Err<U>, V>>,
        >,
    V: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CopyConstructorErr::<T, U, V>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment<_Traits, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type AssignmentI8Traits =
    __assignment<__traits_3<i8, ElementOfImplCorpusType>, CopyConstructorElementOfImplCorpusType>;

impl<_Traits: Copy, T: Copy> __assignment<_Traits, T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_6<N, U, V>,
    {
        Self { base: <T as New_6<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_6,
    {
        <T as Destroy_6>::destroy(this as *mut T);
    }
}

#[cfg(feature = "unittests")]
pub type AssignmentCopyableAnyCopyableAny = __assignment<
    TraitsCopyableAnyCopyableAny,
    __copy_constructor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
>;

impl<_Traits: Copy, T: Copy> __assignment<_Traits, __copy_constructor<_Traits, T>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        __copy_constructor<_Traits, T>: ConstructCopy,
    {
        <__copy_constructor<_Traits, T> as ConstructCopy>::construct_copy(
            this as *mut __copy_constructor<_Traits, T>,
            p1 as *const __copy_constructor<_Traits, T>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __move_constructor<_Traits, T>: ConstructMove,
    {
        __copy_constructor::<_Traits, T>::construct_move(
            this as *mut __copy_constructor<_Traits, T>,
            p1 as *mut __copy_constructor<_Traits, T>,
        );
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: U)
    where
        T: Construct_2<N, U, V>,
    {
        __copy_constructor::<_Traits, T>::construct::<N, U, V>(this as *mut __copy_constructor<_Traits, T>, p1, p2);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        T: New_9,
    {
        Self { base: __copy_constructor::<_Traits, T>::new::<in_place_index_t<0>>(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __assign_alt_2<const IP: usize, _Tp: Copy, _Arg: Copy, U: Copy>(
        this: *mut Self,
        __a: *mut __alt<IP, _Tp>,
        __arg: *mut _Tp,
    ) where
        T: Index_2,
        Self: Emplace_10<_Tp, IP, _Arg, U>,
    {
        if <T as Index_2>::index(&raw const (*this).base.base.base.base.base) == IP {
            (*__a).__value = *__arg;
        } else {
            <Self as Emplace_10<_Tp, IP, _Arg, U>>::__emplace(this, __arg);
        }
    }
}

#[cfg(feature = "unittests")]
pub type AssignmentCopyableAnyCopyableAnyListTuple = __assignment<
    TraitsCopyableAnyCopyableAnyListTuple,
    __copy_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
>;

pub type AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType = __assignment<
    TraitsElementOfImplCorpusType,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

pub type AssignmentElementOfImplCorpusTypeTraitsI32 =
    __assignment<__traits_3<ElementOfImplCorpusType, i32>, CopyConstructorI32>;

#[cfg(feature = "unittests")]
pub type AssignmentElementOfImplCorpusTypeTraitsI8U8 = __assignment<
    TraitsElementOfImplCorpusTypeU8,
    __copy_constructor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
>;

#[cfg(feature = "unittests")]
pub type AssignmentElementOfImplCorpusTypeTraitsI8U16 = __assignment<
    TraitsElementOfImplCorpusTypeU16,
    __copy_constructor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
>;

pub type AssignmentElementOfImplCorpusTypeTraitsU32 =
    __assignment<__traits_3<ElementOfImplCorpusType, u32>, CopyConstructorU32ElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type AssignmentExitCodeT = __assignment<__traits_3<ExitCodeT, SignalT>, CopyConstructorSignalT>;

pub type AssignmentI32Register =
    __assignment<TraitsI32Register, CopyConstructorTriviallyAvailable<TraitsI32Register, BaseI32TriviallyAvailable>>;

pub type AssignmentI32String = __assignment<TraitsI32String, __copy_constructor<TraitsI32String, BaseI32Available>>;

#[cfg(feature = "unittests")]
pub type AssignmentMonostateRegexpDFAEdge = __assignment<
    TraitsMonostateRegexpDFAEdge,
    __copy_constructor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
>;

#[cfg(feature = "unittests")]
pub type AssignmentMonostateUsize =
    __assignment<TraitsMonostateUsize, __copy_constructor<TraitsMonostateUsize, BaseMonostateUsize>>;

pub type AssignmentMonostateCompareOperationHint = __assignment<
    TraitsMonostateCompareOperationHint,
    CopyConstructorTriviallyAvailable<TraitsMonostateCompareOperationHint, BaseMonostateCompareOperationHint>,
>;

#[cfg(feature = "unittests")]
pub type AssignmentElementOfImplCorpusTypeTupleTraits = __assignment<
    TraitsElementOfImplCorpusTypeTuple,
    CopyConstructorTriviallyAvailable<TraitsElementOfImplCorpusTypeTuple, BaseElementOfImplCorpusTypeTuple>,
>;

#[cfg(feature = "unittests")]
pub type AssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits = __assignment<
    TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
    __copy_constructor<
        TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
        BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    >,
>;

#[cfg(feature = "unittests")]
pub type AssignmentList = __assignment<TraitsTuple, __copy_constructor<TraitsTuple, BaseTuple>>;

#[cfg(feature = "unittests")]
pub type AssignmentElementOfImplCorpusTypeTupleVariantTupleTraits = __assignment<
    TraitsElementOfImplCorpusTypeTupleVariantTuple,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusTypeTupleVariantTuple,
        BaseElementOfImplCorpusTypeTupleVariantTuple,
    >,
>;

impl<T: Copy, U: Copy>
    __assignment<
        __traits_3<T, U>,
        CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>>,
    >
{
    #[inline]
    pub unsafe fn with__in_place_index_t_move(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: CopyConstructorTriviallyAvailable::<
                __traits_3<T, U>,
                __base_2<0, T, U, UnionTriviallyAvailable<0, T, U, 1, 2>>,
            >::new_in_place_index_t_move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_3<const IP: usize, _Tp: Copy, _Arg: Copy>(
        this: *mut Self,
        __a: *mut __alt<IP, _Tp>,
        __arg: *mut _Tp,
    ) where
        Self: Emplace_3<_Tp, IP, _Arg>,
    {
        if (*this).base.base.base.base.base.index_2() == IP {
            (*__a).__value = *__arg;
        } else {
            <Self as Emplace_3<_Tp, IP, _Arg>>::__emplace(this, __arg);
        }
    }
}

pub type AssignmentBool = __assignment<TraitsBool, CopyConstructorTriviallyAvailable<TraitsBool, BaseBool>>;

pub type AssignmentF64 = __assignment<TraitsF64, CopyConstructorTriviallyAvailable<TraitsF64, BaseF64>>;

pub type AssignmentIsize = __assignment<TraitsIsize, CopyConstructorTriviallyAvailable<TraitsIsize, BaseIsize>>;

pub type AssignmentI8OkTraits = __assignment<TraitsI8, CopyConstructorTriviallyAvailable<TraitsI8, BaseI8Ok>>;

pub type AssignmentString = __assignment<TraitsString, __copy_constructor<TraitsString, BaseString>>;

pub type AssignmentDuration = __assignment<TraitsDuration, CopyConstructorErr<UniquePtrDuration>>;

pub type AssignmentInstant = __assignment<TraitsInstant, CopyConstructorErr<UniquePtrInstant>>;

pub type AssignmentParsedDate = __assignment<TraitsParsedDate, CopyConstructorErr<UniquePtrParsedDate>>;

pub type AssignmentParsedDateTime = __assignment<TraitsParsedDateTime, CopyConstructorErr<UniquePtrParsedDateTime>>;

pub type AssignmentParsedZonedDateTime =
    __assignment<TraitsParsedZonedDateTime, CopyConstructorErr<UniquePtrParsedZonedDateTime>>;

pub type AssignmentPlainDate = __assignment<TraitsPlainDate, CopyConstructorErr<UniquePtrPlainDate>>;

pub type AssignmentPlainDateTime = __assignment<TraitsPlainDateTime, CopyConstructorErr<UniquePtrPlainDateTime>>;

pub type AssignmentPlainMonthDay = __assignment<TraitsPlainMonthDay, CopyConstructorErr<UniquePtrPlainMonthDay>>;

pub type AssignmentPlainTime = __assignment<TraitsPlainTime, CopyConstructorErr<UniquePtrPlainTime>>;

pub type AssignmentPlainYearMonth = __assignment<TraitsPlainYearMonth, CopyConstructorErr<UniquePtrPlainYearMonth>>;

pub type AssignmentZonedDateTime = __assignment<TraitsZonedDateTime, CopyConstructorErr<UniquePtrZonedDateTime>>;

pub type AssignmentOwnedRelativeTo = __assignment<TraitsOwnedRelativeTo, CopyConstructorErr<OwnedRelativeTo>>;

pub type AssignmentTimeZone =
    __assignment<TraitsTimeZone, CopyConstructorTriviallyAvailable<TraitsTimeZone, BaseTimeZone>>;

impl AssignmentTimeZone {
    #[inline]
    pub unsafe fn with_time_zone(p1: in_place_index_t<0>, p2: *mut Ok<TimeZone>) -> Self {
        Self {
            base: CopyConstructorTriviallyAvailable::<TraitsTimeZone, BaseTimeZone>::new_time_zone(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type AssignmentWasmModuleObject = __assignment<
    TraitsWasmModuleObject,
    CopyConstructorTriviallyAvailable<TraitsWasmModuleObject, BaseWasmModuleObject>,
>;

pub type AssignmentHistogramUpdate =
    __assignment<TraitsHistogramUpdate, CopyConstructorTriviallyAvailable<TraitsHistogramUpdate, BaseHistogramUpdate>>;

impl AssignmentHistogramUpdate {
    #[inline]
    pub unsafe fn with_histogram_update_stats_counter_update(
        p1: in_place_index_t<2>,
        p2: *mut StatsCounterUpdate,
    ) -> Self {
        Self { base: CopyConstructorTriviallyAvailable::<TraitsHistogramUpdate, BaseHistogramUpdate>::new_histogram_update_stats_counter_update(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_histogram_update_timed_histogram_update(
        p1: in_place_index_t<1>,
        p2: *mut TimedHistogramUpdate,
    ) -> Self {
        Self { base: CopyConstructorTriviallyAvailable::<TraitsHistogramUpdate, BaseHistogramUpdate>::new_histogram_update_timed_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type AssignmentPageIterator =
    __assignment<TraitsPageIterator, CopyConstructorTriviallyAvailable<TraitsPageIterator, BasePageIterator>>;

pub type AssignmentZone =
    __assignment<__traits_3<*mut Zone, *mut AccountingAllocator>, CopyConstructorAccountingAllocator>;

pub type AssignmentOptionMatchWildcardChangeOpAssumption = __assignment<
    TraitsOptionMatchWildcardChangeOpAssumption,
    CopyConstructorTriviallyAvailable<
        TraitsOptionMatchWildcardChangeOpAssumption,
        BaseOptionMatchWildcardChangeOpAssumption,
    >,
>;

pub type AssignmentOptionMatchWildcardChangeOpKind = __assignment<
    TraitsOptionMatchWildcardChangeOpKind,
    CopyConstructorTriviallyAvailable<TraitsOptionMatchWildcardChangeOpKind, BaseOptionMatchWildcardChangeOpKind>,
>;

pub type AssignmentOptionMatchWildcardRegisterRepresentation = __assignment<
    TraitsOptionMatchWildcardRegisterRepresentation,
    CopyConstructorTriviallyAvailable<
        TraitsOptionMatchWildcardRegisterRepresentation,
        BaseOptionMatchWildcardRegisterRepresentation,
    >,
>;

pub type AssignmentOptionMatchWildcardWordBinopOpKind = __assignment<
    TraitsOptionMatchWildcardWordBinopOpKind,
    CopyConstructorTriviallyAvailable<TraitsOptionMatchWildcardWordBinopOpKind, BaseOptionMatchWildcardWordBinopOpKind>,
>;

impl<T: Copy>
    __assignment<
        __traits_2<OptionMatchWildcard<T>, T, *mut T>,
        CopyConstructorTriviallyAvailable<
            __traits_2<OptionMatchWildcard<T>, T, *mut T>,
            __base<
                0,
                OptionMatchWildcard<T>,
                T,
                *mut T,
                UnionTriviallyAvailable_3<
                    0,
                    OptionMatchWildcard<T>,
                    T,
                    *mut T,
                    UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn with__in_place_index_t_ptr_ref(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: CopyConstructorTriviallyAvailable::<
                __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                __base<
                    0,
                    OptionMatchWildcard<T>,
                    T,
                    *mut T,
                    UnionTriviallyAvailable_3<
                        0,
                        OptionMatchWildcard<T>,
                        T,
                        *mut T,
                        UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                    >,
                >,
            >::new_in_place_index_t_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type AssignmentOptionMatchWildcardWordRepresentation = __assignment<
    TraitsOptionMatchWildcardWordRepresentation,
    CopyConstructorTriviallyAvailable<
        TraitsOptionMatchWildcardWordRepresentation,
        BaseOptionMatchWildcardWordRepresentation,
    >,
>;

pub type AssignmentValueMatchWildcardF32 = __assignment<
    TraitsValueMatchWildcardF32,
    CopyConstructorTriviallyAvailable<TraitsValueMatchWildcardF32, BaseValueMatchWildcardF32>,
>;

pub type AssignmentValueMatchWildcard = __assignment<
    TraitsValueMatchWildcard,
    CopyConstructorTriviallyAvailable<TraitsValueMatchWildcard, BaseValueMatchWildcard>,
>;

impl AssignmentValueMatchWildcard {
    #[inline]
    pub unsafe fn with_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<UntaggedUnionWord32>) -> Self {
        Self { base: CopyConstructorTriviallyAvailable::<TraitsValueMatchWildcard, BaseValueMatchWildcard>::new_value_match_wildcard(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type AssignmentValueMatchWildcardU32 = __assignment<
    TraitsValueMatchWildcardU32,
    CopyConstructorTriviallyAvailable<TraitsValueMatchWildcardU32, BaseValueMatchWildcardU32>,
>;

pub type AssignmentValueMatchWildcardUsize = __assignment<
    TraitsValueMatchWildcardUsize,
    CopyConstructorTriviallyAvailable<TraitsValueMatchWildcardUsize, BaseValueMatchWildcardUsize>,
>;

pub type AssignmentFlag = __assignment<__traits_3<Flag, Flag>, CopyConstructorFlag>;

pub type AssignmentGenericKind = __assignment<__traits_3<GenericKind, u32>, CopyConstructorU32GenericKind>;

#[cfg(feature = "testing")]
pub type AssignmentWasmValuePrintSymbol = __assignment<__traits_3<WasmValue, PrintSymbol>, CopyConstructorPrintSymbol>;

pub type AssignmentWasmValueMessageTemplate =
    __assignment<__traits_3<WasmValue, MessageTemplate>, CopyConstructorMessageTemplate>;

#[cfg(feature = "unittests")]
pub type AssignmentFunctionType =
    __assignment<TraitsFunctionType, __copy_constructor<TraitsFunctionType, BaseFunctionType>>;

#[cfg(feature = "unittests")]
pub type AssignmentNumType = __assignment<__traits_3<NumType, RefType>, CopyConstructorRefType>;

impl<T: Copy, U: Copy, V: Copy>
    __assignment<__traits_3<T, U>, CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>
{
    #[inline]
    pub unsafe fn __emplace_0<_Args0: Copy>(this: *mut Self, __args: *mut T) -> *mut T
    where
        V: v8_persistent_handle::New<in_place_index_t<0>, T, _Args0>,
        AccessUnion: GetAlt_4<V, 0, T, *mut V>,
    {
        DtorTriviallyAvailable::<__traits_3<T, U>, __base_2<0, T, U, V>>::__destroy(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_ptr_ptr_3::<V, in_place_index_t<0>, T, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_0::<T, U, V>(this)).__value
    }
}

impl<T: Copy, U: Copy, V: Copy, _Args0: Copy, W: Copy>
    __assignment<
        __traits<T, U, V, _Args0>,
        __copy_constructor<__traits<T, U, V, _Args0>, __base_3<1, T, U, V, _Args0, W>>,
    >
{
    #[inline]
    pub unsafe fn __emplace_3<X: Copy, Y: Copy>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt<
                T,
                U,
                V,
                _Args0,
                W,
                DestroyClosure<__traits<T, U, V, _Args0>>,
                *mut __dtor<__traits<T, U, V, _Args0>, __base_3<1, T, U, V, _Args0, W>>,
            >,
        W: New<3, *mut _Args0, _Args0>,
        AccessUnion: GetAlt_23<W, 3, _Args0, *mut W, *mut X, Y>,
    {
        __dtor::<__traits<T, U, V, _Args0>, __base_3<1, T, U, V, _Args0, W>>::__destroy_2(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_in_place_index_t_union::<W, 3, *mut _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
            __args,
        );
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_3::<T, U, V, _Args0, W, X, Y>(this)).__value
    }
}

impl<_Args0: Copy, T: Copy, U: Copy, V: Copy>
    __assignment<__traits_2<_Args0, T, U>, __copy_constructor<__traits_2<_Args0, T, U>, __base<1, _Args0, T, U, V>>>
{
    #[inline]
    pub unsafe fn __emplace_0_move(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt_2<
                _Args0,
                T,
                U,
                V,
                DestroyClosure<__traits_2<_Args0, T, U>>,
                *mut __dtor<__traits_2<_Args0, T, U>, __base<1, _Args0, T, U, V>>,
            >,
        V: v8_persistent_handle::New<in_place_index_t<0>, *mut _Args0, _Args0>,
        AccessUnion: GetAlt_10<V, 0, _Args0, *mut V>,
    {
        __dtor::<__traits_2<_Args0, T, U>, __base<1, _Args0, T, U, V>>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_ptr_ptr_3::<V, in_place_index_t<0>, *mut _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            __args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_0_3::<_Args0, T, U, V>(this)).__value
    }
}

impl<T: Copy, _Args0: Copy>
    __assignment<
        __traits_3<T, _Args0>,
        CopyConstructorTriviallyAvailable<
            __traits_3<T, _Args0>,
            __base_2<0, T, _Args0, UnionTriviallyAvailable<0, T, _Args0, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __emplace_1(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        DtorTriviallyAvailable::<
            __traits_3<T, _Args0>,
            __base_2<0, T, _Args0, UnionTriviallyAvailable<0, T, _Args0, 1, 2>>,
        >::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union::<UnionTriviallyAvailable<0, T, _Args0, 1, 2>, 1, _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_1::<
            T,
            _Args0,
            UnionTriviallyAvailable<0, T, _Args0, 1, 2>,
        >(this))
        .__value
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __assignment<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __emplace_element_of_impl_corpus_type_element_of_impl_corpus_type_move(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType
    where
        VisitationBase: VisitAlt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
    {
        __dtor::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >::__destroy_2(&raw mut (*this).base.base.base.base);
        __construct_at_ptr_ptr_3::<
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            in_place_index_t<0>,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
        >(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_0_2::<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_i8_variant_tuple_list(
        this: *mut Self,
        __args: *mut ListI8VariantTupleAllocator,
    ) -> *mut ListI8VariantTupleAllocator
    where
        VisitationBase: VisitAlt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
    {
        __dtor::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >::__destroy_2(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union_2::<
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            1,
            *mut ListI8VariantTupleAllocator,
            ListI8VariantTupleAllocator,
        >(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_1_2::<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            *mut UnionAvailable_3<1, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >(this))
        .__value
    }

    #[inline]
    pub unsafe fn __emplace_i8_tuple_list(
        this: *mut Self,
        __args: *mut ListI8TupleAllocator,
    ) -> *mut ListI8TupleAllocator
    where
        VisitationBase: VisitAlt<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
    {
        __dtor::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >::__destroy_2(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union_2::<
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            2,
            *mut ListI8TupleAllocator,
            ListI8TupleAllocator,
        >(&raw mut (*this).base.base.base.base.base.__data, IN_PLACE_INDEX_2, __args);
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_2::<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            UnionAvailable_3<1, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            *mut UnionAvailable_2<
                2,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                UnionAvailable_5<3, vector<T, allocator<T>>, 4>,
            >,
        >(this))
        .__value
    }
}

impl<T: Copy, _Args0: Copy, U: Copy>
    __assignment<__traits_3<T, _Args0>, __copy_constructor<__traits_3<T, _Args0>, __base_2<1, T, _Args0, U>>>
{
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn __emplace_1_2(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt_3<
                T,
                _Args0,
                U,
                DestroyClosure<__traits_3<T, _Args0>>,
                *mut __dtor<__traits_3<T, _Args0>, __base_2<1, T, _Args0, U>>,
            >,
        U: Construct<1, *mut _Args0, _Args0>,
        AccessUnion: GetAlt_5<U, 1, _Args0, *mut U>,
    {
        __dtor::<__traits_3<T, _Args0>, __base_2<1, T, _Args0, U>>::__destroy_3(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union_2::<U, 1, *mut _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
            __args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_1_4::<T, _Args0, U>(this)).__value
    }
}

impl<T: Copy, _Args0: Copy, U: Copy, V: Copy>
    __assignment<__traits_2<T, _Args0, U>, __copy_constructor<__traits_2<T, _Args0, U>, __base<1, T, _Args0, U, V>>>
{
    #[inline]
    pub unsafe fn __emplace_1_3<W: Copy>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt_2<
                T,
                _Args0,
                U,
                V,
                DestroyClosure<__traits_2<T, _Args0, U>>,
                *mut __dtor<__traits_2<T, _Args0, U>, __base<1, T, _Args0, U, V>>,
            >,
        V: New<1, *mut _Args0, _Args0>,
        AccessUnion: GetAlt_13<V, 1, _Args0, *mut V, W>,
    {
        __dtor::<__traits_2<T, _Args0, U>, __base<1, T, _Args0, U, V>>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union::<V, 1, *mut _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
            __args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_1_3::<T, _Args0, U, V, W>(this)).__value
    }
}

impl<T: Copy, U: Copy, _Args0: Copy, V: Copy>
    __assignment<__traits_2<T, U, _Args0>, __copy_constructor<__traits_2<T, U, _Args0>, __base<1, T, U, _Args0, V>>>
{
    #[inline]
    pub unsafe fn __emplace<W: Copy>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt_2<
                T,
                U,
                _Args0,
                V,
                DestroyClosure<__traits_2<T, U, _Args0>>,
                *mut __dtor<__traits_2<T, U, _Args0>, __base<1, T, U, _Args0, V>>,
            >,
        V: New<2, *mut _Args0, _Args0>,
        AccessUnion: GetAlt_14<V, 2, _Args0, *mut V, W>,
    {
        __dtor::<__traits_2<T, U, _Args0>, __base<1, T, U, _Args0, V>>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union::<V, 2, *mut _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
            __args,
        );
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_2_2::<T, U, _Args0, V, W>(this)).__value
    }
}

#[cfg(feature = "unittests")]
impl AssignmentMonostateRegexpDFAEdge {
    #[inline]
    pub unsafe fn __assign_alt_monostate<T: Copy, _Arg: Copy>(this: *mut Self, __a: *mut __alt<0, monostate>, __arg: T)
    where
        Self: Emplace_8<T, _Arg>,
    {
        if BaseMonostateRegexpDFAEdge::index(&raw const (*this).base.base.base.base.base) != 0 {
            <Self as Emplace_8<T, _Arg>>::__emplace(this, __arg);
        }
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>
{
    #[inline]
    pub unsafe fn __assign_alt<const IP: usize, _Tp: Copy, X: Copy>(
        this: *mut Self,
        __a: *mut __alt<IP, _Tp>,
        __arg: *mut _Tp,
    ) where
        _Tp: AssignMove<*mut _Tp, (), ()>,
        Self: Emplace_2<_Tp, IP, X>,
    {
        if __base::<1, T, U, V, W>::index(&raw const (*this).base.base.base.base.base) == IP {
            <_Tp as AssignMove<*mut _Tp, (), ()>>::assign_move(&raw mut (*__a).__value, __arg);
        } else {
            <Self as Emplace_2<_Tp, IP, X>>::__emplace(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __generic_assign(
        this: *mut Self,
        __that: *mut __move_assignment<
            __traits_2<T, U, V>,
            __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        >,
    ) where
        VisitationBase: VisitAlt_2<
                T,
                U,
                V,
                W,
                DestroyClosure<__traits_2<T, U, V>>,
                *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            > + VisitAltAt_5<
                T,
                U,
                V,
                W,
                AssignmentGenericAssignClosure<
                    __move_assignment<
                        __traits_2<T, U, V>,
                        __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    >,
                    T,
                    U,
                    V,
                    W,
                >,
                *mut Self,
            >,
    {
        if __base::<1, T, U, V, W>::valueless_by_exception(&raw const (*this).base.base.base.base.base)
            && __base::<1, T, U, V, W>::valueless_by_exception(__that as *const __base<1, T, U, V, W>)
        {
            // do nothing.
        } else if __base::<1, T, U, V, W>::valueless_by_exception(__that as *const __base<1, T, U, V, W>) {
            __dtor::<__traits_2<T, U, V>, __base<1, T, U, V, W>>::__destroy(&raw mut (*this).base.base.base.base);
        } else {
            <VisitationBase as VisitAltAt_5<
                T,
                U,
                V,
                W,
                AssignmentGenericAssignClosure<
                    __move_assignment<
                        __traits_2<T, U, V>,
                        __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    >,
                    T,
                    U,
                    V,
                    W,
                >,
                *mut Self,
            >>::__visit_alt_at(
                __base::<1, T, U, V, W>::index(__that as *const __base<1, T, U, V, W>),
                &mut AssignmentGenericAssignClosure::<
                    __move_assignment<
                        __traits_2<T, U, V>,
                        __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    >,
                    T,
                    U,
                    V,
                    W,
                > {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
                this,
                __that,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentGenericAssignClosure<_That, T, U, V, W = UnionAvailable<0, T, U, V, 1, 2, 3>> {
    pub this_: *mut __assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
    pub _of: std::marker::PhantomData<(_That, T, U, V)>,
}

#[cfg(feature = "unittests")]
impl AssignmentGenericAssignClosureMonostateTraitsCopyAssignment {
    #[inline]
    pub unsafe fn call_alt<const N: usize, T: Copy>(
        this: *const Self,
        __this_alt: *mut __alt<N, T>,
        __that_alt: *const __alt<N, T>,
    ) where
        AssignmentMonostateRegexpDFAEdge: AssignAlt<N, T, *const T, *const T>,
    {
        <AssignmentMonostateRegexpDFAEdge as AssignAlt<N, T, *const T, *const T>>::__assign_alt(
            (*this).this_,
            __this_alt,
            &raw const (*__that_alt).__value,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    AssignmentGenericAssignClosure<
        __move_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        T,
        U,
        V,
        W,
    >
{
    #[inline]
    pub unsafe fn call<const N: usize, X: Copy>(
        this: *const Self,
        __this_alt: *mut __alt<N, X>,
        __that_alt: *mut __alt<N, X>,
    ) where
        __assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>:
            AssignAlt<N, X, *mut X, X>,
    {
        <__assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>> as AssignAlt<N, X, *mut X, X>>::__assign_alt((*this).this_, __this_alt, &raw mut (*__that_alt).__value);
    }
}

pub trait Emplace_3<T, const IP: usize, _Args0>: Sized {
    unsafe fn __emplace(this: *mut Self, __args: *mut T) -> *mut T;
}

pub trait Emplace<_Args0, const IP: usize, T, U>: Sized {
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0;
}

pub trait Emplace_2<_Args0, const IP: usize, T>: Sized {
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0;
}

pub trait Emplace_10<T, const IP: usize, _Args0, U>: Sized {
    unsafe fn __emplace(this: *mut Self, __args: *mut T) -> *mut T;
}

pub trait Emplace_6<_Args0, const IP: usize>: Sized {
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0;
}

#[cfg(feature = "unittests")]
pub trait Emplace_8<T, _Args0>: Sized {
    unsafe fn __emplace(this: *mut AssignmentMonostateRegexpDFAEdge, __args: T) -> *mut monostate;
}

#[cfg(feature = "unittests")]
pub trait Emplace_9<T, const IP: usize>: Sized {
    unsafe fn __emplace(this: *mut AssignmentMonostateRegexpDFAEdge) -> *mut T;
}

#[cfg(feature = "unittests")]
pub trait Emplace_4<T, const IP: usize>: Sized {
    unsafe fn __emplace(this: *mut AssignmentMonostateUsize) -> *mut T;
}

impl<T: Copy, _Args0: Copy, U: Copy, V: Copy> Emplace_3<T, 0, _Args0>
    for __assignment<__traits_3<T, U>, CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>
where
    V: v8_persistent_handle::New<in_place_index_t<0>, T, _Args0>,
    AccessUnion: GetAlt_4<V, 0, T, *mut V>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut T) -> *mut T {
        __assignment::<__traits_3<T, U>, CopyConstructorTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>::__emplace_0::<_Args0>(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_3<ElementOfImplCorpusType, 1, ElementOfImplCorpusType> for AssignmentI8Traits {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
        AssignmentI8Traits::__emplace_element_of_impl_corpus_type_i8(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<CopyableAny, 0, (), ()> for AssignmentCopyableAnyCopyableAny {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        AssignmentCopyableAnyCopyableAny::__emplace_copyable_any_0(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<CopyableAny, 1, (), ()> for AssignmentCopyableAnyCopyableAny {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        AssignmentCopyableAnyCopyableAny::__emplace_copyable_any_1(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<CopyableAny, 2, (), ()> for AssignmentCopyableAnyCopyableAny {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        AssignmentCopyableAnyCopyableAny::__emplace_copyable_any_2(this, __args)
    }
}

impl<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> Emplace<_Args0, 3, X, Y>
    for __assignment<
        __traits<T, U, V, _Args0>,
        __copy_constructor<__traits<T, U, V, _Args0>, __base_3<1, T, U, V, _Args0, W>>,
    >
where
    VisitationBase: VisitAlt<
            T,
            U,
            V,
            _Args0,
            W,
            DestroyClosure<__traits<T, U, V, _Args0>>,
            *mut __dtor<__traits<T, U, V, _Args0>, __base_3<1, T, U, V, _Args0, W>>,
        >,
    W: New<3, *mut _Args0, _Args0>,
    AccessUnion: GetAlt_23<W, 3, _Args0, *mut W, *mut X, Y>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<
            __traits<T, U, V, _Args0>,
            __copy_constructor<__traits<T, U, V, _Args0>, __base_3<1, T, U, V, _Args0, W>>,
        >::__emplace_3::<X, Y>(this, __args)
    }
}

impl<_Args0: Copy, T: Copy, U: Copy, V: Copy> Emplace_2<_Args0, 0, ()>
    for __assignment<__traits_2<_Args0, T, U>, __copy_constructor<__traits_2<_Args0, T, U>, __base<1, _Args0, T, U, V>>>
where
    VisitationBase: VisitAlt_2<
            _Args0,
            T,
            U,
            V,
            DestroyClosure<__traits_2<_Args0, T, U>>,
            *mut __dtor<__traits_2<_Args0, T, U>, __base<1, _Args0, T, U, V>>,
        >,
    V: v8_persistent_handle::New<in_place_index_t<0>, *mut _Args0, _Args0>,
    AccessUnion: GetAlt_10<V, 0, _Args0, *mut V>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<__traits_2<_Args0, T, U>, __copy_constructor<__traits_2<_Args0, T, U>, __base<1, _Args0, T, U, V>>>::__emplace_0_move(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_2<ElementOfImplCorpusType, 0, ()> for AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
        AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType::__emplace_element_of_impl_corpus_type_element_of_impl_corpus_type_traits_0(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_2<ElementOfImplCorpusType, 1, ()> for AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
        AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType::__emplace_element_of_impl_corpus_type_element_of_impl_corpus_type_traits_1(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_2<TupleElementOfImplCorpusTypeU8U8, 2, ()>
    for AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn __emplace(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeU8U8,
    ) -> *mut TupleElementOfImplCorpusTypeU8U8 {
        AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType::__emplace_element_of_impl_corpus_type_tuple(
            this, __args,
        )
    }
}

impl<_Args0: Copy, T: Copy> Emplace_3<_Args0, 1, _Args0>
    for __assignment<
        __traits_3<T, _Args0>,
        CopyConstructorTriviallyAvailable<
            __traits_3<T, _Args0>,
            __base_2<0, T, _Args0, UnionTriviallyAvailable<0, T, _Args0, 1, 2>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<
            __traits_3<T, _Args0>,
            CopyConstructorTriviallyAvailable<
                __traits_3<T, _Args0>,
                __base_2<0, T, _Args0, UnionTriviallyAvailable<0, T, _Args0, 1, 2>>,
            >,
        >::__emplace_1(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Emplace<ElementOfImplCorpusType, 0, (), ()>
    for __assignment<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
    >
where
    VisitationBase: VisitAlt<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
        __assignment::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >::__emplace_element_of_impl_corpus_type_element_of_impl_corpus_type_move(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Emplace<ListI8VariantTupleAllocator, 1, (), ()>
    for __assignment<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
    >
where
    VisitationBase: VisitAlt<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut ListI8VariantTupleAllocator) -> *mut ListI8VariantTupleAllocator {
        __assignment::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >::__emplace_i8_variant_tuple_list(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Emplace<ListI8TupleAllocator, 2, (), ()>
    for __assignment<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __base_3<
                1,
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            >,
        >,
    >
where
    VisitationBase: VisitAlt<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut ListI8TupleAllocator) -> *mut ListI8TupleAllocator {
        __assignment::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >::__emplace_i8_tuple_list(this, __args)
    }
}

#[cfg(feature = "fuzzers")]
impl Emplace_10<i32, 0, *mut i32, ()> for AssignmentI32String {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut i32) -> *mut i32 {
        AssignmentI32String::__emplace_i32(this, __args)
    }
}

#[cfg(feature = "testing")]
impl<_Args0: Copy, T: Copy, U: Copy> Emplace_6<_Args0, 1>
    for __assignment<__traits_3<T, _Args0>, __copy_constructor<__traits_3<T, _Args0>, __base_2<1, T, _Args0, U>>>
where
    VisitationBase: VisitAlt_3<
            T,
            _Args0,
            U,
            DestroyClosure<__traits_3<T, _Args0>>,
            *mut __dtor<__traits_3<T, _Args0>, __base_2<1, T, _Args0, U>>,
        >,
    U: Construct<1, *mut _Args0, _Args0>,
    AccessUnion: GetAlt_5<U, 1, _Args0, *mut U>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<__traits_3<T, _Args0>, __copy_constructor<__traits_3<T, _Args0>, __base_2<1, T, _Args0, U>>>::__emplace_1_2(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_8<*const monostate, *const monostate> for AssignmentMonostateRegexpDFAEdge {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *const monostate) -> *mut monostate {
        AssignmentMonostateRegexpDFAEdge::__emplace_monostate_monostate(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_8<*mut monostate, monostate> for AssignmentMonostateRegexpDFAEdge {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut monostate) -> *mut monostate {
        AssignmentMonostateRegexpDFAEdge::__emplace_monostate_monostate_move(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_9<monostate, 0> for AssignmentMonostateRegexpDFAEdge {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self) -> *mut monostate {
        AssignmentMonostateRegexpDFAEdge::__emplace_monostate___traits_0(this)
    }
}

impl<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Emplace_2<_Args0, 1, W>
    for __assignment<__traits_2<T, _Args0, U>, __copy_constructor<__traits_2<T, _Args0, U>, __base<1, T, _Args0, U, V>>>
where
    VisitationBase: VisitAlt_2<
            T,
            _Args0,
            U,
            V,
            DestroyClosure<__traits_2<T, _Args0, U>>,
            *mut __dtor<__traits_2<T, _Args0, U>, __base<1, T, _Args0, U, V>>,
        >,
    V: New<1, *mut _Args0, _Args0>,
    AccessUnion: GetAlt_13<V, 1, _Args0, *mut V, W>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<__traits_2<T, _Args0, U>, __copy_constructor<__traits_2<T, _Args0, U>, __base<1, T, _Args0, U, V>>>::__emplace_1_3::<W>(this, __args)
    }
}

impl<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Emplace_10<_Args0, 2, _Args0, W>
    for __assignment<__traits_2<T, U, _Args0>, __copy_constructor<__traits_2<T, U, _Args0>, __base<1, T, U, _Args0, V>>>
where
    VisitationBase: VisitAlt_2<
            T,
            U,
            _Args0,
            V,
            DestroyClosure<__traits_2<T, U, _Args0>>,
            *mut __dtor<__traits_2<T, U, _Args0>, __base<1, T, U, _Args0, V>>,
        >,
    V: New<2, *mut _Args0, _Args0>,
    AccessUnion: GetAlt_14<V, 2, _Args0, *mut V, W>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<__traits_2<T, U, _Args0>, __copy_constructor<__traits_2<T, U, _Args0>, __base<1, T, U, _Args0, V>>>::__emplace::<W>(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_9<VectorASTNodeAllocator, 2> for AssignmentMonostateRegexpDFAEdge {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self) -> *mut VectorASTNodeAllocator {
        AssignmentMonostateRegexpDFAEdge::__emplace_monostate___traits_2(this)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_4<usize, 1> for AssignmentMonostateUsize {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self) -> *mut usize {
        AssignmentMonostateUsize::__emplace_monostate___traits_1(this)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_4<f64, 2> for AssignmentMonostateUsize {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self) -> *mut f64 { AssignmentMonostateUsize::__emplace_monostate___traits_2(this) }
}

#[cfg(feature = "unittests")]
impl Emplace_4<basic_string<i8>, 3> for AssignmentMonostateUsize {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self) -> *mut basic_string<i8> {
        AssignmentMonostateUsize::__emplace_monostate___traits_3(this)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_4<VectorIRObject, 4> for AssignmentMonostateUsize {
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self) -> *mut VectorIRObject {
        AssignmentMonostateUsize::__emplace_monostate___traits_4(this)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_6<tuple_2<ListVariant, ElementOfImplCorpusType>, 0> for AssignmentList {
    #[inline(always)]
    unsafe fn __emplace(
        this: *mut Self,
        __args: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) -> *mut tuple_2<ListVariant, ElementOfImplCorpusType> {
        AssignmentList::__emplace_tuple(this, __args)
    }
}

pub trait AssignAlt<const IP: usize, _Tp, T, _Arg>: Sized {
    unsafe fn __assign_alt(this: *mut Self, __a: *mut __alt<IP, _Tp>, __arg: T);
}

#[cfg(feature = "fuzzers")]
impl AssignAlt<0, i32, *mut i32, *mut i32> for AssignmentI32String {
    #[inline(always)]
    unsafe fn __assign_alt(this: *mut Self, __a: *mut __alt<0, i32>, __arg: *mut i32) {
        AssignmentI32String::__assign_alt_2::<0, i32, *mut i32, ()>(this, __a, __arg)
    }
}

#[cfg(feature = "unittests")]
impl AssignAlt<2, ArrayType, *mut ArrayType, ArrayType> for AssignmentFunctionType {
    #[inline(always)]
    unsafe fn __assign_alt(this: *mut Self, __a: *mut __alt<2, ArrayType>, __arg: *mut ArrayType) {
        AssignmentFunctionType::__assign_alt_2::<2, ArrayType, ArrayType, *mut UnionStructType>(this, __a, __arg)
    }
}

#[cfg(feature = "fuzzers")]
impl AssignAlt<1, basic_string<i8>, *const i8, *const i8> for AssignmentI32String {
    #[inline(always)]
    unsafe fn __assign_alt(this: *mut Self, __a: *mut AltStringBasicString1, __arg: *const i8) {
        AssignmentI32String::__assign_alt_string(this, __a, __arg)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Arg: Copy> AssignAlt<0, monostate, T, _Arg> for AssignmentMonostateRegexpDFAEdge
where
    Self: Emplace_8<T, _Arg>,
{
    #[inline(always)]
    unsafe fn __assign_alt(this: *mut Self, __a: *mut __alt<0, monostate>, __arg: T) {
        AssignmentMonostateRegexpDFAEdge::__assign_alt_monostate::<T, _Arg>(this, __a, __arg)
    }
}

#[cfg(feature = "unittests")]
impl
    AssignAlt<1, VectorRegexpDFAEdgeAllocator, *const VectorRegexpDFAEdgeAllocator, *const VectorRegexpDFAEdgeAllocator>
    for AssignmentMonostateRegexpDFAEdge
{
    #[inline(always)]
    unsafe fn __assign_alt(
        this: *mut Self,
        __a: *mut __alt<1, VectorRegexpDFAEdgeAllocator>,
        __arg: *const VectorRegexpDFAEdgeAllocator,
    ) {
        AssignmentMonostateRegexpDFAEdge::__assign_alt_regexp_dfa_edge(this, __a, __arg)
    }
}

#[cfg(feature = "unittests")]
impl AssignAlt<1, VectorRegexpDFAEdgeAllocator, *mut VectorRegexpDFAEdgeAllocator, VectorRegexpDFAEdgeAllocator>
    for AssignmentMonostateRegexpDFAEdge
{
    #[inline(always)]
    unsafe fn __assign_alt(
        this: *mut Self,
        __a: *mut __alt<1, VectorRegexpDFAEdgeAllocator>,
        __arg: *mut VectorRegexpDFAEdgeAllocator,
    ) {
        AssignmentMonostateRegexpDFAEdge::__assign_alt::<1, VectorRegexpDFAEdgeAllocator, ()>(this, __a, __arg)
    }
}

#[cfg(feature = "unittests")]
impl AssignAlt<0, FunctionType, *mut FunctionType, FunctionType> for AssignmentFunctionType {
    #[inline(always)]
    unsafe fn __assign_alt(this: *mut Self, __a: *mut __alt<0, FunctionType>, __arg: *mut FunctionType) {
        AssignmentFunctionType::__assign_alt::<0, FunctionType, ()>(this, __a, __arg)
    }
}

#[cfg(feature = "unittests")]
impl AssignAlt<1, StructType, *mut StructType, StructType> for AssignmentFunctionType {
    #[inline(always)]
    unsafe fn __assign_alt(this: *mut Self, __a: *mut __alt<1, StructType>, __arg: *mut StructType) {
        AssignmentFunctionType::__assign_alt::<1, StructType, *mut UnionStructType>(this, __a, __arg)
    }
}

#[cfg(feature = "unittests")]
impl AssignAlt<2, VectorASTNodeAllocator, *const VectorASTNodeAllocator, *const VectorASTNodeAllocator>
    for AssignmentMonostateRegexpDFAEdge
{
    #[inline(always)]
    unsafe fn __assign_alt(
        this: *mut Self,
        __a: *mut __alt<2, VectorASTNodeAllocator>,
        __arg: *const VectorASTNodeAllocator,
    ) {
        AssignmentMonostateRegexpDFAEdge::__assign_alt_ast_node_ast_node_vector(this, __a, __arg)
    }
}

#[cfg(feature = "unittests")]
impl AssignAlt<2, VectorASTNodeAllocator, *mut VectorASTNodeAllocator, VectorASTNodeAllocator>
    for AssignmentMonostateRegexpDFAEdge
{
    #[inline(always)]
    unsafe fn __assign_alt(
        this: *mut Self,
        __a: *mut __alt<2, VectorASTNodeAllocator>,
        __arg: *mut VectorASTNodeAllocator,
    ) {
        AssignmentMonostateRegexpDFAEdge::__assign_alt_ast_node_ast_node_vector_move(this, __a, __arg)
    }
}

#[cfg(feature = "unittests")]
pub type AssignmentGenericAssignClosureFunctionType =
    AssignmentGenericAssignClosure<MoveAssignmentFunctionType, FunctionType, StructType, ArrayType, UnionFunctionType>;

#[cfg(feature = "unittests")]
pub type AssignmentGenericAssignClosureMonostateTraitsMoveAssignment = AssignmentGenericAssignClosure<
    MoveAssignmentMonostateRegexpDFAEdge,
    monostate,
    VectorRegexpDFAEdgeAllocator,
    VectorASTNodeAllocator,
>;

#[cfg(feature = "unittests")]
pub type AssignmentGenericAssignClosureMonostateTraitsCopyAssignment = AssignmentGenericAssignClosure<
    *const CopyAssignmentRegexpDFAEdge,
    monostate,
    VectorRegexpDFAEdgeAllocator,
    VectorASTNodeAllocator,
>;

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy>
    iterator::Call<*mut __alt<N, T>, *const __alt<N, T>, __alt<N, T>, *const __alt<N, T>, 0, 0, 0, 0>
    for AssignmentGenericAssignClosureMonostateTraitsCopyAssignment
where
    AssignmentMonostateRegexpDFAEdge: AssignAlt<N, T, *const T, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __this_alt: *mut __alt<N, T>, __that_alt: *const __alt<N, T>) {
        AssignmentGenericAssignClosureMonostateTraitsCopyAssignment::call_alt::<N, T>(this, __this_alt, __that_alt)
    }
}

impl<const N: usize, X: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    iterator::Call<*mut __alt<N, X>, *mut __alt<N, X>, __alt<N, X>, __alt<N, X>, 0, 0, 0, 0>
    for AssignmentGenericAssignClosure<
        __move_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
        T,
        U,
        V,
        W,
    >
where
    __assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>:
        AssignAlt<N, X, *mut X, X>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __this_alt: *mut __alt<N, X>, __that_alt: *mut __alt<N, X>) {
        AssignmentGenericAssignClosure::<
            __move_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
            T,
            U,
            V,
            W,
        >::call::<N, X>(this, __this_alt, __that_alt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveAssignmentTraits<_Traits, T> {
    pub base: __assignment<_Traits, CopyConstructorTriviallyAvailable<_Traits, T>>,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type MoveAssignmentI8 = MoveAssignmentTraits<__traits_3<i8, ElementOfImplCorpusType>, BaseI8>;

impl<_Traits: Copy, T: Copy> MoveAssignmentTraits<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_2<N, U, V>,
    {
        Self {
            base: __assignment::<_Traits, CopyConstructorTriviallyAvailable<_Traits, T>>::with_::<N, U, V>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveAssignmentElementOfImplCorpusTypeTraitsI32 =
    MoveAssignmentTraits<__traits_3<ElementOfImplCorpusType, i32>, BaseElementOfImplCorpusTypeI32>;

pub type MoveAssignmentElementOfImplCorpusTypeTraitsU32 =
    MoveAssignmentTraits<__traits_3<ElementOfImplCorpusType, u32>, BaseElementOfImplCorpusTypeU32>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentExitCodeT = MoveAssignmentTraits<__traits_3<ExitCodeT, SignalT>, BaseExitCodeT>;

impl MoveAssignmentTraits<TraitsTimeZone, BaseTimeZone> {
    #[inline]
    pub unsafe fn new_time_zone(p1: in_place_index_t<0>, p2: *mut Ok<TimeZone>) -> Self {
        Self { base: AssignmentTimeZone::with_time_zone(p1, p2), _of: std::marker::PhantomData }
    }
}

impl MoveAssignmentTraits<TraitsHistogramUpdate, BaseHistogramUpdate> {
    #[inline]
    pub unsafe fn new_histogram_update_stats_counter_update(
        p1: in_place_index_t<2>,
        p2: *mut StatsCounterUpdate,
    ) -> Self {
        Self {
            base: AssignmentHistogramUpdate::with_histogram_update_stats_counter_update(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_histogram_update_timed_histogram_update(
        p1: in_place_index_t<1>,
        p2: *mut TimedHistogramUpdate,
    ) -> Self {
        Self {
            base: AssignmentHistogramUpdate::with_histogram_update_timed_histogram_update(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveAssignmentZone = MoveAssignmentTraits<__traits_3<*mut Zone, *mut AccountingAllocator>, BaseZone>;

impl<T: Copy>
    MoveAssignmentTraits<
        __traits_2<OptionMatchWildcard<T>, T, *mut T>,
        __base<
            0,
            OptionMatchWildcard<T>,
            T,
            *mut T,
            UnionTriviallyAvailable_3<
                0,
                OptionMatchWildcard<T>,
                T,
                *mut T,
                UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_ptr_ref(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: __assignment::<
                __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                CopyConstructorTriviallyAvailable<
                    __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                    __base<
                        0,
                        OptionMatchWildcard<T>,
                        T,
                        *mut T,
                        UnionTriviallyAvailable_3<
                            0,
                            OptionMatchWildcard<T>,
                            T,
                            *mut T,
                            UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::with__in_place_index_t_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl MoveAssignmentTraits<TraitsValueMatchWildcard, BaseValueMatchWildcard> {
    #[inline]
    pub unsafe fn new_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<UntaggedUnionWord32>) -> Self {
        Self { base: AssignmentValueMatchWildcard::with_value_match_wildcard(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type MoveAssignmentFlag = MoveAssignmentTraits<__traits_3<Flag, Flag>, BaseFlag>;

pub type MoveAssignmentGenericKind = MoveAssignmentTraits<__traits_3<GenericKind, u32>, BaseGenericKind>;

#[cfg(feature = "testing")]
pub type MoveAssignmentWasmValuePrintSymbol =
    MoveAssignmentTraits<__traits_3<WasmValue, PrintSymbol>, BaseWasmValuePrintSymbol>;

impl<T: Copy>
    MoveAssignmentTraits<
        __traits_3<WasmValue, T>,
        __base_2<0, WasmValue, T, UnionTriviallyAvailable<0, WasmValue, T, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_wasm_value(p1: in_place_index_t<0>, p2: *mut WasmValue) -> Self {
        Self {
            base: __assignment::<
                __traits_3<WasmValue, T>,
                CopyConstructorTriviallyAvailable<
                    __traits_3<WasmValue, T>,
                    __base_2<0, WasmValue, T, UnionTriviallyAvailable<0, WasmValue, T, 1, 2>>,
                >,
            >::with__in_place_index_t_move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveAssignmentWasmValueMessageTemplate =
    MoveAssignmentTraits<__traits_3<WasmValue, MessageTemplate>, BaseWasmValueMessageTemplate>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentNumType = MoveAssignmentTraits<__traits_3<NumType, RefType>, BaseNumType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment<_Traits, T> {
    pub base: __assignment<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

#[cfg(feature = "unittests")]
pub type MoveAssignmentCopyableAnyCopyableAny = __move_assignment<
    TraitsCopyableAnyCopyableAny,
    __copy_constructor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
>;

impl<_Traits: Copy, T: Copy> __move_assignment<_Traits, T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_6<N, U, V>,
    {
        Self { base: __assignment::<_Traits, T>::with_::<N, U, V>(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_6,
    {
        __assignment::<_Traits, T>::destroy(this as *mut __assignment<_Traits, T>);
    }
}

#[cfg(feature = "unittests")]
pub type MoveAssignmentCopyableAnyCopyableAnyListTuple = __move_assignment<
    TraitsCopyableAnyCopyableAnyListTuple,
    __copy_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
>;

impl<_Traits: Copy, T: Copy> __move_assignment<_Traits, __copy_constructor<_Traits, T>> {
    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: U)
    where
        T: Construct_2<N, U, V>,
    {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::construct::<N, U, V>(
            this as *mut __assignment<_Traits, __copy_constructor<_Traits, T>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        T: New_9,
    {
        Self { base: __assignment::<_Traits, __copy_constructor<_Traits, T>>::new(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        __copy_constructor<_Traits, T>: ConstructCopy,
    {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_copy(
            this as *mut __assignment<_Traits, __copy_constructor<_Traits, T>>,
            p1 as *const __assignment<_Traits, __copy_constructor<_Traits, T>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __move_constructor<_Traits, T>: ConstructMove,
    {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_move(
            this as *mut __assignment<_Traits, __copy_constructor<_Traits, T>>,
            p1 as *mut __assignment<_Traits, __copy_constructor<_Traits, T>>,
        );
    }
}

pub type MoveAssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType = __move_assignment<
    TraitsElementOfImplCorpusType,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentElementOfImplCorpusTypeTraitsI8U8 = __move_assignment<
    TraitsElementOfImplCorpusTypeU8,
    __copy_constructor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentElementOfImplCorpusTypeTraitsI8U16 = __move_assignment<
    TraitsElementOfImplCorpusTypeU16,
    __copy_constructor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
>;

pub type MoveAssignmentI32Register = __move_assignment<
    TraitsI32Register,
    CopyConstructorTriviallyAvailable<TraitsI32Register, BaseI32TriviallyAvailable>,
>;

pub type MoveAssignmentI32String =
    __move_assignment<TraitsI32String, __copy_constructor<TraitsI32String, BaseI32Available>>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentMonostateRegexpDFAEdge = __move_assignment<
    TraitsMonostateRegexpDFAEdge,
    __copy_constructor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentMonostateUsize =
    __move_assignment<TraitsMonostateUsize, __copy_constructor<TraitsMonostateUsize, BaseMonostateUsize>>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentElementOfImplCorpusTypeTupleTraits = __move_assignment<
    TraitsElementOfImplCorpusTypeTuple,
    CopyConstructorTriviallyAvailable<TraitsElementOfImplCorpusTypeTuple, BaseElementOfImplCorpusTypeTuple>,
>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentElementOfImplCorpusTypeTupleVariantTupleListTupleTraits = __move_assignment<
    TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
    __copy_constructor<
        TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
        BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    >,
>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentList = __move_assignment<TraitsTuple, __copy_constructor<TraitsTuple, BaseTuple>>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentElementOfImplCorpusTypeTupleVariantTupleTraits = __move_assignment<
    TraitsElementOfImplCorpusTypeTupleVariantTuple,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusTypeTupleVariantTuple,
        BaseElementOfImplCorpusTypeTupleVariantTuple,
    >,
>;

pub type MoveAssignmentString = __move_assignment<TraitsString, __copy_constructor<TraitsString, BaseString>>;

pub type MoveAssignmentDuration = __move_assignment<TraitsDuration, CopyConstructorErr<UniquePtrDuration>>;

pub type MoveAssignmentInstant = __move_assignment<TraitsInstant, CopyConstructorErr<UniquePtrInstant>>;

pub type MoveAssignmentParsedDate = __move_assignment<TraitsParsedDate, CopyConstructorErr<UniquePtrParsedDate>>;

pub type MoveAssignmentParsedDateTime =
    __move_assignment<TraitsParsedDateTime, CopyConstructorErr<UniquePtrParsedDateTime>>;

pub type MoveAssignmentParsedZonedDateTime =
    __move_assignment<TraitsParsedZonedDateTime, CopyConstructorErr<UniquePtrParsedZonedDateTime>>;

pub type MoveAssignmentPlainDate = __move_assignment<TraitsPlainDate, CopyConstructorErr<UniquePtrPlainDate>>;

pub type MoveAssignmentPlainDateTime =
    __move_assignment<TraitsPlainDateTime, CopyConstructorErr<UniquePtrPlainDateTime>>;

pub type MoveAssignmentPlainMonthDay =
    __move_assignment<TraitsPlainMonthDay, CopyConstructorErr<UniquePtrPlainMonthDay>>;

pub type MoveAssignmentPlainTime = __move_assignment<TraitsPlainTime, CopyConstructorErr<UniquePtrPlainTime>>;

pub type MoveAssignmentPlainYearMonth =
    __move_assignment<TraitsPlainYearMonth, CopyConstructorErr<UniquePtrPlainYearMonth>>;

pub type MoveAssignmentZonedDateTime =
    __move_assignment<TraitsZonedDateTime, CopyConstructorErr<UniquePtrZonedDateTime>>;

pub type MoveAssignmentOwnedRelativeTo = __move_assignment<TraitsOwnedRelativeTo, CopyConstructorErr<OwnedRelativeTo>>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentFunctionType =
    __move_assignment<TraitsFunctionType, __copy_constructor<TraitsFunctionType, BaseFunctionType>>;

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __move_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>
{
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __that: *mut Self) -> *mut Self
    where
        VisitationBase: VisitAlt_2<
                T,
                U,
                V,
                W,
                DestroyClosure<__traits_2<T, U, V>>,
                *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            > + VisitAltAt_5<
                T,
                U,
                V,
                W,
                AssignmentGenericAssignClosure<Self, T, U, V, W>,
                *mut __assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
            >,
    {
        __assignment::<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>::__generic_assign(this as *mut __assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>, __that);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyAssignmentTriviallyAvailable<_Traits, T> {
    pub base: MoveAssignmentTraits<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type CopyAssignmentElementOfImplCorpusTypeI8 =
    CopyAssignmentTriviallyAvailable<__traits_3<i8, ElementOfImplCorpusType>, BaseI8>;

impl<_Traits: Copy, T: Copy> CopyAssignmentTriviallyAvailable<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_2<N, U, V>,
    {
        Self { base: MoveAssignmentTraits::<_Traits, T>::new::<N, U, V>(p1, p2), _of: std::marker::PhantomData }
    }
}

pub trait New_7<const N: usize, T, U>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, p2: T) -> Self;
}

pub type CopyAssignmentI32 =
    CopyAssignmentTriviallyAvailable<__traits_3<ElementOfImplCorpusType, i32>, BaseElementOfImplCorpusTypeI32>;

pub type CopyAssignmentU32ElementOfImplCorpusType =
    CopyAssignmentTriviallyAvailable<__traits_3<ElementOfImplCorpusType, u32>, BaseElementOfImplCorpusTypeU32>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentSignalT = CopyAssignmentTriviallyAvailable<__traits_3<ExitCodeT, SignalT>, BaseExitCodeT>;

impl CopyAssignmentTriviallyAvailable<TraitsTimeZone, BaseTimeZone> {
    #[inline]
    pub unsafe fn new_time_zone(p1: in_place_index_t<0>, p2: *mut Ok<TimeZone>) -> Self {
        Self {
            base: MoveAssignmentTraits::<TraitsTimeZone, BaseTimeZone>::new_time_zone(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl CopyAssignmentTriviallyAvailable<TraitsHistogramUpdate, BaseHistogramUpdate> {
    #[inline]
    pub unsafe fn new_histogram_update_stats_counter_update(
        p1: in_place_index_t<2>,
        p2: *mut StatsCounterUpdate,
    ) -> Self {
        Self { base: MoveAssignmentTraits::<TraitsHistogramUpdate, BaseHistogramUpdate>::new_histogram_update_stats_counter_update(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_histogram_update_timed_histogram_update(
        p1: in_place_index_t<1>,
        p2: *mut TimedHistogramUpdate,
    ) -> Self {
        Self { base: MoveAssignmentTraits::<TraitsHistogramUpdate, BaseHistogramUpdate>::new_histogram_update_timed_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CopyAssignmentAccountingAllocator =
    CopyAssignmentTriviallyAvailable<__traits_3<*mut Zone, *mut AccountingAllocator>, BaseZone>;

impl<T: Copy>
    CopyAssignmentTriviallyAvailable<
        __traits_2<OptionMatchWildcard<T>, T, *mut T>,
        __base<
            0,
            OptionMatchWildcard<T>,
            T,
            *mut T,
            UnionTriviallyAvailable_3<
                0,
                OptionMatchWildcard<T>,
                T,
                *mut T,
                UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_ptr_ref(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: MoveAssignmentTraits::<
                __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                __base<
                    0,
                    OptionMatchWildcard<T>,
                    T,
                    *mut T,
                    UnionTriviallyAvailable_3<
                        0,
                        OptionMatchWildcard<T>,
                        T,
                        *mut T,
                        UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                    >,
                >,
            >::new_in_place_index_t_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl CopyAssignmentTriviallyAvailable<TraitsValueMatchWildcard, BaseValueMatchWildcard> {
    #[inline]
    pub unsafe fn new_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<UntaggedUnionWord32>) -> Self {
        Self {
            base: MoveAssignmentTraits::<TraitsValueMatchWildcard, BaseValueMatchWildcard>::new_value_match_wildcard(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

pub type CopyAssignmentFlag = CopyAssignmentTriviallyAvailable<__traits_3<Flag, Flag>, BaseFlag>;

pub type CopyAssignmentU32GenericKind = CopyAssignmentTriviallyAvailable<__traits_3<GenericKind, u32>, BaseGenericKind>;

#[cfg(feature = "testing")]
pub type CopyAssignmentPrintSymbol =
    CopyAssignmentTriviallyAvailable<__traits_3<WasmValue, PrintSymbol>, BaseWasmValuePrintSymbol>;

impl<T: Copy>
    CopyAssignmentTriviallyAvailable<
        __traits_3<WasmValue, T>,
        __base_2<0, WasmValue, T, UnionTriviallyAvailable<0, WasmValue, T, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_wasm_value(p1: in_place_index_t<0>, p2: *mut WasmValue) -> Self {
        Self {
            base: MoveAssignmentTraits::<
                __traits_3<WasmValue, T>,
                __base_2<0, WasmValue, T, UnionTriviallyAvailable<0, WasmValue, T, 1, 2>>,
            >::new_in_place_index_t_wasm_value(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type CopyAssignmentMessageTemplate =
    CopyAssignmentTriviallyAvailable<__traits_3<WasmValue, MessageTemplate>, BaseWasmValueMessageTemplate>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentRefType = CopyAssignmentTriviallyAvailable<__traits_3<NumType, RefType>, BaseNumType>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> New_7<N, U, V>
    for CopyAssignmentTriviallyAvailable<_Traits, T>
where
    T: New_2<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self {
        CopyAssignmentTriviallyAvailable::<_Traits, T>::new::<N, U, V>(p1, p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment<_Traits, T> {
    pub base: __move_assignment<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

#[cfg(feature = "unittests")]
pub type CopyAssignmentCopyableAny = __copy_assignment<
    TraitsCopyableAnyCopyableAny,
    __copy_constructor<TraitsCopyableAnyCopyableAny, BaseCopyableAnyCopyableAny>,
>;

impl<_Traits: Copy, T: Copy> __copy_assignment<_Traits, T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_6<N, U, V>,
    {
        Self { base: __move_assignment::<_Traits, T>::with_::<N, U, V>(p1, p2), _of: std::marker::PhantomData }
    }
}

pub trait Destroy_7: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "unittests")]
pub type CopyAssignmentCopyableAnyListTuple = __copy_assignment<
    TraitsCopyableAnyCopyableAnyListTuple,
    __copy_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
>;

impl<_Traits: Copy, T: Copy> __copy_assignment<_Traits, __copy_constructor<_Traits, T>> {
    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: U)
    where
        T: Construct_2<N, U, V>,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::construct::<N, U, V>(
            this as *mut __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        T: New_9,
    {
        Self {
            base: __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::new(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        __copy_constructor<_Traits, T>: ConstructCopy,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_copy(
            this as *mut __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
            p1 as *const __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __move_constructor<_Traits, T>: ConstructMove,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_move(
            this as *mut __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
            p1 as *mut __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __dtor<_Traits, T>: Destroy_3,
        T: Destroy_2,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::destroy(
            this as *mut __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
        );
    }
}

pub type CopyAssignmentElementOfImplCorpusTypeElementOfImplCorpusType = __copy_assignment<
    TraitsElementOfImplCorpusType,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentI8U8 = __copy_assignment<
    TraitsElementOfImplCorpusTypeU8,
    __copy_constructor<TraitsElementOfImplCorpusTypeU8, BaseElementOfImplCorpusTypeI8U8>,
>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentI8U16 = __copy_assignment<
    TraitsElementOfImplCorpusTypeU16,
    __copy_constructor<TraitsElementOfImplCorpusTypeU16, BaseElementOfImplCorpusTypeI8U16>,
>;

pub type CopyAssignmentRegister = __copy_assignment<
    TraitsI32Register,
    CopyConstructorTriviallyAvailable<TraitsI32Register, BaseI32TriviallyAvailable>,
>;

pub type CopyAssignmentString =
    __copy_assignment<TraitsI32String, __copy_constructor<TraitsI32String, BaseI32Available>>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentRegexpDFAEdge = __copy_assignment<
    TraitsMonostateRegexpDFAEdge,
    __copy_constructor<TraitsMonostateRegexpDFAEdge, BaseMonostateRegexpDFAEdge>,
>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentUsize =
    __copy_assignment<TraitsMonostateUsize, __copy_constructor<TraitsMonostateUsize, BaseMonostateUsize>>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentElementOfImplCorpusTypeVariantTuple = __copy_assignment<
    TraitsElementOfImplCorpusTypeTuple,
    CopyConstructorTriviallyAvailable<TraitsElementOfImplCorpusTypeTuple, BaseElementOfImplCorpusTypeTuple>,
>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentTupleVariantTupleVariantTupleListTuple = __copy_assignment<
    TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
    __copy_constructor<
        TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple,
        BaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
    >,
>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentTupleListTupleVariantTupleListTuple =
    __copy_assignment<TraitsTuple, __copy_constructor<TraitsTuple, BaseTuple>>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentElementOfImplCorpusTypeTupleTuple = __copy_assignment<
    TraitsElementOfImplCorpusTypeTupleVariantTuple,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusTypeTupleVariantTuple,
        BaseElementOfImplCorpusTypeTupleVariantTuple,
    >,
>;

pub type CopyAssignmentTemporalError = __copy_assignment<TraitsString, __copy_constructor<TraitsString, BaseString>>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentStructType =
    __copy_assignment<TraitsFunctionType, __copy_constructor<TraitsFunctionType, BaseFunctionType>>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> New_7<N, U, V> for __copy_assignment<_Traits, T>
where
    T: New_6<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self { __copy_assignment::<_Traits, T>::with_::<N, U, V>(p1, p2) }
}

impl<_Traits: Copy, T: Copy> Destroy_7 for __copy_assignment<_Traits, __copy_constructor<_Traits, T>>
where
    __dtor<_Traits, T>: Destroy_3,
    T: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __copy_assignment::<_Traits, __copy_constructor<_Traits, T>>::destroy(this) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __copy_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>
{
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self
    where
        VisitationBase: VisitAlt_2<
                T,
                U,
                V,
                W,
                DestroyClosure<__traits_2<T, U, V>>,
                *mut __dtor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
            > + VisitAltAt_5<
                T,
                U,
                V,
                W,
                AssignmentGenericAssignClosure<
                    __move_assignment<
                        __traits_2<T, U, V>,
                        __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
                    >,
                    T,
                    U,
                    V,
                    W,
                >,
                *mut __assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>,
            >,
    {
        __move_assignment::<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>::assign_move(this as *mut __move_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>, p1 as *mut __move_assignment<__traits_2<T, U, V>, __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>>);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyAssignmentErr<T, U = TemporalError, V = UnionAvailable_4<0, Ok<T>, Err<U>, 1, 2>> {
    pub base: __move_assignment<__traits_3<Ok<T>, Err<U>>, CopyConstructorErr<T, U, V>>,
    pub _of: std::marker::PhantomData<(T, U)>,
}

impl<T: Copy, U: Copy, V: Copy> CopyAssignmentErr<T, U, V> {
    #[inline]
    pub unsafe fn new<const N: usize, W: Copy, X: Copy>(p1: in_place_index_t<N>, p2: W) -> Self
    where
        __base_2<1, Ok<T>, Err<U>, V>: New_2<N, W, X>,
    {
        Self {
            base: __move_assignment::<__traits_3<Ok<T>, Err<U>>, CopyConstructorErr<T, U, V>>::with_::<N, W, X>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt_3<
                Ok<T>,
                Err<U>,
                V,
                DestroyClosure<__traits_3<Ok<T>, Err<U>>>,
                *mut __dtor<__traits_3<Ok<T>, Err<U>>, __base_2<1, Ok<T>, Err<U>, V>>,
            >,
        V: Destroy,
    {
        __move_assignment::<__traits_3<Ok<T>, Err<U>>, CopyConstructorErr<T, U, V>>::destroy(
            this as *mut __move_assignment<__traits_3<Ok<T>, Err<U>>, CopyConstructorErr<T, U, V>>,
        );
    }
}

pub type CopyAssignmentMonostate = CopyAssignmentErr<UniquePtrProvider, monostate, UnionProvider>;

impl<const N: usize, W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> New_7<N, W, X> for CopyAssignmentErr<T, U, V>
where
    __base_2<1, Ok<T>, Err<U>, V>: New_2<N, W, X>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: W) -> Self { CopyAssignmentErr::<T, U, V>::new::<N, W, X>(p1, p2) }
}

impl<T: Copy, U: Copy, V: Copy> Destroy_7 for CopyAssignmentErr<T, U, V>
where
    VisitationBase: VisitAlt_3<
            Ok<T>,
            Err<U>,
            V,
            DestroyClosure<__traits_3<Ok<T>, Err<U>>>,
            *mut __dtor<__traits_3<Ok<T>, Err<U>>, __base_2<1, Ok<T>, Err<U>, V>>,
        >,
    V: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CopyAssignmentErr::<T, U, V>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl<_Types0, _Types1, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

pub type ImplI8 = __impl<i8, ElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeI8>;

impl<_Types0: Copy, _Types1: Copy, T: Copy> __impl<_Types0, _Types1, T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_7<N, U, V>,
    {
        Self { base: <T as New_7<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_7,
    {
        <T as Destroy_7>::destroy(this as *mut T);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_3<
    _Types0,
    _Types1,
    _Types2,
    _Types3,
    T = CopyAssignmentTriviallyAvailable<
        __traits<_Types0, _Types1, _Types2, _Types3>,
        __base_3<0, _Types0, _Types1, _Types2, _Types3, UnionValueMatchWildcard<_Types0, _Types3>>,
    >,
> {
    pub base: T,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2, _Types3)>,
}

#[cfg(feature = "unittests")]
pub type ImplCopyableAnyCopyableAny =
    __impl_3<CopyableAny, CopyableAny, CopyableAny, CopyableAny, CopyAssignmentCopyableAny>;

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    __impl_3<_Types0, _Types1, _Types2, _Types3, T>
{
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_7<N, U, V>,
    {
        Self { base: <T as New_7<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    __impl_3<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                T,
                DestroyClosure<__traits<_Types0, _Types1, _Types2, _Types3>>,
                *mut __dtor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        T: Destroy_5,
    {
        __copy_assignment::<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >::destroy(
            this as *mut __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        T: New_4,
        VisitationBase: VisitAlt<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                T,
                DestroyClosure<__traits<_Types0, _Types1, _Types2, _Types3>>,
                *mut __dtor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            > + VisitAltAt_3<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                T,
                CtorGenericConstructClosure<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    *const __copy_constructor<
                        __traits<_Types0, _Types1, _Types2, _Types3>,
                        __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                    >,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
    {
        __copy_assignment::<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >::construct_copy(
            this as *mut __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
            p1 as *const __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        T: New_4,
        VisitationBase: VisitAlt<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                T,
                DestroyClosure<__traits<_Types0, _Types1, _Types2, _Types3>>,
                *mut __dtor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            > + VisitAltAt<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                T,
                CtorGenericConstructClosure<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __move_constructor<
                        __traits<_Types0, _Types1, _Types2, _Types3>,
                        __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                    >,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
    {
        __copy_assignment::<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >::construct_move(
            this as *mut __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
            p1 as *mut __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_2<_Types0, _Types1, _Types2, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type ImplCopyableAnyCopyableAnyListTuple =
    __impl_2<CopyableAny, tuple<ListCopyableAny>, tuple<ListString>, CopyAssignmentCopyableAnyListTuple>;

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> __impl_2<_Types0, _Types1, _Types2, T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: New_7<N, U, V>,
    {
        Self { base: <T as New_7<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    __impl_2<
        _Types0,
        _Types1,
        _Types2,
        __copy_assignment<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: *mut U)
    where
        __base<1, _Types0, _Types1, _Types2, T>: Construct_2<N, *mut U, V>,
    {
        __copy_assignment::<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
        >::construct::<N, *mut U, V>(
            this as *mut __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt_2<
                _Types0,
                _Types1,
                _Types2,
                T,
                DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
                *mut __dtor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
        T: Destroy_4,
    {
        __copy_assignment::<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
        >::destroy(
            this as *mut __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        T: New_5,
        VisitationBase: VisitAlt_2<
                _Types0,
                _Types1,
                _Types2,
                T,
                DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
                *mut __dtor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            > + VisitAltAt_4<
                _Types0,
                _Types1,
                _Types2,
                T,
                CtorGenericConstructClosure<
                    __traits_2<_Types0, _Types1, _Types2>,
                    *const __copy_constructor<
                        __traits_2<_Types0, _Types1, _Types2>,
                        __base<1, _Types0, _Types1, _Types2, T>,
                    >,
                    __base<1, _Types0, _Types1, _Types2, T>,
                >,
            >,
    {
        __copy_assignment::<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
        >::construct_copy(
            this as *mut __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
            p1 as *const __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        T: New_5,
        VisitationBase: VisitAlt_2<
                _Types0,
                _Types1,
                _Types2,
                T,
                DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
                *mut __dtor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            > + VisitAltAt_2<
                _Types0,
                _Types1,
                _Types2,
                T,
                CtorGenericConstructClosure<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __move_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
                    __base<1, _Types0, _Types1, _Types2, T>,
                >,
            >,
    {
        __copy_assignment::<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
        >::construct_move(
            this as *mut __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
            p1 as *mut __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self
    where
        VisitationBase: VisitAlt_2<
                _Types0,
                _Types1,
                _Types2,
                T,
                DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
                *mut __dtor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            > + VisitAltAt_5<
                _Types0,
                _Types1,
                _Types2,
                T,
                AssignmentGenericAssignClosure<
                    __move_assignment<
                        __traits_2<_Types0, _Types1, _Types2>,
                        __copy_constructor<
                            __traits_2<_Types0, _Types1, _Types2>,
                            __base<1, _Types0, _Types1, _Types2, T>,
                        >,
                    >,
                    _Types0,
                    _Types1,
                    _Types2,
                    T,
                >,
                *mut __assignment<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
                >,
            >,
    {
        __copy_assignment::<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
        >::assign_move(
            this as *mut __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
            p1 as *mut __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
        );
        this
    }
}

pub type ImplElementOfImplCorpusTypeElementOfImplCorpusType = __impl_2<
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    CopyAssignmentElementOfImplCorpusTypeElementOfImplCorpusType,
>;

pub type ImplElementOfImplCorpusTypeI32 = __impl<ElementOfImplCorpusType, i32, CopyAssignmentI32>;

#[cfg(feature = "unittests")]
pub type ImplElementOfImplCorpusTypeI8U8 = __impl_3<
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorWasmType,
    CopyAssignmentI8U8,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __impl_3<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<T, allocator<T>>,
        __copy_assignment<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(
        this: *mut Self,
        p1: in_place_index_t<N>,
        p2: *mut list<tuple<U>, allocator<tuple<U>>>,
    ) where
        __base_3<
            1,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
        >: Construct_2<N, *mut list<tuple<U>, allocator<tuple<U>>>, list<tuple<U>, allocator<tuple<U>>>>,
    {
        __copy_assignment::<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >::construct::<N, *mut list<tuple<U>, allocator<tuple<U>>>, list<tuple<U>, allocator<tuple<U>>>>(
            this as *mut __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }
}

#[cfg(feature = "unittests")]
pub type ImplElementOfImplCorpusTypeI8U16 = __impl_3<
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorU16Allocator,
    CopyAssignmentI8U16,
>;

pub type ImplElementOfImplCorpusTypeU32 =
    __impl<ElementOfImplCorpusType, u32, CopyAssignmentU32ElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type ImplExitCodeT = __impl<ExitCodeT, SignalT, CopyAssignmentSignalT>;

pub type ImplI32Register = __impl<i32, pair<Register, ValueKind>, CopyAssignmentRegister>;

pub type ImplI32String = __impl<i32, basic_string<i8>, CopyAssignmentString>;

impl<_Types0: Copy, _Types1: Copy, T: Copy>
    __impl<
        _Types0,
        _Types1,
        __copy_assignment<
            __traits_3<_Types0, _Types1>,
            __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: U)
    where
        __base_2<1, _Types0, _Types1, T>: Construct_2<N, U, V>,
    {
        __copy_assignment::<
            __traits_3<_Types0, _Types1>,
            __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>,
        >::construct::<N, U, V>(
            this as *mut __copy_assignment<
                __traits_3<_Types0, _Types1>,
                __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>,
            >,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }
}

#[cfg(feature = "unittests")]
pub type ImplMonostateRegexpDFAEdge =
    __impl_2<monostate, VectorRegexpDFAEdgeAllocator, VectorASTNodeAllocator, CopyAssignmentRegexpDFAEdge>;

#[cfg(feature = "unittests")]
impl ImplMonostateUsize {
    #[inline]
    pub unsafe fn with_move<const N: usize, T: Copy>(p1: in_place_index_t<N>, p2: T) -> Self
    where
        BaseMonostateUsize: New_2<N, T, T>,
    {
        Self { base: CopyAssignmentUsize::with_::<N, T, T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy>(this: *mut Self, p1: in_place_index_t<3>, p2: T)
    where
        basic_string<i8>: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        CopyAssignmentUsize::construct::<3, T, U>(this as *mut CopyAssignmentUsize, p1, p2);
        // get in_place_index_t constructor & friends
    }
}

pub type ImplMonostateCompareOperationHint = __impl_2<
    monostate,
    CompareOperationHint,
    BinaryOperationHint,
    CopyAssignmentTriviallyAvailable<TraitsMonostateCompareOperationHint, BaseMonostateCompareOperationHint>,
>;

#[cfg(feature = "unittests")]
pub type ImplElementOfImplCorpusTypeTuple = __impl<
    tuple<usize>,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    CopyAssignmentElementOfImplCorpusTypeVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type ImplElementOfImplCorpusTypeTupleVariantTupleListTuple = __impl_2<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    CopyAssignmentTupleVariantTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type ImplTuple = __impl<
    tuple_2<ListVariant, ElementOfImplCorpusType>,
    tuple_2<ListVariant, ElementOfImplCorpusType>,
    CopyAssignmentTupleListTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type ImplElementOfImplCorpusTypeTupleVariantTuple = __impl<
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    tuple<tuple<usize>>,
    CopyAssignmentElementOfImplCorpusTypeTupleTuple,
>;

pub type ImplBool = __impl<Ok<bool>, Err<TemporalError>, CopyAssignmentTriviallyAvailable<TraitsBool, BaseBool>>;

pub type ImplF64 = __impl<Ok<f64>, Err<TemporalError>, CopyAssignmentTriviallyAvailable<TraitsF64, BaseF64>>;

pub type ImplIsize = __impl<Ok<isize>, Err<TemporalError>, CopyAssignmentTriviallyAvailable<TraitsIsize, BaseIsize>>;

pub type ImplI8Ok = __impl<Ok<i8>, Err<TemporalError>, CopyAssignmentTriviallyAvailable<TraitsI8, BaseI8Ok>>;

pub type ImplString = __impl<Ok<basic_string<i8>>, Err<TemporalError>, CopyAssignmentTemporalError>;

pub type ImplDuration = __impl<Ok<UniquePtrDuration>, Err<TemporalError>, CopyAssignmentErr<UniquePtrDuration>>;

pub type ImplInstant = __impl<Ok<UniquePtrInstant>, Err<TemporalError>, CopyAssignmentErr<UniquePtrInstant>>;

pub type ImplParsedDate = __impl<Ok<UniquePtrParsedDate>, Err<TemporalError>, CopyAssignmentErr<UniquePtrParsedDate>>;

pub type ImplParsedDateTime =
    __impl<Ok<UniquePtrParsedDateTime>, Err<TemporalError>, CopyAssignmentErr<UniquePtrParsedDateTime>>;

pub type ImplParsedZonedDateTime =
    __impl<Ok<UniquePtrParsedZonedDateTime>, Err<TemporalError>, CopyAssignmentErr<UniquePtrParsedZonedDateTime>>;

pub type ImplPlainDate = __impl<Ok<UniquePtrPlainDate>, Err<TemporalError>, CopyAssignmentErr<UniquePtrPlainDate>>;

pub type ImplPlainDateTime =
    __impl<Ok<UniquePtrPlainDateTime>, Err<TemporalError>, CopyAssignmentErr<UniquePtrPlainDateTime>>;

pub type ImplPlainMonthDay =
    __impl<Ok<UniquePtrPlainMonthDay>, Err<TemporalError>, CopyAssignmentErr<UniquePtrPlainMonthDay>>;

pub type ImplPlainTime = __impl<Ok<UniquePtrPlainTime>, Err<TemporalError>, CopyAssignmentErr<UniquePtrPlainTime>>;

pub type ImplPlainYearMonth =
    __impl<Ok<UniquePtrPlainYearMonth>, Err<TemporalError>, CopyAssignmentErr<UniquePtrPlainYearMonth>>;

pub type ImplProvider = __impl<Ok<UniquePtrProvider>, Err<monostate>, CopyAssignmentMonostate>;

pub type ImplZonedDateTime =
    __impl<Ok<UniquePtrZonedDateTime>, Err<TemporalError>, CopyAssignmentErr<UniquePtrZonedDateTime>>;

pub type ImplOwnedRelativeTo = __impl<Ok<OwnedRelativeTo>, Err<TemporalError>, CopyAssignmentErr<OwnedRelativeTo>>;

pub type ImplTimeZone =
    __impl<Ok<TimeZone>, Err<TemporalError>, CopyAssignmentTriviallyAvailable<TraitsTimeZone, BaseTimeZone>>;

impl ImplTimeZone {
    #[inline]
    pub unsafe fn with_temporal_error(p1: in_place_index_t<0>, p2: *mut Ok<TimeZone>) -> Self {
        Self {
            base: CopyAssignmentTriviallyAvailable::<TraitsTimeZone, BaseTimeZone>::new_time_zone(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type ImplWasmModuleObject = __impl<
    Local<WasmModuleObject>,
    Local<Value>,
    CopyAssignmentTriviallyAvailable<TraitsWasmModuleObject, BaseWasmModuleObject>,
>;

pub type ImplHistogramUpdate = __impl_2<
    HistogramUpdate,
    TimedHistogramUpdate,
    StatsCounterUpdate,
    CopyAssignmentTriviallyAvailable<TraitsHistogramUpdate, BaseHistogramUpdate>,
>;

impl ImplHistogramUpdate {
    #[inline]
    pub unsafe fn with_timed_histogram_update_stats_counter_update(
        p1: in_place_index_t<2>,
        p2: *mut StatsCounterUpdate,
    ) -> Self {
        Self { base: CopyAssignmentTriviallyAvailable::<TraitsHistogramUpdate, BaseHistogramUpdate>::new_histogram_update_stats_counter_update(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_timed_histogram_update_timed_histogram_update(
        p1: in_place_index_t<1>,
        p2: *mut TimedHistogramUpdate,
    ) -> Self {
        Self { base: CopyAssignmentTriviallyAvailable::<TraitsHistogramUpdate, BaseHistogramUpdate>::new_histogram_update_timed_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type ImplPageIterator = __impl<
    PageIteratorImpl<NormalPage, *mut NormalPage>,
    PageIteratorImpl<LargePage, *mut LargePage>,
    CopyAssignmentTriviallyAvailable<TraitsPageIterator, BasePageIterator>,
>;

pub type ImplZone = __impl<*mut Zone, *mut AccountingAllocator, CopyAssignmentAccountingAllocator>;

pub type ImplOptionMatchWildcardChangeOpAssumption = __impl_2<
    OptionMatchWildcard<ChangeOpAssumption>,
    ChangeOpAssumption,
    *mut ChangeOpAssumption,
    CopyAssignmentTriviallyAvailable<
        TraitsOptionMatchWildcardChangeOpAssumption,
        BaseOptionMatchWildcardChangeOpAssumption,
    >,
>;

pub type ImplOptionMatchWildcardChangeOpKind = __impl_2<
    OptionMatchWildcard<ChangeOpKind>,
    ChangeOpKind,
    *mut ChangeOpKind,
    CopyAssignmentTriviallyAvailable<TraitsOptionMatchWildcardChangeOpKind, BaseOptionMatchWildcardChangeOpKind>,
>;

pub type ImplOptionMatchWildcardRegisterRepresentation = __impl_2<
    OptionMatchWildcard<RegisterRepresentation>,
    RegisterRepresentation,
    *mut RegisterRepresentation,
    CopyAssignmentTriviallyAvailable<
        TraitsOptionMatchWildcardRegisterRepresentation,
        BaseOptionMatchWildcardRegisterRepresentation,
    >,
>;

pub type ImplOptionMatchWildcardWordBinopOpKind = __impl_2<
    OptionMatchWildcard<WordBinopOpKind>,
    WordBinopOpKind,
    *mut WordBinopOpKind,
    CopyAssignmentTriviallyAvailable<TraitsOptionMatchWildcardWordBinopOpKind, BaseOptionMatchWildcardWordBinopOpKind>,
>;

impl<_Types1: Copy>
    __impl_2<
        OptionMatchWildcard<_Types1>,
        _Types1,
        *mut _Types1,
        CopyAssignmentTriviallyAvailable<
            __traits_2<OptionMatchWildcard<_Types1>, _Types1, *mut _Types1>,
            __base<
                0,
                OptionMatchWildcard<_Types1>,
                _Types1,
                *mut _Types1,
                UnionTriviallyAvailable_3<
                    0,
                    OptionMatchWildcard<_Types1>,
                    _Types1,
                    *mut _Types1,
                    UnionTriviallyAvailable_2<1, _Types1, *mut _Types1, 2, 3>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn with__ptr_ref(p1: in_place_index_t<2>, p2: *mut _Types1) -> Self {
        Self {
            base: CopyAssignmentTriviallyAvailable::<
                __traits_2<OptionMatchWildcard<_Types1>, _Types1, *mut _Types1>,
                __base<
                    0,
                    OptionMatchWildcard<_Types1>,
                    _Types1,
                    *mut _Types1,
                    UnionTriviallyAvailable_3<
                        0,
                        OptionMatchWildcard<_Types1>,
                        _Types1,
                        *mut _Types1,
                        UnionTriviallyAvailable_2<1, _Types1, *mut _Types1, 2, 3>,
                    >,
                >,
            >::new_in_place_index_t_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type ImplOptionMatchWildcardWordRepresentation = __impl_2<
    OptionMatchWildcard<WordRepresentation>,
    WordRepresentation,
    *mut WordRepresentation,
    CopyAssignmentTriviallyAvailable<
        TraitsOptionMatchWildcardWordRepresentation,
        BaseOptionMatchWildcardWordRepresentation,
    >,
>;

pub type ImplValueMatchWildcardF32 = __impl_3<ValueMatchWildcard<FloatWithBits<32>>, OpIndex, *mut OpIndex, f32>;

pub type ImplValueMatchWildcard = __impl_2<
    ValueMatchWildcardWord,
    OpIndex,
    *mut OpIndex,
    CopyAssignmentTriviallyAvailable<TraitsValueMatchWildcard, BaseValueMatchWildcard>,
>;

impl ImplValueMatchWildcard {
    #[inline]
    pub unsafe fn with_op_index(p1: in_place_index_t<2>, p2: *mut V<UntaggedUnionWord32>) -> Self {
        Self { base: CopyAssignmentTriviallyAvailable::<TraitsValueMatchWildcard, BaseValueMatchWildcard>::new_value_match_wildcard(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type ImplValueMatchWildcardU32 = __impl_3<ValueMatchWildcard<WordWithBits<32>>, OpIndex, *mut OpIndex, u32>;

pub type ImplValueMatchWildcardUsize = __impl_3<ValueMatchWildcard<WordWithBits<64>>, OpIndex, *mut OpIndex, usize>;

pub type ImplFlag = __impl<Flag, Flag, CopyAssignmentFlag>;

pub type ImplGenericKind = __impl<GenericKind, u32, CopyAssignmentU32GenericKind>;

#[cfg(feature = "testing")]
pub type ImplWasmValuePrintSymbol = __impl<WasmValue, PrintSymbol, CopyAssignmentPrintSymbol>;

impl<_Types1: Copy>
    __impl<
        WasmValue,
        _Types1,
        CopyAssignmentTriviallyAvailable<
            __traits_3<WasmValue, _Types1>,
            __base_2<0, WasmValue, _Types1, UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn with_wasm_value(p1: in_place_index_t<0>, p2: *mut WasmValue) -> Self {
        Self {
            base: CopyAssignmentTriviallyAvailable::<
                __traits_3<WasmValue, _Types1>,
                __base_2<0, WasmValue, _Types1, UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>>,
            >::new_in_place_index_t_wasm_value(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type ImplWasmValueMessageTemplate = __impl<WasmValue, MessageTemplate, CopyAssignmentMessageTemplate>;

#[cfg(feature = "unittests")]
pub type ImplFunctionType = __impl_2<FunctionType, StructType, ArrayType, CopyAssignmentStructType>;

#[cfg(feature = "unittests")]
pub type ImplNumType = __impl<NumType, RefType, CopyAssignmentRefType>;

impl ImplI32String {
    #[inline]
    pub unsafe fn __assign_2<_Arg: Copy, const IP: usize, T: Copy>(this: *mut Self, __arg: _Arg)
    where
        AssignmentI32String: AssignAlt<IP, T, _Arg, _Arg>,
        AccessBase: GetAlt<i32, basic_string<i8>, CopyAssignmentString, IP, T, *mut Self, (), 0>,
    {
        <AssignmentI32String as AssignAlt<IP, T, _Arg, _Arg>>::__assign_alt(
            &raw mut (*this).base.base.base,
            <AccessBase as GetAlt<i32, basic_string<i8>, CopyAssignmentString, IP, T, *mut Self, (), 0>>::__get_alt(
                this,
            ),
            __arg,
        );
    }
}

impl<_Types0: Copy, _Types1: Copy>
    __impl<
        _Types0,
        _Types1,
        CopyAssignmentTriviallyAvailable<
            __traits_3<_Types0, _Types1>,
            __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __assign<T: Copy, const IP: usize, _Arg: Copy>(this: *mut Self, __arg: *mut T)
    where
        __assignment<
            __traits_3<_Types0, _Types1>,
            CopyConstructorTriviallyAvailable<
                __traits_3<_Types0, _Types1>,
                __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
            >,
        >: Emplace_3<T, IP, _Arg>,
        AccessBase: GetAlt<
                _Types0,
                _Types1,
                CopyAssignmentTriviallyAvailable<
                    __traits_3<_Types0, _Types1>,
                    __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
                >,
                IP,
                T,
                *mut Self,
                (),
                0,
            >,
    {
        __assignment::<
            __traits_3<_Types0, _Types1>,
            CopyConstructorTriviallyAvailable<
                __traits_3<_Types0, _Types1>,
                __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
            >,
        >::__assign_alt_3::<IP, T, _Arg>(
            &raw mut (*this).base.base.base,
            <AccessBase as GetAlt<
                _Types0,
                _Types1,
                CopyAssignmentTriviallyAvailable<
                    __traits_3<_Types0, _Types1>,
                    __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
                >,
                IP,
                T,
                *mut Self,
                (),
                0,
            >>::__get_alt(this),
            __arg,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_2<_Types0, _Types1, T = UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>> {
    pub __impl: __impl<
        _Types0,
        _Types1,
        CopyAssignmentTriviallyAvailable<__traits_3<_Types0, _Types1>, __base_2<0, _Types0, _Types1, T>>,
    >,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

pub type VariantElementOfImplCorpusTypeI8 = variant_2<i8, ElementOfImplCorpusType, UnionI8>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_3<
    _Types0,
    _Types1,
    _Types2,
    _Types3,
    T = CopyAssignmentTriviallyAvailable<
        __traits<_Types0, _Types1, _Types2, _Types3>,
        __base_3<0, _Types0, _Types1, _Types2, _Types3, UnionValueMatchWildcard<_Types0, _Types3>>,
    >,
> {
    pub __impl: __impl_3<_Types0, _Types1, _Types2, _Types3, T>,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2, _Types3)>,
}

#[cfg(feature = "unittests")]
pub type VariantCopyableAny = variant_3<CopyableAny, CopyableAny, CopyableAny, CopyableAny, CopyAssignmentCopyableAny>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant<_Types0, _Types1, _Types2, T> {
    pub __impl: __impl_2<_Types0, _Types1, _Types2, T>,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type VariantCopyableAnyListTuple =
    variant<CopyableAny, tuple<ListCopyableAny>, tuple<ListString>, CopyAssignmentCopyableAnyListTuple>;

pub type VariantElementOfImplCorpusTypeElementOfImplCorpusType = variant<
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    CopyAssignmentElementOfImplCorpusTypeElementOfImplCorpusType,
>;

pub type VariantI32 = variant_2<ElementOfImplCorpusType, i32, UnionElementOfImplCorpusTypeI32>;

#[cfg(feature = "unittests")]
pub type VariantI8U8 = variant_3<
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorWasmType,
    CopyAssignmentI8U8,
>;

#[cfg(feature = "unittests")]
pub type VariantI8U16 = variant_3<
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorU16Allocator,
    CopyAssignmentI8U16,
>;

pub type VariantU32ElementOfImplCorpusType = variant_2<ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32>;

#[cfg(feature = "unittests")]
pub type VariantSignalT = variant_2<ExitCodeT, SignalT, UnionExitCodeT>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_4<
    _Types0,
    _Types1,
    T = __copy_constructor<
        __traits_3<_Types0, _Types1>,
        __base_2<1, _Types0, _Types1, UnionAvailable_4<0, _Types0, _Types1, 1, 2>>,
    >,
> {
    pub __impl: __impl<_Types0, _Types1, __copy_assignment<__traits_3<_Types0, _Types1>, T>>,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

pub type VariantRegister = variant_4<
    i32,
    pair<Register, ValueKind>,
    CopyConstructorTriviallyAvailable<TraitsI32Register, BaseI32TriviallyAvailable>,
>;

pub type VariantString = variant_4<i32, basic_string<i8>, __copy_constructor<TraitsI32String, BaseI32Available>>;

#[cfg(feature = "unittests")]
pub type VariantRegexpDFAEdge =
    variant<monostate, VectorRegexpDFAEdgeAllocator, VectorASTNodeAllocator, CopyAssignmentRegexpDFAEdge>;

pub type VariantCompareOperationHint = variant<
    monostate,
    CompareOperationHint,
    BinaryOperationHint,
    CopyAssignmentTriviallyAvailable<TraitsMonostateCompareOperationHint, BaseMonostateCompareOperationHint>,
>;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_5<_Types0, _Types1, _Types2, T = UnionElementOfImplCorpusTypeTupleVariantTupleListTuple> {
    pub _empty: [u8; 8],
    pub __impl: __impl_2<
        _Types0,
        _Types1,
        _Types2,
        __copy_assignment<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
        >,
    >,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type VariantTupleVariantTupleVariantTupleListTuple = variant_5<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type VariantTupleListTupleVariantTupleListTuple = variant_4<
    tuple_2<ListVariant, ElementOfImplCorpusType>,
    tuple_2<ListVariant, ElementOfImplCorpusType>,
    __copy_constructor<TraitsTuple, BaseTuple>,
>;

pub type VariantTemporalErrorBool = variant_2<Ok<bool>, Err<TemporalError>, UnionBool>;

pub type VariantTemporalErrorF64 = variant_2<Ok<f64>, Err<TemporalError>, UnionOk<Ok<f64>>>;

pub type VariantTemporalErrorIsize = variant_2<Ok<isize>, Err<TemporalError>, UnionOk<Ok<isize>>>;

pub type VariantTemporalErrorI8 = variant_2<Ok<i8>, Err<TemporalError>, UnionI8Ok>;

pub type VariantTemporalErrorString = variant_4<Ok<basic_string<i8>>, Err<TemporalError>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantErr<T, U = TemporalError, V = UnionAvailable_4<0, Ok<T>, Err<U>, 1, 2>> {
    pub __impl: __impl<Ok<T>, Err<U>, CopyAssignmentErr<T, U, V>>,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type VariantMonostate = VariantErr<UniquePtrProvider, monostate, UnionProvider>;

pub type VariantTemporalErrorTimeZone = variant_2<Ok<TimeZone>, Err<TemporalError>, UnionTimeZone>;

pub type VariantValue = variant_2<Local<WasmModuleObject>, Local<Value>>;

pub type VariantTimedHistogramUpdate = variant<
    HistogramUpdate,
    TimedHistogramUpdate,
    StatsCounterUpdate,
    CopyAssignmentTriviallyAvailable<TraitsHistogramUpdate, BaseHistogramUpdate>,
>;

pub type VariantLargePageIterator =
    variant_2<PageIteratorImpl<NormalPage, *mut NormalPage>, PageIteratorImpl<LargePage, *mut LargePage>>;

pub type VariantChangeOpAssumption = variant<
    OptionMatchWildcard<ChangeOpAssumption>,
    ChangeOpAssumption,
    *mut ChangeOpAssumption,
    CopyAssignmentTriviallyAvailable<
        TraitsOptionMatchWildcardChangeOpAssumption,
        BaseOptionMatchWildcardChangeOpAssumption,
    >,
>;

pub type VariantChangeOpKind = variant<
    OptionMatchWildcard<ChangeOpKind>,
    ChangeOpKind,
    *mut ChangeOpKind,
    CopyAssignmentTriviallyAvailable<TraitsOptionMatchWildcardChangeOpKind, BaseOptionMatchWildcardChangeOpKind>,
>;

pub type VariantRegisterRepresentation = variant<
    OptionMatchWildcard<RegisterRepresentation>,
    RegisterRepresentation,
    *mut RegisterRepresentation,
    CopyAssignmentTriviallyAvailable<
        TraitsOptionMatchWildcardRegisterRepresentation,
        BaseOptionMatchWildcardRegisterRepresentation,
    >,
>;

pub type VariantWordBinopOpKind = variant<
    OptionMatchWildcard<WordBinopOpKind>,
    WordBinopOpKind,
    *mut WordBinopOpKind,
    CopyAssignmentTriviallyAvailable<TraitsOptionMatchWildcardWordBinopOpKind, BaseOptionMatchWildcardWordBinopOpKind>,
>;

pub type VariantWordRepresentation = variant<
    OptionMatchWildcard<WordRepresentation>,
    WordRepresentation,
    *mut WordRepresentation,
    CopyAssignmentTriviallyAvailable<
        TraitsOptionMatchWildcardWordRepresentation,
        BaseOptionMatchWildcardWordRepresentation,
    >,
>;

pub type VariantOpIndexF32 = variant_3<ValueMatchWildcard<FloatWithBits<32>>, OpIndex, *mut OpIndex, f32>;

pub type VariantOpIndex = variant<
    ValueMatchWildcardWord,
    OpIndex,
    *mut OpIndex,
    CopyAssignmentTriviallyAvailable<TraitsValueMatchWildcard, BaseValueMatchWildcard>,
>;

pub type VariantOpIndexU32 = variant_3<ValueMatchWildcard<WordWithBits<32>>, OpIndex, *mut OpIndex, u32>;

pub type VariantOpIndexUsize = variant_3<ValueMatchWildcard<WordWithBits<64>>, OpIndex, *mut OpIndex, usize>;

pub type VariantFlag = variant_2<Flag, Flag, UnionFlag>;

pub type VariantU32GenericKind = variant_2<GenericKind, u32, UnionGenericKind>;

#[cfg(feature = "testing")]
pub type VariantPrintSymbol = variant_2<WasmValue, PrintSymbol, UnionWasmValuePrintSymbol>;

#[cfg(feature = "unittests")]
pub type VariantStructType = variant_5<FunctionType, StructType, ArrayType, UnionFunctionType>;

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    variant_3<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        T: New_4,
        VisitationBase: VisitAlt<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                T,
                DestroyClosure<__traits<_Types0, _Types1, _Types2, _Types3>>,
                *mut __dtor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            > + VisitAltAt_3<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                T,
                CtorGenericConstructClosure<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    *const __copy_constructor<
                        __traits<_Types0, _Types1, _Types2, _Types3>,
                        __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                    >,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
    {
        __impl_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::construct_copy(&raw mut (*this).__impl, &raw const (*p1).__impl);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        T: New_4,
        VisitationBase: VisitAlt<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                T,
                DestroyClosure<__traits<_Types0, _Types1, _Types2, _Types3>>,
                *mut __dtor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            > + VisitAltAt<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                T,
                CtorGenericConstructClosure<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __move_constructor<
                        __traits<_Types0, _Types1, _Types2, _Types3>,
                        __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                    >,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
    {
        __impl_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::construct_move(&raw mut (*this).__impl, &raw mut (*p1).__impl);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t<U: Copy>(p1: in_place_index_t<0>, __args: U) -> Self
    where
        T: v8_persistent_handle::New<in_place_index_t<0>, U, _Types0>,
    {
        Self {
            __impl: __impl_3::<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                __copy_assignment<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __copy_constructor<
                        __traits<_Types0, _Types1, _Types2, _Types3>,
                        __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                    >,
                >,
            >::new::<0, U, _Types0>(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t<3>, __args: *mut _Types3) -> Self
    where
        T: New<3, *mut _Types3, _Types3>,
    {
        Self {
            __impl: __impl_3::<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                __copy_assignment<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __copy_constructor<
                        __traits<_Types0, _Types1, _Types2, _Types3>,
                        __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                    >,
                >,
            >::new::<3, *mut _Types3, _Types3>(IN_PLACE_INDEX_3, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<
                _Types0,
                _Types1,
                _Types2,
                _Types3,
                T,
                DestroyClosure<__traits<_Types0, _Types1, _Types2, _Types3>>,
                *mut __dtor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        T: Destroy_5,
    {
        __impl_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::destroy(&raw mut (*this).__impl);
    }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy, const IP: usize, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *mut _Args0,
    ) -> *mut _Args0
    where
        __assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >: Emplace<_Args0, IP, U, V>,
    {
        <__assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        > as Emplace<_Args0, IP, U, V>>::__emplace(&raw mut (*this).__impl.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_3::<1, _Types0, _Types1, _Types2, _Types3, T>::valueless_by_exception(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_3::<1, _Types0, _Types1, _Types2, _Types3, T>::index(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy>
    variant<
        _Types0,
        _Types1,
        _Types2,
        __copy_assignment<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<
                __traits_2<_Types0, _Types1, _Types2>,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        VisitationBase: VisitAlt_2<
                _Types0,
                _Types1,
                _Types2,
                UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
                *mut __dtor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            > + VisitAltAt_4<
                _Types0,
                _Types1,
                _Types2,
                UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                CtorGenericConstructClosure<
                    __traits_2<_Types0, _Types1, _Types2>,
                    *const __copy_constructor<
                        __traits_2<_Types0, _Types1, _Types2>,
                        __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                    >,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
    {
        __impl_2::<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
        >::construct_copy(&raw mut (*this).__impl, &raw const (*p1).__impl);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        VisitationBase: VisitAlt_2<
                _Types0,
                _Types1,
                _Types2,
                UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
                *mut __dtor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            > + VisitAltAt_2<
                _Types0,
                _Types1,
                _Types2,
                UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                CtorGenericConstructClosure<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __move_constructor<
                        __traits_2<_Types0, _Types1, _Types2>,
                        __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                    >,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
    {
        __impl_2::<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
        >::construct_move(&raw mut (*this).__impl, &raw mut (*p1).__impl);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt_2<
                _Types0,
                _Types1,
                _Types2,
                UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
                *mut __dtor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
    {
        __impl_2::<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
        >::destroy(&raw mut (*this).__impl);
    }

    #[inline]
    pub unsafe fn valueless_by_exception_2(this: *const Self) -> bool {
        __base::<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index_2(this: *const Self) -> usize {
        __base::<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>::index(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }
}

#[cfg(feature = "unittests")]
impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> variant_5<_Types0, _Types1, _Types2, T> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        T: New_5,
        VisitationBase: VisitAlt_2<
                _Types0,
                _Types1,
                _Types2,
                T,
                DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
                *mut __dtor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            > + VisitAltAt_2<
                _Types0,
                _Types1,
                _Types2,
                T,
                CtorGenericConstructClosure<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __move_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
                    __base<1, _Types0, _Types1, _Types2, T>,
                >,
            >,
    {
        __impl_2::<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
        >::construct_move(&raw mut (*this).__impl, &raw mut (*p1).__impl);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<2>, __args: *mut _Types2) -> Self
    where
        T: New<2, *mut _Types2, _Types2>,
    {
        Self {
            _empty: [0; 8],
            __impl: __impl_2::<
                _Types0,
                _Types1,
                _Types2,
                __copy_assignment<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
                >,
            >::with_::<2, *mut _Types2, _Types2>(IN_PLACE_INDEX_2, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt_2<
                _Types0,
                _Types1,
                _Types2,
                T,
                DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
                *mut __dtor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
        T: Destroy_4,
    {
        __impl_2::<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
            >,
        >::destroy(&raw mut (*this).__impl);
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base::<1, _Types0, _Types1, _Types2, T>::valueless_by_exception(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base::<1, _Types0, _Types1, _Types2, T>::index(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> variant_2<_Types0, _Types1, T> {
    #[inline]
    pub unsafe fn new_2<_Arg: Copy>(__arg: _Types0) -> Self
    where
        T: v8_persistent_handle::New<in_place_index_t<0>, _Types0, _Arg>,
    {
        Self {
            __impl: __impl::<
                _Types0,
                _Types1,
                CopyAssignmentTriviallyAvailable<__traits_3<_Types0, _Types1>, __base_2<0, _Types0, _Types1, T>>,
            >::with_::<0, _Types0, _Arg>(IN_PLACE_INDEX_0, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<0>, __args: _Types0) -> Self
    where
        T: v8_persistent_handle::New<in_place_index_t<0>, _Types0, _Types0>,
    {
        Self {
            __impl: __impl::<
                _Types0,
                _Types1,
                CopyAssignmentTriviallyAvailable<__traits_3<_Types0, _Types1>, __base_2<0, _Types0, _Types1, T>>,
            >::with_::<0, _Types0, _Types0>(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy, const IP: usize>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        __assignment<
            __traits_3<_Types0, _Types1>,
            CopyConstructorTriviallyAvailable<__traits_3<_Types0, _Types1>, __base_2<0, _Types0, _Types1, T>>,
        >: Emplace_3<_Args0, IP, _Args0>,
    {
        <__assignment<
            __traits_3<_Types0, _Types1>,
            CopyConstructorTriviallyAvailable<__traits_3<_Types0, _Types1>, __base_2<0, _Types0, _Types1, T>>,
        > as Emplace_3<_Args0, IP, _Args0>>::__emplace(&raw mut (*this).__impl.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl.base.base.base.base.base.base.base.base.valueless_by_exception_2()
    }

    #[inline]
    pub unsafe fn valueless_by_exception_2(this: *const Self) -> bool {
        __base_2::<0, _Types0, _Types1, T>::valueless_by_exception(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl.base.base.base.base.base.base.base.base.index_2() }

    #[inline]
    pub unsafe fn index_2(this: *const Self) -> usize {
        __base_2::<0, _Types0, _Types1, T>::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl<_Types0: Copy, _Types1: Copy> variant_2<_Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>> {
    #[inline]
    pub unsafe fn new(__arg: _Types1) -> Self {
        Self {
            __impl: __impl::<
                _Types0,
                _Types1,
                CopyAssignmentTriviallyAvailable<
                    __traits_3<_Types0, _Types1>,
                    __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
                >,
            >::with_::<1, _Types1, _Types1>(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        Self {
            __impl: __impl::<
                _Types0,
                _Types1,
                CopyAssignmentTriviallyAvailable<
                    __traits_3<_Types0, _Types1>,
                    __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
                >,
            >::with_::<1, _Types1, _Types1>(IN_PLACE_INDEX_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign<_Tp: Copy, const IP: usize, _Arg: Copy>(this: *mut Self, __arg: *mut _Tp) -> *mut Self
    where
        __assignment<
            __traits_3<_Types0, _Types1>,
            CopyConstructorTriviallyAvailable<
                __traits_3<_Types0, _Types1>,
                __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
            >,
        >: Emplace_3<_Tp, IP, _Arg>,
        AccessBase: GetAlt<
                _Types0,
                _Types1,
                CopyAssignmentTriviallyAvailable<
                    __traits_3<_Types0, _Types1>,
                    __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
                >,
                IP,
                _Tp,
                *mut __impl<
                    _Types0,
                    _Types1,
                    CopyAssignmentTriviallyAvailable<
                        __traits_3<_Types0, _Types1>,
                        __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
                    >,
                >,
                (),
                0,
            >,
    {
        __impl::<
            _Types0,
            _Types1,
            CopyAssignmentTriviallyAvailable<
                __traits_3<_Types0, _Types1>,
                __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
            >,
        >::__assign::<_Tp, IP, _Arg>(&raw mut (*this).__impl, __arg);
        this
    }
}

impl<_Types1: Copy, T: Copy> variant_4<i32, _Types1, T> {
    #[inline]
    pub unsafe fn from_arg<_Arg: Copy>(__arg: i32) -> Self
    where
        T: New_6<0, i32, _Arg>,
    {
        Self {
            __impl: __impl::<i32, _Types1, __copy_assignment<__traits_3<i32, _Types1>, T>>::with_::<0, i32, _Arg>(
                IN_PLACE_INDEX_0,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> variant_4<_Types0, _Types1, T> {
    #[inline]
    pub unsafe fn from_arg_2<U: Copy>(__arg: U) -> Self
    where
        T: New_6<1, U, _Types1>,
    {
        Self {
            __impl: __impl::<_Types0, _Types1, __copy_assignment<__traits_3<_Types0, _Types1>, T>>::with_::<
                1,
                U,
                _Types1,
            >(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> variant<_Types0, _Types1, _Types2, T> {
    #[inline]
    pub unsafe fn from_arg<U: Copy>(__arg: U) -> Self
    where
        T: New_7<0, U, _Types0>,
    {
        Self {
            __impl: __impl_2::<_Types0, _Types1, _Types2, T>::with_::<0, U, _Types0>(IN_PLACE_INDEX_0, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_arg_1<U: Copy, _Arg: Copy>(__arg: U) -> Self
    where
        T: New_7<1, U, _Arg>,
    {
        Self {
            __impl: __impl_2::<_Types0, _Types1, _Types2, T>::with_::<1, U, _Arg>(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl VariantUsize {
    #[inline]
    pub unsafe fn construct<T: Copy, _Arg: Copy>(this: *mut Self, __arg: T)
    where
        basic_string<i8>: json_parser::ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        ImplMonostateUsize::construct::<T, _Arg>(&raw mut (*this).__impl, IN_PLACE_INDEX_3, __arg);
    }

    #[inline]
    pub unsafe fn emplace<_Tp: Copy, const IP: usize>(this: *mut Self) -> *mut _Tp
    where
        AssignmentMonostateUsize: Emplace_4<_Tp, IP>,
    {
        <AssignmentMonostateUsize as Emplace_4<_Tp, IP>>::__emplace(&raw mut (*this).__impl.base.base.base)
    }
}

impl VariantCompareOperationHint {
    #[inline]
    pub unsafe fn from_arg_binary_operation_hint(__arg: BinaryOperationHint) -> Self {
        Self {
            __impl: ImplMonostateCompareOperationHint::with_::<2, BinaryOperationHint, *const BinaryOperationHint>(
                IN_PLACE_INDEX_2,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy> variant_2<Ok<T>, Err<TemporalError>, U> {
    #[inline]
    pub unsafe fn from_temporal_error(__arg: *mut Err<TemporalError>) -> Self
    where
        U: New<1, *mut Err<TemporalError>, Err<TemporalError>>,
    {
        Self {
            __impl: __impl::<
                Ok<T>,
                Err<TemporalError>,
                CopyAssignmentTriviallyAvailable<
                    __traits_3<Ok<T>, Err<TemporalError>>,
                    __base_2<0, Ok<T>, Err<TemporalError>, U>,
                >,
            >::with_::<1, *mut Err<TemporalError>, Err<TemporalError>>(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl VariantTemporalErrorString {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __arg: *mut Ok<basic_string<i8>>) {
        ImplString::construct::<0, *mut Ok<basic_string<i8>>, Ok<basic_string<i8>>>(
            &raw mut (*this).__impl,
            IN_PLACE_INDEX_0,
            __arg,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy> VariantErr<T, U, V> {
    #[inline]
    pub unsafe fn new<W: Copy>(__arg: W) -> Self
    where
        V: New<1, W, Err<U>>,
    {
        Self {
            __impl: __impl::<Ok<T>, Err<U>, CopyAssignmentErr<T, U, V>>::with_::<1, W, Err<U>>(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_ok(__arg: *mut Ok<T>) -> Self
    where
        V: v8_persistent_handle::New<in_place_index_t<0>, *mut Ok<T>, Ok<T>>,
    {
        Self {
            __impl: __impl::<Ok<T>, Err<U>, CopyAssignmentErr<T, U, V>>::with_::<0, *mut Ok<T>, Ok<T>>(
                IN_PLACE_INDEX_0,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt_3<
                Ok<T>,
                Err<U>,
                V,
                DestroyClosure<__traits_3<Ok<T>, Err<U>>>,
                *mut __dtor<__traits_3<Ok<T>, Err<U>>, __base_2<1, Ok<T>, Err<U>, V>>,
            >,
        V: Destroy,
    {
        __impl::<Ok<T>, Err<U>, CopyAssignmentErr<T, U, V>>::destroy(&raw mut (*this).__impl);
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_2::<1, Ok<T>, Err<U>, V>::valueless_by_exception(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_2::<1, Ok<T>, Err<U>, V>::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl VariantTemporalErrorTimeZone {
    #[inline]
    pub unsafe fn from_time_zone(__arg: *mut Ok<TimeZone>) -> Self {
        Self { __impl: ImplTimeZone::with_temporal_error(IN_PLACE_INDEX_0, __arg), _of: std::marker::PhantomData }
    }
}

impl VariantTimedHistogramUpdate {
    #[inline]
    pub unsafe fn from_arg_stats_counter_update(__arg: *mut StatsCounterUpdate) -> Self {
        Self {
            __impl: ImplHistogramUpdate::with_timed_histogram_update_stats_counter_update(IN_PLACE_INDEX_2, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_arg_timed_histogram_update(__arg: *mut TimedHistogramUpdate) -> Self {
        Self {
            __impl: ImplHistogramUpdate::with_timed_histogram_update_timed_histogram_update(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception_histogram_update(this: *const Self) -> bool {
        BaseHistogramUpdate::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index_histogram_update(this: *const Self) -> usize {
        BaseHistogramUpdate::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl<_Types1: Copy>
    variant<
        OptionMatchWildcard<_Types1>,
        _Types1,
        *mut _Types1,
        CopyAssignmentTriviallyAvailable<
            __traits_2<OptionMatchWildcard<_Types1>, _Types1, *mut _Types1>,
            __base<
                0,
                OptionMatchWildcard<_Types1>,
                _Types1,
                *mut _Types1,
                UnionTriviallyAvailable_3<
                    0,
                    OptionMatchWildcard<_Types1>,
                    _Types1,
                    *mut _Types1,
                    UnionTriviallyAvailable_2<1, _Types1, *mut _Types1, 2, 3>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn from_arg_ptr_ref(__arg: *mut _Types1) -> Self {
        Self {
            __impl: __impl_2::<
                OptionMatchWildcard<_Types1>,
                _Types1,
                *mut _Types1,
                CopyAssignmentTriviallyAvailable<
                    __traits_2<OptionMatchWildcard<_Types1>, _Types1, *mut _Types1>,
                    __base<
                        0,
                        OptionMatchWildcard<_Types1>,
                        _Types1,
                        *mut _Types1,
                        UnionTriviallyAvailable_3<
                            0,
                            OptionMatchWildcard<_Types1>,
                            _Types1,
                            *mut _Types1,
                            UnionTriviallyAvailable_2<1, _Types1, *mut _Types1, 2, 3>,
                        >,
                    >,
                >,
            >::with__ptr_ref(IN_PLACE_INDEX_2, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, _Types3: Copy> variant_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, _Types3> {
    #[inline]
    pub unsafe fn new(__arg: *mut V<T>) -> Self {
        Self {
            __impl: <__impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, _Types3>>::new::<
                2,
                *mut V<T>,
                *mut *mut V<T>,
            >(IN_PLACE_INDEX_2, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception_2(self) -> bool {
        self.__impl.base.base.base.base.base.base.base.base.valueless_by_exception_2()
    }

    #[inline]
    pub unsafe fn index_2(self) -> usize { self.__impl.base.base.base.base.base.base.base.base.index_2() }
}

impl VariantOpIndex {
    #[inline]
    pub unsafe fn from_arg_word(__arg: *mut V<UntaggedUnionWord32>) -> Self {
        Self { __impl: ImplValueMatchWildcard::with_op_index(IN_PLACE_INDEX_2, __arg), _of: std::marker::PhantomData }
    }
}

impl VariantOpIndexU32 {
    #[inline]
    pub unsafe fn from_u32(__arg: u32) -> Self {
        Self {
            __impl: ImplValueMatchWildcardU32::new::<3, u32, *mut u32>(IN_PLACE_INDEX_3, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types1: Copy> variant_2<WasmValue, _Types1, UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>> {
    #[inline]
    pub unsafe fn from_wasm_value_move(__arg: *mut WasmValue) -> Self {
        Self {
            __impl: __impl::<
                WasmValue,
                _Types1,
                CopyAssignmentTriviallyAvailable<
                    __traits_3<WasmValue, _Types1>,
                    __base_2<0, WasmValue, _Types1, UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>>,
                >,
            >::with_wasm_value(IN_PLACE_INDEX_0, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    variant<_Types0, _Types1, _Types2, __copy_assignment<__traits_2<_Types0, _Types1, _Types2>, T>>
{
    #[inline]
    pub unsafe fn with_in_place_index_t<U: Copy>(p1: in_place_index_t<0>, __args: U) -> Self
    where
        T: New_6<0, U, _Types0>,
    {
        Self { __impl: __impl_2::<_Types0, _Types1, _Types2, __copy_assignment<__traits_2<_Types0, _Types1, _Types2>, T>>::with_::<0, U, _Types0>(IN_PLACE_INDEX_0, __args), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn emplace_with_args<_Args0: Copy, const IP: usize>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        __assignment<__traits_2<_Types0, _Types1, _Types2>, T>: Emplace_2<_Args0, IP, ()>,
    {
        <__assignment<__traits_2<_Types0, _Types1, _Types2>, T> as Emplace_2<_Args0, IP, ()>>::__emplace(
            &raw mut (*this).__impl.base.base.base,
            __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    variant_3<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<T, allocator<T>>,
        __copy_assignment<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut ListI8VariantTupleAllocator) {
        __impl_3::<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >::construct::<1, VariantElementOfImplCorpusTypeI8>(&raw mut (*this).__impl, IN_PLACE_INDEX_1, __args);
    }

    #[inline]
    pub unsafe fn construct_2(this: *mut Self, p1: in_place_index_t<2>, __args: *mut ListI8TupleAllocator) {
        __impl_3::<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >::construct::<2, i8>(&raw mut (*this).__impl, IN_PLACE_INDEX_2, __args);
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy>
    variant_4<_Types0, _Types1, __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt_3<
                _Types0,
                _Types1,
                T,
                DestroyClosure<__traits_3<_Types0, _Types1>>,
                *mut __dtor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>,
            >,
        T: Destroy,
    {
        __impl::<
            _Types0,
            _Types1,
            __copy_assignment<
                __traits_3<_Types0, _Types1>,
                __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>,
            >,
        >::destroy(&raw mut (*this).__impl);
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_2::<1, _Types0, _Types1, T>::valueless_by_exception(
            &raw const (*this).__impl.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_2::<1, _Types0, _Types1, T>::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl VariantString {
    #[inline]
    pub unsafe fn assign<_Arg: Copy, const IP: usize, _Tp: Copy>(this: *mut Self, __arg: _Arg) -> *mut Self
    where
        AssignmentI32String: AssignAlt<IP, _Tp, _Arg, _Arg>,
        AccessBase: GetAlt<i32, basic_string<i8>, CopyAssignmentString, IP, _Tp, *mut ImplI32String, (), 0>,
    {
        ImplI32String::__assign_2::<_Arg, IP, _Tp>(&raw mut (*this).__impl, __arg);
        this
    }
}

#[cfg(feature = "unittests")]
impl VariantTupleListTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn emplace<const IP: usize>(
        this: *mut Self,
        __args: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) -> *mut tuple_2<ListVariant, ElementOfImplCorpusType>
    where
        AssignmentList: Emplace_6<tuple_2<ListVariant, ElementOfImplCorpusType>, IP>,
    {
        <AssignmentList as Emplace_6<tuple_2<ListVariant, ElementOfImplCorpusType>, IP>>::__emplace(
            &raw mut (*this).__impl.base.base.base,
            __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl VariantRegexpDFAEdge {
    #[inline]
    pub unsafe fn emplace<_Tp: Copy, const IP: usize>(this: *mut Self) -> *mut _Tp
    where
        AssignmentMonostateRegexpDFAEdge: Emplace_9<_Tp, IP>,
    {
        <AssignmentMonostateRegexpDFAEdge as Emplace_9<_Tp, IP>>::__emplace(&raw mut (*this).__impl.base.base.base)
    }
}

impl VariantRegister {
    #[inline]
    pub unsafe fn valueless_by_exception_i32(self) -> bool {
        self.__impl.base.base.base.base.base.base.base.base.valueless_by_exception_2()
    }

    #[inline]
    pub unsafe fn index_i32(self) -> usize { self.__impl.base.base.base.base.base.base.base.base.index_2() }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    variant<
        _Types0,
        _Types1,
        _Types2,
        CopyAssignmentTriviallyAvailable<
            __traits_2<_Types0, _Types1, _Types2>,
            __base<0, _Types0, _Types1, _Types2, T>,
        >,
    >
{
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl.base.base.base.base.base.base.base.base.valueless_by_exception_2()
    }

    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl.base.base.base.base.base.base.base.base.index_2() }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy> rt::Destroy
    for variant_3<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
where
    VisitationBase: VisitAlt<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            T,
            DestroyClosure<__traits<_Types0, _Types1, _Types2, _Types3>>,
            *mut __dtor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    T: Destroy_5,
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut variant_3<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >,
    ) {
        variant_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::destroy(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> rt::Destroy
    for variant_4<_Types0, _Types1, __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>>
where
    VisitationBase: VisitAlt_3<
            _Types0,
            _Types1,
            T,
            DestroyClosure<__traits_3<_Types0, _Types1>>,
            *mut __dtor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>,
        >,
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut variant_4<
            _Types0,
            _Types1,
            __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>,
        >,
    ) {
        variant_4::<_Types0, _Types1, __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>>::destroy(this)
    }
}

#[cfg(feature = "unittests")]
impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> rt::Destroy for variant_5<_Types0, _Types1, _Types2, T>
where
    VisitationBase: VisitAlt_2<
            _Types0,
            _Types1,
            _Types2,
            T,
            DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
            *mut __dtor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
        >,
    T: Destroy_4,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_5<_Types0, _Types1, _Types2, T>) {
        variant_5::<_Types0, _Types1, _Types2, T>::destroy(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    json_parser::ConstructCopy<
        *const variant_3<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    >
    for variant_3<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
where
    T: New_4,
    VisitationBase: VisitAlt<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            T,
            DestroyClosure<__traits<_Types0, _Types1, _Types2, _Types3>>,
            *mut __dtor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        > + VisitAltAt_3<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            T,
            CtorGenericConstructClosure<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                *const __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        variant_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::construct_copy(this, p1)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy>
    json_parser::ConstructCopy<
        *const variant<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
        >,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    >
    for variant<
        _Types0,
        _Types1,
        _Types2,
        __copy_assignment<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<
                __traits_2<_Types0, _Types1, _Types2>,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        >,
    >
where
    VisitationBase: VisitAlt_2<
            _Types0,
            _Types1,
            _Types2,
            UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>,
            DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
            *mut __dtor<
                __traits_2<_Types0, _Types1, _Types2>,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        > + VisitAltAt_4<
            _Types0,
            _Types1,
            _Types2,
            UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>,
            CtorGenericConstructClosure<
                __traits_2<_Types0, _Types1, _Types2>,
                *const __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        variant::<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
        >::construct_copy(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl
    json_parser::ConstructCopy<
        *const VariantTupleVariantTupleVariantTupleListTuple,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for VariantTupleVariantTupleVariantTupleListTuple
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VariantTupleVariantTupleVariantTupleListTuple::construct_copy(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl
    json_parser::ConstructCopy<
        *const VariantTupleListTupleVariantTupleListTuple,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for VariantTupleListTupleVariantTupleListTuple
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VariantTupleListTupleVariantTupleListTuple::construct_copy(this, p1)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    json_parser::ConstructCopy<
        *mut variant_3<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    >
    for variant_3<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
where
    T: New_4,
    VisitationBase: VisitAlt<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            T,
            DestroyClosure<__traits<_Types0, _Types1, _Types2, _Types3>>,
            *mut __dtor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        > + VisitAltAt<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            T,
            CtorGenericConstructClosure<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __move_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        variant_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::construct_move(this, p1)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy>
    json_parser::ConstructCopy<
        *mut variant<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
        >,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    >
    for variant<
        _Types0,
        _Types1,
        _Types2,
        __copy_assignment<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<
                __traits_2<_Types0, _Types1, _Types2>,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        >,
    >
where
    VisitationBase: VisitAlt_2<
            _Types0,
            _Types1,
            _Types2,
            UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>,
            DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
            *mut __dtor<
                __traits_2<_Types0, _Types1, _Types2>,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        > + VisitAltAt_2<
            _Types0,
            _Types1,
            _Types2,
            UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>,
            CtorGenericConstructClosure<
                __traits_2<_Types0, _Types1, _Types2>,
                __move_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        variant::<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
        >::construct_move(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    json_parser::ConstructCopy<
        *mut variant_5<_Types0, _Types1, _Types2, T>,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for variant_5<_Types0, _Types1, _Types2, T>
where
    T: New_5,
    VisitationBase: VisitAlt_2<
            _Types0,
            _Types1,
            _Types2,
            T,
            DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
            *mut __dtor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
        > + VisitAltAt_2<
            _Types0,
            _Types1,
            _Types2,
            T,
            CtorGenericConstructClosure<
                __traits_2<_Types0, _Types1, _Types2>,
                __move_constructor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
                __base<1, _Types0, _Types1, _Types2, T>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        variant_5::<_Types0, _Types1, _Types2, T>::construct_move(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl
    json_parser::ConstructCopy<
        *mut VariantTupleListTupleVariantTupleListTuple,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for VariantTupleListTupleVariantTupleListTuple
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        VariantTupleListTupleVariantTupleListTuple::construct_move(this, p1)
    }
}

pub trait New_15<T, _Arg>: Sized {
    unsafe fn new(__arg: T) -> Self;
}

impl<U: Copy, _Types1: Copy, _Types0: Copy, T: Copy> New_15<U, _Types1> for variant_4<_Types0, _Types1, T>
where
    T: New_6<1, U, _Types1>,
{
    #[inline(always)]
    unsafe fn new(__arg: U) -> Self { variant_4::<_Types0, _Types1, T>::from_arg_2::<U>(__arg) }
}

impl<T: Copy, U: Copy> New_15<*mut Err<TemporalError>, Err<TemporalError>> for variant_2<Ok<T>, Err<TemporalError>, U>
where
    U: New<1, *mut Err<TemporalError>, Err<TemporalError>>,
{
    #[inline(always)]
    unsafe fn new(__arg: *mut Err<TemporalError>) -> Self {
        variant_2::<Ok<T>, Err<TemporalError>, U>::from_temporal_error(__arg)
    }
}

impl<W: Copy, U: Copy, T: Copy, V: Copy> New_15<W, Err<U>> for VariantErr<T, U, V>
where
    V: New<1, W, Err<U>>,
{
    #[inline(always)]
    unsafe fn new(__arg: W) -> Self { VariantErr::<T, U, V>::new::<W>(__arg) }
}

pub trait New_3<const N: usize, T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, __args: T) -> Self;
}

pub trait Construct_3<const N: usize, T>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<N>, __args: *mut T);
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> New_3<0, _Types0, _Types0> for variant_2<_Types0, _Types1, T>
where
    T: v8_persistent_handle::New<in_place_index_t<0>, _Types0, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        variant_2::<_Types0, _Types1, T>::new_in_place_index_t(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_3<1, ElementOfImplCorpusType, ElementOfImplCorpusType> for VariantElementOfImplCorpusTypeI8 {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: ElementOfImplCorpusType) -> Self {
        VariantElementOfImplCorpusTypeI8::new_in_place_index_t_1_element_of_impl_corpus_type(p1, __args)
    }
}

impl<U: Copy, _Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy> New_3<0, U, _Types0>
    for variant_3<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
where
    T: v8_persistent_handle::New<in_place_index_t<0>, U, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: U) -> Self {
        variant_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::new_in_place_index_t::<U>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_3<1, *mut CopyableAny, CopyableAny> for VariantCopyableAny {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: *mut CopyableAny) -> Self {
        VariantCopyableAny::new_in_place_index_t_1(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_3<2, *mut CopyableAny, CopyableAny> for VariantCopyableAny {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: *mut CopyableAny) -> Self {
        VariantCopyableAny::new_in_place_index_t_2(p1, __args)
    }
}

impl<_Types3: Copy, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> New_3<3, *mut _Types3, _Types3>
    for variant_3<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
where
    T: New<3, *mut _Types3, _Types3>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: *mut _Types3) -> Self {
        variant_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::new_in_place_index_t_3(p1, __args)
    }
}

impl<U: Copy, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> New_3<0, U, _Types0>
    for variant<_Types0, _Types1, _Types2, __copy_assignment<__traits_2<_Types0, _Types1, _Types2>, T>>
where
    T: New_6<0, U, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: U) -> Self {
        variant::<_Types0, _Types1, _Types2, __copy_assignment<__traits_2<_Types0, _Types1, _Types2>, T>>::with_in_place_index_t::<U>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<1, tuple<ListCopyableAny>> for VariantCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut tuple<ListCopyableAny>) {
        VariantCopyableAnyListTuple::construct_in_place_index_t_1(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<2, tuple<ListString>> for VariantCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: *mut tuple<ListString>) {
        VariantCopyableAnyListTuple::construct_in_place_index_t_2(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_3<1, ElementOfImplCorpusType, ElementOfImplCorpusType>
    for VariantElementOfImplCorpusTypeElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: ElementOfImplCorpusType) -> Self {
        VariantElementOfImplCorpusTypeElementOfImplCorpusType::with_in_place_index_t_1(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_3<2, *mut TupleElementOfImplCorpusTypeU8U8, TupleElementOfImplCorpusTypeU8U8>
    for VariantElementOfImplCorpusTypeElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: *mut TupleElementOfImplCorpusTypeU8U8) -> Self {
        VariantElementOfImplCorpusTypeElementOfImplCorpusType::with_in_place_index_t_2(p1, __args)
    }
}

impl<_Types1: Copy, _Types0: Copy> New_3<1, _Types1, _Types1>
    for variant_2<_Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        variant_2::<_Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>::new_in_place_index_t_1(
            p1, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Construct_3<1, ListI8VariantTupleAllocator>
    for variant_3<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<T, allocator<T>>,
        __copy_assignment<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut ListI8VariantTupleAllocator) {
        variant_3::<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >::construct(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Construct_3<2, ListI8TupleAllocator>
    for variant_3<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<T, allocator<T>>,
        __copy_assignment<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                >,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: *mut ListI8TupleAllocator) {
        variant_3::<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >::construct_2(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_3<0, tuple<usize>, tuple<usize>> for VariantElementOfImplCorpusTypeVariantTuple {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: tuple<usize>) -> Self {
        VariantElementOfImplCorpusTypeVariantTuple::new_0(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<1, tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>
    for VariantTupleVariantTupleVariantTupleListTuple
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    ) {
        VariantTupleVariantTupleVariantTupleListTuple::construct_1(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<0, tuple_2<ListVariant, ElementOfImplCorpusType>> for VariantTupleListTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) {
        VariantTupleListTupleVariantTupleListTuple::construct_in_place_index_t_0(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<1, tuple_2<ListVariant, ElementOfImplCorpusType>> for VariantTupleListTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) {
        VariantTupleListTupleVariantTupleListTuple::construct_in_place_index_t_1(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_3<0, *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>, tuple<VariantElementOfImplCorpusTypeVariantTuple>>
    for VariantElementOfImplCorpusTypeTupleTuple
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>) -> Self {
        VariantElementOfImplCorpusTypeTupleTuple::new_0(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl New_3<1, tuple<tuple<usize>>, tuple<tuple<usize>>> for VariantElementOfImplCorpusTypeTupleTuple {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: tuple<tuple<usize>>) -> Self {
        VariantElementOfImplCorpusTypeTupleTuple::new_1(p1, __args)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
    for variant_3<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
where
    VisitationBase: VisitAlt<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            T,
            DestroyClosure<__traits<_Types0, _Types1, _Types2, _Types3>>,
            *mut __dtor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    T: Destroy_5,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        variant_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::destroy(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
    for variant<
        _Types0,
        _Types1,
        _Types2,
        __copy_assignment<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<
                __traits_2<_Types0, _Types1, _Types2>,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        >,
    >
where
    VisitationBase: VisitAlt_2<
            _Types0,
            _Types1,
            _Types2,
            UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>,
            DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
            *mut __dtor<
                __traits_2<_Types0, _Types1, _Types2>,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        variant::<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
        >::destroy(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
    for variant_4<_Types0, _Types1, __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>>
where
    VisitationBase: VisitAlt_3<
            _Types0,
            _Types1,
            T,
            DestroyClosure<__traits_3<_Types0, _Types1>>,
            *mut __dtor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>,
        >,
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        variant_4::<_Types0, _Types1, __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>>::destroy(this)
    }
}

#[cfg(feature = "unittests")]
impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
    for variant_5<_Types0, _Types1, _Types2, T>
where
    VisitationBase: VisitAlt_2<
            _Types0,
            _Types1,
            _Types2,
            T,
            DestroyClosure<__traits_2<_Types0, _Types1, _Types2>>,
            *mut __dtor<__traits_2<_Types0, _Types1, _Types2>, __base<1, _Types0, _Types1, _Types2, T>>,
        >,
    T: Destroy_4,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { variant_5::<_Types0, _Types1, _Types2, T>::destroy(this) }
}

impl<T: Copy, U: Copy, V: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for VariantErr<T, U, V>
where
    VisitationBase: VisitAlt_3<
            Ok<T>,
            Err<U>,
            V,
            DestroyClosure<__traits_3<Ok<T>, Err<U>>>,
            *mut __dtor<__traits_3<Ok<T>, Err<U>>, __base_2<1, Ok<T>, Err<U>, V>>,
        >,
    V: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VariantErr::<T, U, V>::destroy(this) }
}

pub trait Emplace_7<_Args0, const IP: usize>: Sized {
    unsafe fn emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0;
}

pub trait Emplace_5<_Args0, const IP: usize>: Sized {
    unsafe fn emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0;
}

impl<_Args0: Copy, const IP: usize, _Types0: Copy, _Types1: Copy, T: Copy> Emplace_7<_Args0, IP>
    for variant_2<_Types0, _Types1, T>
where
    __assignment<
        __traits_3<_Types0, _Types1>,
        CopyConstructorTriviallyAvailable<__traits_3<_Types0, _Types1>, __base_2<0, _Types0, _Types1, T>>,
    >: Emplace_3<_Args0, IP, _Args0>,
{
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        variant_2::<_Types0, _Types1, T>::emplace::<_Args0, IP>(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_5<CopyableAny, 0> for VariantCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        VariantCopyableAnyListTuple::emplace_with_args::<CopyableAny, 0>(this, __args)
    }
}

impl<T: Copy, const N: usize> Emplace_5<T, N> for VariantElementOfImplCorpusTypeElementOfImplCorpusType
where
    AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType: Emplace_2<T, N, ()>,
{
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut T) -> *mut T {
        VariantElementOfImplCorpusTypeElementOfImplCorpusType::emplace_with_args::<T, N>(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_5<tuple<ListCopyableAny>, 1> for VariantCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut tuple<ListCopyableAny>) -> *mut tuple<ListCopyableAny> {
        VariantCopyableAnyListTuple::emplace_with_args_1(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_5<tuple<ListString>, 2> for VariantCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut tuple<ListString>) -> *mut tuple<ListString> {
        VariantCopyableAnyListTuple::emplace_with_args_2(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_7<tuple<VariantElementOfImplCorpusTypeVariantTuple>, 0> for VariantElementOfImplCorpusTypeTupleTuple {
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) -> *mut tuple<VariantElementOfImplCorpusTypeVariantTuple> {
        VariantElementOfImplCorpusTypeTupleTuple::emplace_0(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace_7<tuple<tuple<usize>>, 1> for VariantElementOfImplCorpusTypeTupleTuple {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut tuple<tuple<usize>>) -> *mut tuple<tuple<usize>> {
        VariantElementOfImplCorpusTypeTupleTuple::emplace_1(this, __args)
    }
}

pub trait ValuelessByException: Sized {
    unsafe fn valueless_by_exception(this: *const Self) -> bool;
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy> ValuelessByException
    for variant_3<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        variant_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::valueless_by_exception(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> ValuelessByException
    for variant<
        _Types0,
        _Types1,
        _Types2,
        __copy_assignment<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<
                __traits_2<_Types0, _Types1, _Types2>,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        variant::<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
        >::valueless_by_exception_2(this)
    }
}

#[cfg(feature = "unittests")]
impl ValuelessByException for VariantElementOfImplCorpusTypeElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        VariantElementOfImplCorpusTypeElementOfImplCorpusType::valueless_by_exception_element_of_impl_corpus_type(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> ValuelessByException
    for variant_4<_Types0, _Types1, __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>>
{
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        variant_4::<_Types0, _Types1, __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>>::valueless_by_exception(this)
    }
}

#[cfg(feature = "unittests")]
impl ValuelessByException for VariantUsize {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool { VariantUsize::valueless_by_exception(this) }
}

#[cfg(feature = "unittests")]
impl ValuelessByException for VariantElementOfImplCorpusTypeVariantTuple {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        VariantElementOfImplCorpusTypeVariantTuple::valueless_by_exception(this)
    }
}

#[cfg(feature = "unittests")]
impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> ValuelessByException
    for variant_5<_Types0, _Types1, _Types2, T>
{
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        variant_5::<_Types0, _Types1, _Types2, T>::valueless_by_exception(this)
    }
}

#[cfg(feature = "unittests")]
impl ValuelessByException for VariantElementOfImplCorpusTypeTupleTuple {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        VariantElementOfImplCorpusTypeTupleTuple::valueless_by_exception(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> ValuelessByException for variant_2<_Types0, _Types1, T> {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        variant_2::<_Types0, _Types1, T>::valueless_by_exception_2(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> ValuelessByException for VariantErr<T, U, V> {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool { VariantErr::<T, U, V>::valueless_by_exception(this) }
}

impl ValuelessByException for VariantTimedHistogramUpdate {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        VariantTimedHistogramUpdate::valueless_by_exception_histogram_update(this)
    }
}

#[cfg(feature = "unittests")]
impl ValuelessByException for VariantRefType {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool { VariantRefType::valueless_by_exception(this) }
}

pub trait Index: Sized {
    unsafe fn index(this: *const Self) -> usize;
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy> Index
    for variant_3<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize {
        variant_3::<
            _Types0,
            _Types1,
            _Types2,
            _Types3,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2, _Types3>,
                __copy_constructor<
                    __traits<_Types0, _Types1, _Types2, _Types3>,
                    __base_3<1, _Types0, _Types1, _Types2, _Types3, T>,
                >,
            >,
        >::index(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> Index
    for variant<
        _Types0,
        _Types1,
        _Types2,
        __copy_assignment<
            __traits_2<_Types0, _Types1, _Types2>,
            __copy_constructor<
                __traits_2<_Types0, _Types1, _Types2>,
                __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize {
        variant::<
            _Types0,
            _Types1,
            _Types2,
            __copy_assignment<
                __traits_2<_Types0, _Types1, _Types2>,
                __copy_constructor<
                    __traits_2<_Types0, _Types1, _Types2>,
                    __base<1, _Types0, _Types1, _Types2, UnionAvailable<0, _Types0, _Types1, _Types2, 1, 2, 3>>,
                >,
            >,
        >::index_2(this)
    }
}

#[cfg(feature = "unittests")]
impl Index for VariantElementOfImplCorpusTypeElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize {
        VariantElementOfImplCorpusTypeElementOfImplCorpusType::index_element_of_impl_corpus_type(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> Index
    for variant_4<_Types0, _Types1, __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>>
{
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize {
        variant_4::<_Types0, _Types1, __copy_constructor<__traits_3<_Types0, _Types1>, __base_2<1, _Types0, _Types1, T>>>::index(this)
    }
}

#[cfg(feature = "unittests")]
impl Index for VariantUsize {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { VariantUsize::index(this) }
}

#[cfg(feature = "unittests")]
impl Index for VariantElementOfImplCorpusTypeVariantTuple {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { VariantElementOfImplCorpusTypeVariantTuple::index(this) }
}

#[cfg(feature = "unittests")]
impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> Index for variant_5<_Types0, _Types1, _Types2, T> {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { variant_5::<_Types0, _Types1, _Types2, T>::index(this) }
}

#[cfg(feature = "unittests")]
impl Index for VariantElementOfImplCorpusTypeTupleTuple {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { VariantElementOfImplCorpusTypeTupleTuple::index(this) }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> Index for variant_2<_Types0, _Types1, T> {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { variant_2::<_Types0, _Types1, T>::index_2(this) }
}

impl<T: Copy, U: Copy, V: Copy> Index for VariantErr<T, U, V> {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { VariantErr::<T, U, V>::index(this) }
}

impl Index for VariantTimedHistogramUpdate {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { VariantTimedHistogramUpdate::index_histogram_update(this) }
}

#[cfg(feature = "unittests")]
impl Index for VariantRefType {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { VariantRefType::index(this) }
}

#[inline]
pub unsafe fn __holds_alternative_variant<_Types0: Copy, _Types1: Copy, T: Copy, const IP: usize>(
    __v: variant_2<_Types0, _Types1, T>,
) -> bool {
    __v.index() == IP
}

pub trait HoldsAlternative<const IP: usize, _Types0, _Types1>: Sized {
    unsafe fn __holds_alternative(__v: Self) -> bool;
}

#[inline]
pub unsafe fn __holds_alternative<T: Copy, const IP: usize>(__v: *const T) -> bool
where
    T: Index,
{
    <T as Index>::index(__v) == IP
}

#[inline]
pub unsafe fn __holds_alternative_i32<const IP: usize>(__v: VariantRegister) -> bool { __v.index_i32() == IP }

#[inline]
pub unsafe fn __holds_alternative_2<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy, const IP: usize>(
    __v: variant<
        _Types0,
        _Types1,
        _Types2,
        CopyAssignmentTriviallyAvailable<
            __traits_2<_Types0, _Types1, _Types2>,
            __base<0, _Types0, _Types1, _Types2, T>,
        >,
    >,
) -> bool {
    __v.index() == IP
}

#[inline]
pub unsafe fn __holds_alternative_op_index<T: Copy, _Types3: Copy, const IP: usize>(
    __v: variant_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, _Types3>,
) -> bool {
    __v.index_2() == IP
}

impl<const IP: usize, _Types0: Copy, _Types1: Copy, T: Copy> HoldsAlternative<IP, _Types0, _Types1>
    for variant_2<_Types0, _Types1, T>
{
    #[inline(always)]
    unsafe fn __holds_alternative(__v: Self) -> bool { __holds_alternative_variant::<_Types0, _Types1, T, IP>(__v) }
}

impl<const IP: usize> HoldsAlternative<IP, i32, pair<Register, ValueKind>> for VariantRegister {
    #[inline(always)]
    unsafe fn __holds_alternative(__v: Self) -> bool { __holds_alternative_i32::<IP>(__v) }
}

#[inline]
pub unsafe fn holds_alternative<T: Copy, const N: usize>(__v: *const T) -> bool
where
    T: Index,
{
    __holds_alternative::<T, N>(__v)
}

#[inline]
pub unsafe fn holds_alternative_monostate(__v: VariantCompareOperationHint) -> bool {
    __holds_alternative_2::<monostate, CompareOperationHint, BinaryOperationHint, UnionMonostateCompareOperationHint, 0>(
        __v,
    )
}

#[inline]
pub unsafe fn holds_alternative_2<_Tp: Copy, _Types1: Copy, const N: usize>(
    __v: variant_2<_Tp, _Types1, UnionTriviallyAvailable<0, _Tp, _Types1, 1, 2>>,
) -> bool {
    __holds_alternative_variant::<_Tp, _Types1, UnionTriviallyAvailable<0, _Tp, _Types1, 1, 2>, N>(__v)
}

#[inline]
pub unsafe fn __generic_get_variant<T: Copy, U: Copy, V: Copy, W: Copy, const IP: usize>(
    __v: *const variant_2<T, U, V>,
) -> *const W
where
    AccessBase: GetAlt_6<
            T,
            U,
            V,
            IP,
            W,
            *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
        >,
{
    if !__holds_alternative_variant::<T, U, V, IP>(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__variant::__get_alt_variant::<T, U, V, IP, W>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_variant_2<T: Copy, U: Copy, const IP: usize>(__v: *const T) -> *const U
where
    T: Index + ValuelessByException,
    __variant: GetAlt_2<T, IP, U, *const T>,
{
    if !__holds_alternative::<T, IP>(__v) {
        if <T as ValuelessByException>::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*<__variant as GetAlt_2<T, IP, U, *const T>>::__get_alt(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_variant_ref<T: Copy, U: Copy, V: Copy, W: Copy, const IP: usize>(
    __v: *mut variant_2<T, U, V>,
) -> *mut W
where
    AccessBase: GetAlt<
            T,
            U,
            CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>,
            IP,
            W,
            *mut __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
            (),
            0,
        >,
{
    if !__holds_alternative_variant::<T, U, V, IP>(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt::<
        T,
        U,
        V,
        IP,
        W,
        *mut __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
        (),
    >(__v))
    .__value
}

#[inline]
pub unsafe fn __generic_get<T: Copy, U: Copy, const IP: usize, _Vp: Copy, V: Copy, W: Copy, const N: i32>(
    __v: *mut T,
) -> *mut U
where
    T: Index + ValuelessByException,
    __variant: GetAlt_3<T, IP, U, _Vp, V, W, N>,
{
    if !__holds_alternative::<T, IP>(__v) {
        if <T as ValuelessByException>::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*<__variant as GetAlt_3<T, IP, U, _Vp, V, W, N>>::__get_alt(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_monostate<T: Copy, const IP: usize>(__v: *const VariantCompareOperationHint) -> *const T
where
    AccessBase: GetAlt_8<
            monostate,
            CompareOperationHint,
            BinaryOperationHint,
            CopyAssignmentTriviallyAvailable<TraitsMonostateCompareOperationHint, BaseMonostateCompareOperationHint>,
            IP,
            T,
            *const ImplMonostateCompareOperationHint,
        >,
{
    if !__holds_alternative_2::<
        monostate,
        CompareOperationHint,
        BinaryOperationHint,
        UnionMonostateCompareOperationHint,
        IP,
    >(*__v)
    {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__variant::__get_alt_variant_3::<
        monostate,
        CompareOperationHint,
        BinaryOperationHint,
        CopyAssignmentTriviallyAvailable<TraitsMonostateCompareOperationHint, BaseMonostateCompareOperationHint>,
        IP,
        T,
    >(__v))
    .__value
}

#[inline]
pub unsafe fn __generic_get_i32(__v: *mut VariantRegister) -> *mut pair<Register, ValueKind> {
    if !__holds_alternative_i32::<1>(*__v) {
        if (*__v).valueless_by_exception_i32() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_2::<
        i32,
        pair<Register, ValueKind>,
        CopyConstructorTriviallyAvailable<TraitsI32Register, BaseI32TriviallyAvailable>,
        1,
        pair<Register, ValueKind>,
        *mut ImplI32Register,
        (),
        0,
    >(__v))
    .__value
}

#[inline]
pub unsafe fn __generic_get_variant_ref_2<T: Copy, U: Copy, V: Copy, const IP: usize>(
    __v: *mut variant<
        T,
        U,
        *mut U,
        CopyAssignmentTriviallyAvailable<
            __traits_2<T, U, *mut U>,
            __base<
                0,
                T,
                U,
                *mut U,
                UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
            >,
        >,
    >,
) -> *mut V
where
    AccessBase: GetAlt_16<
            __impl_2<
                T,
                U,
                *mut U,
                CopyAssignmentTriviallyAvailable<
                    __traits_2<T, U, *mut U>,
                    __base<
                        0,
                        T,
                        U,
                        *mut U,
                        UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                    >,
                >,
            >,
            IP,
            V,
            *mut __impl_2<
                T,
                U,
                *mut U,
                CopyAssignmentTriviallyAvailable<
                    __traits_2<T, U, *mut U>,
                    __base<
                        0,
                        T,
                        U,
                        *mut U,
                        UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
                    >,
                >,
            >,
            (),
            0,
            (),
            (),
        >,
{
    if !__holds_alternative_2::<
        T,
        U,
        *mut U,
        UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
        IP,
    >(*__v)
    {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_variant_ref_2::<
        T,
        U,
        *mut U,
        CopyAssignmentTriviallyAvailable<
            __traits_2<T, U, *mut U>,
            __base<
                0,
                T,
                U,
                *mut U,
                UnionTriviallyAvailable_3<0, T, U, *mut U, UnionTriviallyAvailable_2<1, U, *mut U, 2, 3>>,
            >,
        >,
        IP,
        V,
        (),
        (),
        (),
    >(__v))
    .__value
}

#[inline]
pub unsafe fn __generic_get_value_match_wildcard<T: Copy, U: Copy, V: Copy, const IP: usize>(
    __v: *mut variant_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
) -> *mut V
where
    AccessBase: GetAlt_15<
            ValueMatchWildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            CopyAssignmentTriviallyAvailable<
                __traits<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
                __base_3<0, ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
            >,
            IP,
            V,
            *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
            (),
            (),
        >,
{
    if !__holds_alternative_op_index::<T, U, IP>(*__v) {
        if (*__v).valueless_by_exception_2() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_variant_ref::<
        ValueMatchWildcard<T>,
        OpIndex,
        *mut OpIndex,
        U,
        CopyAssignmentTriviallyAvailable<
            __traits<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
            __base_3<0, ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
        >,
        IP,
        V,
        (),
        (),
    >(__v))
    .__value
}

#[inline]
pub unsafe fn get_variant_ref<_Types0: Copy, _Types1: Copy, T: Copy, U: Copy, const IP: usize>(
    __v: *mut variant_2<_Types0, _Types1, T>,
) -> *mut U
where
    AccessBase: GetAlt<
            _Types0,
            _Types1,
            CopyAssignmentTriviallyAvailable<__traits_3<_Types0, _Types1>, __base_2<0, _Types0, _Types1, T>>,
            IP,
            U,
            *mut __impl<
                _Types0,
                _Types1,
                CopyAssignmentTriviallyAvailable<__traits_3<_Types0, _Types1>, __base_2<0, _Types0, _Types1, T>>,
            >,
            (),
            0,
        >,
{
    __generic_get_variant_ref::<_Types0, _Types1, T, U, IP>(__v)
}

#[inline]
pub unsafe fn get<T: Copy, U: Copy, const IP: usize, V: Copy, W: Copy>(__v: *mut T) -> *mut U
where
    T: Index + ValuelessByException,
    __variant: GetAlt_3<T, IP, U, *mut T, V, W, 0>,
{
    __generic_get::<T, U, IP, *mut T, V, W, 0>(__v)
}

#[inline]
pub unsafe fn get_i32(__v: *mut VariantRegister) -> *mut pair<Register, ValueKind> { __generic_get_i32(__v) }

#[inline]
pub unsafe fn get_ptr<_Types0: Copy, _Types1: Copy, T: Copy, const IP: usize>(
    __v: *mut variant<
        _Types0,
        _Types1,
        *mut _Types1,
        CopyAssignmentTriviallyAvailable<
            __traits_2<_Types0, _Types1, *mut _Types1>,
            __base<
                0,
                _Types0,
                _Types1,
                *mut _Types1,
                UnionTriviallyAvailable_3<
                    0,
                    _Types0,
                    _Types1,
                    *mut _Types1,
                    UnionTriviallyAvailable_2<1, _Types1, *mut _Types1, 2, 3>,
                >,
            >,
        >,
    >,
) -> *mut T
where
    AccessBase: GetAlt_16<
            __impl_2<
                _Types0,
                _Types1,
                *mut _Types1,
                CopyAssignmentTriviallyAvailable<
                    __traits_2<_Types0, _Types1, *mut _Types1>,
                    __base<
                        0,
                        _Types0,
                        _Types1,
                        *mut _Types1,
                        UnionTriviallyAvailable_3<
                            0,
                            _Types0,
                            _Types1,
                            *mut _Types1,
                            UnionTriviallyAvailable_2<1, _Types1, *mut _Types1, 2, 3>,
                        >,
                    >,
                >,
            >,
            IP,
            T,
            *mut __impl_2<
                _Types0,
                _Types1,
                *mut _Types1,
                CopyAssignmentTriviallyAvailable<
                    __traits_2<_Types0, _Types1, *mut _Types1>,
                    __base<
                        0,
                        _Types0,
                        _Types1,
                        *mut _Types1,
                        UnionTriviallyAvailable_3<
                            0,
                            _Types0,
                            _Types1,
                            *mut _Types1,
                            UnionTriviallyAvailable_2<1, _Types1, *mut _Types1, 2, 3>,
                        >,
                    >,
                >,
            >,
            (),
            0,
            (),
            (),
        >,
{
    __generic_get_variant_ref_2::<_Types0, _Types1, T, IP>(__v)
}

#[inline]
pub unsafe fn get_op_index<T: Copy, _Types3: Copy, U: Copy, const IP: usize>(
    __v: *mut variant_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, _Types3>,
) -> *mut U
where
    AccessBase: GetAlt_15<
            ValueMatchWildcard<T>,
            OpIndex,
            *mut OpIndex,
            _Types3,
            CopyAssignmentTriviallyAvailable<
                __traits<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, _Types3>,
                __base_3<0, ValueMatchWildcard<T>, OpIndex, *mut OpIndex, _Types3>,
            >,
            IP,
            U,
            *mut __impl_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, _Types3>,
            (),
            (),
        >,
{
    __generic_get_value_match_wildcard::<T, _Types3, U, IP>(__v)
}

#[inline]
pub unsafe fn get_ok<T: Copy, U: Copy, const IP: usize, V: Copy, W: Copy, const N: i32>(__v: *mut T) -> *mut U
where
    T: Index + ValuelessByException,
    __variant: GetAlt_3<T, IP, U, T, V, W, N>,
{
    __generic_get::<T, U, IP, T, V, W, N>(__v)
}

#[inline]
pub unsafe fn get_v_2<_Types0: Copy, _Types1: Copy, T: Copy, U: Copy, const IP: usize>(
    __v: *const variant_2<_Types0, _Types1, T>,
) -> *const U
where
    AccessBase: GetAlt_6<
            _Types0,
            _Types1,
            T,
            IP,
            U,
            *const __impl<
                _Types0,
                _Types1,
                CopyAssignmentTriviallyAvailable<__traits_3<_Types0, _Types1>, __base_2<0, _Types0, _Types1, T>>,
            >,
        >,
{
    __generic_get_variant::<_Types0, _Types1, T, U, IP>(__v)
}

#[inline]
pub unsafe fn get_v<T: Copy, U: Copy, const IP: usize>(__v: *const T) -> *const U
where
    T: Index + ValuelessByException,
    __variant: GetAlt_2<T, IP, U, *const T>,
{
    __generic_get_variant_2::<T, U, IP>(__v)
}

#[inline]
pub unsafe fn get_v_monostate<T: Copy, const IP: usize>(__v: *const VariantCompareOperationHint) -> *const T
where
    AccessBase: GetAlt_8<
            monostate,
            CompareOperationHint,
            BinaryOperationHint,
            CopyAssignmentTriviallyAvailable<TraitsMonostateCompareOperationHint, BaseMonostateCompareOperationHint>,
            IP,
            T,
            *const ImplMonostateCompareOperationHint,
        >,
{
    __generic_get_monostate::<T, IP>(__v)
}

#[inline]
pub unsafe fn get_2<T: Copy, _Tp: Copy, const N: usize, U: Copy>(__v: *mut T) -> *mut _Tp
where
    T: Index + ValuelessByException,
    __variant: GetAlt_3<T, N, _Tp, *mut T, U, (), 0>,
{
    get::<T, _Tp, N, U, ()>(__v)
}

#[inline]
pub unsafe fn get_register(__v: *mut VariantRegister) -> *mut pair<Register, ValueKind> { get_i32(__v) }

#[inline]
pub unsafe fn get_3<_Types0: Copy, _Types1: Copy, _Tp: Copy, const N: usize>(
    __v: *mut variant_2<_Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
) -> *mut _Tp
where
    AccessBase: GetAlt<
            _Types0,
            _Types1,
            CopyAssignmentTriviallyAvailable<
                __traits_3<_Types0, _Types1>,
                __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
            >,
            N,
            _Tp,
            *mut __impl<
                _Types0,
                _Types1,
                CopyAssignmentTriviallyAvailable<
                    __traits_3<_Types0, _Types1>,
                    __base_2<0, _Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
                >,
            >,
            (),
            0,
        >,
{
    get_variant_ref::<_Types0, _Types1, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>, _Tp, N>(__v)
}

#[inline]
pub unsafe fn get_ok_2<T: Copy, _Tp: Copy, const N: usize, U: Copy, V: Copy, const M: i32>(__v: *mut T) -> *mut _Tp
where
    T: Index + ValuelessByException,
    __variant: GetAlt_3<T, N, _Tp, T, U, V, M>,
{
    get_ok::<T, _Tp, N, U, V, M>(__v)
}

#[inline]
pub unsafe fn get_v_3<T: Copy, _Tp: Copy, const N: usize>(__v: *const T) -> *const _Tp
where
    T: Index + ValuelessByException,
    __variant: GetAlt_2<T, N, _Tp, *const T>,
{
    get_v::<T, _Tp, N>(__v)
}

#[inline]
pub unsafe fn get_v_monostate_2<_Tp: Copy, const N: usize>(__v: *const VariantCompareOperationHint) -> *const _Tp
where
    AccessBase: GetAlt_8<
            monostate,
            CompareOperationHint,
            BinaryOperationHint,
            CopyAssignmentTriviallyAvailable<TraitsMonostateCompareOperationHint, BaseMonostateCompareOperationHint>,
            N,
            _Tp,
            *const ImplMonostateCompareOperationHint,
        >,
{
    get_v_monostate::<_Tp, N>(__v)
}

#[inline]
pub unsafe fn __generic_get_if<_Vp: Copy, T: Copy, const IP: usize>(__v: *const _Vp) -> *const T
where
    _Vp: Index,
    __variant: GetAlt_2<_Vp, IP, T, *const _Vp>,
{
    if !__v.is_null() && __holds_alternative::<_Vp, IP>(__v) {
        &raw const (*<__variant as GetAlt_2<_Vp, IP, T, *const _Vp>>::__get_alt(__v)).__value
    } else {
        std::ptr::null::<T>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_variant<_Vp: Copy, T: Copy, const IP: usize, U: Copy, V: Copy>(__v: *mut _Vp) -> *mut T
where
    _Vp: HoldsAlternative<IP, T, U>,
    __variant: GetAlt_3<_Vp, IP, T, *mut _Vp, *mut __impl<T, U, V>, (), 0>,
{
    if !__v.is_null() && <_Vp as HoldsAlternative<IP, T, U>>::__holds_alternative(*__v) {
        &raw mut (*<__variant as GetAlt_3<_Vp, IP, T, *mut _Vp, *mut __impl<T, U, V>, (), 0>>::__get_alt(__v)).__value
    } else {
        std::ptr::null_mut::<T>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1<_Vp: Copy, T: Copy, U: Copy>(__v: *mut _Vp) -> *mut T
where
    _Vp: Index,
    __variant: GetAlt_3<_Vp, 1, T, *mut _Vp, U, (), 0>,
{
    if !__v.is_null() && __holds_alternative::<_Vp, 1>(__v) {
        &raw mut (*<__variant as GetAlt_3<_Vp, 1, T, *mut _Vp, U, (), 0>>::__get_alt(__v)).__value
    } else {
        std::ptr::null_mut::<T>()
    }
}

#[inline]
pub unsafe fn get_if<T: Copy, _Types0: Copy, const IP: usize, _Types1: Copy, U: Copy>(__v: *mut T) -> *mut _Types0
where
    T: HoldsAlternative<IP, _Types0, _Types1>,
    __variant: GetAlt_3<T, IP, _Types0, *mut T, *mut __impl<_Types0, _Types1, U>, (), 0>,
{
    __generic_get_if_variant::<T, _Types0, IP, _Types1, U>(__v)
}

#[inline]
pub unsafe fn get_if_1<T: Copy, _Types1: Copy, U: Copy>(__v: *mut T) -> *mut _Types1
where
    T: Index,
    __variant: GetAlt_3<T, 1, _Types1, *mut T, U, (), 0>,
{
    __generic_get_if_1::<T, _Types1, U>(__v)
}

#[inline]
pub unsafe fn get_if_2<T: Copy, U: Copy, const IP: usize>(__v: *const T) -> *const U
where
    T: Index,
    __variant: GetAlt_2<T, IP, U, *const T>,
{
    __generic_get_if::<T, U, IP>(__v)
}

#[inline]
pub unsafe fn get_if_3<T: Copy, _Tp: Copy, U: Copy>(__v: *mut T) -> *mut _Tp
where
    T: Index,
    __variant: GetAlt_3<T, 1, _Tp, *mut T, U, (), 0>,
{
    get_if_1::<T, _Tp, U>(__v)
}

#[inline]
pub unsafe fn get_if_4<T: Copy, _Tp: Copy, const N: usize, _Types1: Copy, U: Copy>(__v: *mut T) -> *mut _Tp
where
    T: HoldsAlternative<N, _Tp, _Types1>,
    __variant: GetAlt_3<T, N, _Tp, *mut T, *mut __impl<_Tp, _Types1, U>, (), 0>,
{
    get_if::<T, _Tp, N, _Types1, U>(__v)
}

#[inline]
pub unsafe fn get_if_5<T: Copy, _Tp: Copy, const N: usize>(__v: *const T) -> *const _Tp
where
    T: Index,
    __variant: GetAlt_2<T, N, _Tp, *const T>,
{
    get_if_2::<T, _Tp, N>(__v)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __convert_to_bool<_Operator> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Operator>,
}

impl __convert_to_bool<EqualToVoid> {
    #[inline]
    pub unsafe fn call_monostate(self, __t1: monostate, __t2: monostate) -> bool {
        EqualToVoid { _empty: 0 }.call::<monostate>(__t1, __t2)
    }

    #[inline]
    pub unsafe fn call_binary_operation_hint(self, __t1: BinaryOperationHint, __t2: BinaryOperationHint) -> bool {
        EqualToVoid { _empty: 0 }.call_binary_operation_hint(__t1, __t2)
    }

    #[inline]
    pub unsafe fn call_compare_operation_hint(self, __t1: CompareOperationHint, __t2: CompareOperationHint) -> bool {
        EqualToVoid { _empty: 0 }.call_compare_operation_hint(__t1, __t2)
    }
}

#[inline]
pub unsafe fn eq_variant(__lhs: *const VariantCompareOperationHint, __rhs: *const VariantCompareOperationHint) -> bool {
    if (*__lhs).index() != (*__rhs).index() {
        return false;
    }
    if (*__lhs).valueless_by_exception() {
        return true;
    }
    VisitationVariant::__visit_value_at::<EqualToVoid, VariantCompareOperationHint>(
        (*__lhs).index(),
        &mut __convert_to_bool::<EqualToVoid> { _empty: 0, _of: std::marker::PhantomData },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn visit_monostate<_Visitor: Copy, T: Copy>(
    __visitor: *mut _Visitor,
    __vs: *const VariantCompareOperationHint,
) -> T
where
    _Visitor: container_utils::Call<monostate, T, monostate, 0, 0, 0>
        + container_utils::Call<CompareOperationHint, T, CompareOperationHint, 0, 0, 0>
        + container_utils::Call<BinaryOperationHint, T, BinaryOperationHint, 0, 0, 0>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = (*__vs).index();
    match on {
        0 => {
            // New line required
            __invoke_17::<_Visitor, monostate, T, monostate, 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_3::<
                    monostate,
                    CompareOperationHint,
                    BinaryOperationHint,
                    CopyAssignmentTriviallyAvailable<
                        TraitsMonostateCompareOperationHint,
                        BaseMonostateCompareOperationHint,
                    >,
                    0,
                    monostate,
                >(__vs))
                .__value,
            )
        }
        1 => {
            // New line required
            __invoke_17::<_Visitor, CompareOperationHint, T, CompareOperationHint, 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_3::<
                    monostate,
                    CompareOperationHint,
                    BinaryOperationHint,
                    CopyAssignmentTriviallyAvailable<
                        TraitsMonostateCompareOperationHint,
                        BaseMonostateCompareOperationHint,
                    >,
                    1,
                    CompareOperationHint,
                >(__vs))
                .__value,
            )
        }
        2 => {
            // New line required
            __invoke_17::<_Visitor, BinaryOperationHint, T, BinaryOperationHint, 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_3::<
                    monostate,
                    CompareOperationHint,
                    BinaryOperationHint,
                    CopyAssignmentTriviallyAvailable<
                        TraitsMonostateCompareOperationHint,
                        BaseMonostateCompareOperationHint,
                    >,
                    2,
                    BinaryOperationHint,
                >(__vs))
                .__value,
            )
        }
        _ => {
            match on {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr())
        }
    }
}

#[inline]
pub unsafe fn visit_monostate_print_embedded_hint_parameter_closure(
    __visitor: *mut PrintEmbeddedHintParameterClosure,
    __vs: *const VariantCompareOperationHint,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = (*__vs).index();
    match on {
        0 => {
            // New line required
            __invoke_print_embedded_hint_parameter_closure(
                __visitor,
                (*__variant::__get_alt_variant_3::<
                    monostate,
                    CompareOperationHint,
                    BinaryOperationHint,
                    CopyAssignmentTriviallyAvailable<
                        TraitsMonostateCompareOperationHint,
                        BaseMonostateCompareOperationHint,
                    >,
                    0,
                    monostate,
                >(__vs))
                .__value,
            );
        }
        1 => {
            // New line required
            __invoke::<PrintEmbeddedHintParameterClosure, CompareOperationHint, CompareOperationHint, 0, 0, ()>(
                __visitor,
                (*__variant::__get_alt_variant_3::<
                    monostate,
                    CompareOperationHint,
                    BinaryOperationHint,
                    CopyAssignmentTriviallyAvailable<
                        TraitsMonostateCompareOperationHint,
                        BaseMonostateCompareOperationHint,
                    >,
                    1,
                    CompareOperationHint,
                >(__vs))
                .__value,
            );
        }
        2 => {
            // New line required
            __invoke::<PrintEmbeddedHintParameterClosure, BinaryOperationHint, BinaryOperationHint, 0, 0, ()>(
                __visitor,
                (*__variant::__get_alt_variant_3::<
                    monostate,
                    CompareOperationHint,
                    BinaryOperationHint,
                    CopyAssignmentTriviallyAvailable<
                        TraitsMonostateCompareOperationHint,
                        BaseMonostateCompareOperationHint,
                    >,
                    2,
                    BinaryOperationHint,
                >(__vs))
                .__value,
            );
        }
        _ => {
            match on {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn visit_val_type<_Visitor: Copy>(__visitor: *mut _Visitor, __vs: *const ValType)
where
    _Visitor:
        js_operator::Call<*const NumType, NumType, 0, 0, ()> + js_operator::Call<*const RefType, RefType, 0, 0, ()>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantRefType::index(&raw const (*__vs).base);
    match on {
        0 => {
            // New line required
            __invoke::<_Visitor, *const NumType, NumType, 0, 0, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_val_type::<0, NumType>(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __invoke::<_Visitor, *const RefType, RefType, 0, 0, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_val_type::<1, RefType>(__vs)).__value,
            );
        }
        _ => {
            match on {
                2 => {}
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn visit_function_type<_Visitor: Copy>(__visitor: *mut _Visitor, __vs: *const VariantStructType)
where
    _Visitor: js_operator::Call<*const FunctionType, FunctionType, 0, 0, ()>
        + js_operator::Call<*const StructType, StructType, 0, 0, ()>
        + js_operator::Call<*const ArrayType, ArrayType, 0, 0, ()>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantStructType::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke::<_Visitor, *const FunctionType, FunctionType, 0, 0, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_function_type_variant::<0, FunctionType>(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __invoke::<_Visitor, *const StructType, StructType, 0, 0, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_function_type_variant::<1, StructType>(__vs)).__value,
            );
        }
        2 => {
            // New line required
            __invoke::<_Visitor, *const ArrayType, ArrayType, 0, 0, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_function_type_variant::<2, ArrayType>(__vs)).__value,
            );
        }
        _ => {
            match on {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn visit<_Visitor: Copy, const N: usize, const M: usize>(
    __visitor: *mut _Visitor,
    __vs: *mut VariantStructType,
) where
    _Visitor: js_operator::Call<*mut FunctionType, FunctionType, 0, 0, ()>
        + js_operator::Call<*mut StructType, StructType, 0, N, ()>
        + js_operator::Call<*mut ArrayType, ArrayType, 0, M, ()>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantStructType::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke::<_Visitor, *mut FunctionType, FunctionType, 0, 0, ()>(
                __visitor,
                &raw mut (*__variant::__get_alt_function_type_variant_ref(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __invoke::<_Visitor, *mut StructType, StructType, 0, N, ()>(
                __visitor,
                &raw mut (*__variant::__get_alt_variant_ref_3::<
                    FunctionType,
                    StructType,
                    ArrayType,
                    UnionFunctionType,
                    1,
                    StructType,
                    *mut UnionStructType,
                    0,
                    (),
                    (),
                >(__vs))
                .__value,
            );
        }
        2 => {
            // New line required
            __invoke::<_Visitor, *mut ArrayType, ArrayType, 0, M, ()>(
                __visitor,
                &raw mut (*__variant::__get_alt_variant_ref_3::<
                    FunctionType,
                    StructType,
                    ArrayType,
                    UnionFunctionType,
                    2,
                    ArrayType,
                    *mut UnionStructType,
                    0,
                    (),
                    (),
                >(__vs))
                .__value,
            );
        }
        _ => {
            match on {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}

#[cfg(feature = "unittests")]
pub trait Visit: Sized {
    unsafe fn visit(__visitor: Self, __vs: *const VariantUsize);
}

#[cfg(feature = "unittests")]
impl Visit for *mut BinaryOutputVisitor {
    #[inline(always)]
    unsafe fn visit(__visitor: Self, __vs: *const VariantUsize) { visit_binary_output_visitor(__visitor, __vs) }
}

#[cfg(feature = "unittests")]
impl Visit for *mut OutputVisitor {
    #[inline(always)]
    unsafe fn visit(__visitor: Self, __vs: *const VariantUsize) { visit_output_visitor(__visitor, __vs) }
}
