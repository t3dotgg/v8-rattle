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

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::{memory, type_traits};
use crate::lib::functional::{EqualToVoid, not_equal_to};
use crate::lib::fwd::VARIANT_NPOS;
use crate::lib::list::{CreateNode, DeleteNode, __list_imp, list};
use crate::lib::memory::{
    ConstructAtChunkSourceChunk, ConstructAtCopyAssignable, ConstructInPlaceIndexTCopyableAny, DestroyAt, NewWithArg,
    NewWithInPlaceIndexT, NewWithInPlaceIndexTAndArgs, NewWithInPlaceIndexTAndArgsI8, NewWithIsolate,
    __construct_at_in_place_index_t, __construct_at_union, __construct_at_with_2_args, __construct_at_with_2_args_3,
    allocator, default_delete, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::ParsedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::ParsedZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err,
Ok};
use crate::lib::tuple::{TupleList, tuple_13};
use crate::lib::type_traits::{
    CallWith2Alts, CallWithRhsAlt, CallWithT1, __invoke_convert_to_bool, __invoke_convert_to_bool_value_visitor,
};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t, pair};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::js_operator::PrintEmbeddedHintParameterClosure;
use crate::src::compiler::turboshaft::index::{Float32, OpIndex, V, Word, Word32, Word64};
use crate::src::compiler::turboshaft::operation_matcher::{OptionMatchWildcard, ValueMatchWildcard, ValueMatchWildcardWord};
use crate::src::compiler::turboshaft::operations::{ChangeOpAssumption, ChangeOpKind, EqWithLhs, WordBinopOpKind};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::copies::lib::type_traits::__invoke_print_embedded_hint_parameter_closure;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::heap::spaces::{ConstLargePageIterator, ConstPageIterator};
use crate::src::logging::counters::{HistogramUpdate, StatsCounterUpdate, TimedHistogramUpdate};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::wasm::value_type::{GenericKind, ValueKind};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::Index;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::marker::PhantomData;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "unittests")]
use crate::lib::tuple::TupleI8Variant;
#[cfg(feature = "unittests")]
use crate::lib::type_traits::{
    __invoke_generic_assign_closure, __invoke_generic_construct_closure, __invoke_generic_construct_closure_2,
    __invoke_generic_construct_closure_3, __invoke_generic_construct_closure_4,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleVariant,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::utility::IN_PLACE_INDEX;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{
    TraitsF64, UnionCopyableAny0, UnionFunctionType, UnionMonostateAvailable, UnionUsize, visit_binary_output_visitor,
    visit_output_visitor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FunctionType, NumType, RefType, StructType, ValType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{
    BinaryOutputVisitor, IRObject, OutputVisitor, Visit,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::{ExitCodeT, SignalT};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{TupleListList, TupleTuple, tuple_1_3};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::EmplaceElementOfImplCorpusType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct monostate {
    pub _empty: u8,
}

#[inline]
pub unsafe fn eq(p1: monostate, p2: monostate) -> bool { true }

rt::forward!(monostate as EqWithLhs: eq(p1: Self, p2: Self) -> bool = eq);

/// Light N-dimensional array of function pointers. Used in place of std::array to avoid
/// adding a dependency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __farray<_Tp, const SIZE: usize> {
    pub __buf: [_Tp; SIZE],
}

pub type __farray_2 = __farray<
    Option<
        unsafe fn(
            *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
            *const __base<UnionI32Available>,
            *const __base<UnionI32Available>,
        ) -> bool,
    >,
    2,
>;

pub type __farray_3 = __farray<
    Option<
        unsafe fn(
            *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
            *const __base<UnionMonostateTriviallyAvailable>,
            *const __base<UnionMonostateTriviallyAvailable>,
        ) -> bool,
    >,
    3,
>;

pub type __farray_2_2 = __farray<
    Option<
        unsafe fn(
            *mut __value_visitor<__convert_to_bool<not_equal_to>>,
            *const __base<UnionI32Available>,
            *const __base<UnionI32Available>,
        ) -> bool,
    >,
    2,
>;

#[cfg(feature = "unittests")]
pub type __farray_3_2 = __farray<
    Option<
        unsafe fn(*mut DestroyClosure<TraitsString>, *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __farray_4 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsI8U8>, *mut __base<UnionAvailable<UnionI8VariantU8, 0>>)>, 4>;

#[cfg(feature = "unittests")]
pub type __farray_4_2 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsI8U16>, *mut __base<UnionAvailable<UnionI8VariantU16, 0>>)>, 4>;

pub type __farray_2_3 =
    __farray<Option<unsafe fn(*mut DestroyClosure<__traits_2<i32, string>>, *mut __base<UnionI32Available>)>, 2>;

#[cfg(feature = "unittests")]
pub type __farray_3_3 = __farray<
    Option<
        unsafe fn(*mut DestroyClosure<TraitsASTNode>, *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __farray_5 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsF64>, *mut __base<UnionMonostateAvailable>)>, 5>;

#[cfg(feature = "unittests")]
pub type __farray_3_4 = __farray<
    Option<
        unsafe fn(
            *mut DestroyClosure<TraitsElementOfImplCorpusTypeVariant>,
            *mut __base<UnionElementOfImplCorpusTypeList>,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __farray_2_4 = __farray<
    Option<unsafe fn(*mut DestroyClosure<__traits_2<TupleVariant, TupleVariant>>, *mut __base<UnionTupleList>)>,
    2,
>;

pub type __farray_2_5 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsDuration>, *mut __base<UnionDuration>)>, 2>;

pub type __farray_2_6 = __farray<Option<unsafe fn(*mut DestroyClosure<TraitsInstant>, *mut __base<UnionInstant>)>, 2>;

pub type __farray_2_7 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsParsedDate>, *mut __base<UnionParsedDate>)>, 2>;

pub type __farray_2_8 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsParsedDateTime>, *mut __base<UnionParsedDateTime>)>, 2>;

pub type __farray_2_9 = __farray<
    Option<unsafe fn(*mut DestroyClosure<TraitsParsedZonedDateTime>, *mut __base<UnionParsedZonedDateTime>)>,
    2,
>;

pub type __farray_2_10 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsPlainDate>, *mut __base<UnionPlainDate>)>, 2>;

pub type __farray_2_11 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsPlainDateTime>, *mut __base<UnionPlainDateTime>)>, 2>;

pub type __farray_2_12 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsPlainMonthDay>, *mut __base<UnionPlainMonthDay>)>, 2>;

pub type __farray_2_13 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsPlainTime>, *mut __base<UnionPlainTime>)>, 2>;

pub type __farray_2_14 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsPlainYearMonth>, *mut __base<UnionPlainYearMonth>)>, 2>;

pub type __farray_2_15 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsProvider>, *mut __base<UnionProvider>)>, 2>;

pub type __farray_2_16 =
    __farray<Option<unsafe fn(*mut DestroyClosure<TraitsZonedDateTime>, *mut __base<UnionZonedDateTime>)>, 2>;

#[cfg(feature = "unittests")]
pub type __farray_3_5 = __farray<
    Option<
        unsafe fn(*mut DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>, *mut __base<UnionFunctionType>),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __farray_3_6 = __farray<
    Option<
        unsafe fn(
            *mut GenericConstructClosureCopyableAnyList,
            *const __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __farray_4_3 =
    __farray<Option<unsafe fn(*mut GenericConstructClosureU8, *const __base<UnionAvailable<UnionI8VariantU8, 0>>)>, 4>;

#[cfg(feature = "unittests")]
pub type __farray_4_4 = __farray<
    Option<unsafe fn(*mut GenericConstructClosureU16, *const __base<UnionAvailable<UnionI8VariantU16, 0>>)>,
    4,
>;

#[cfg(feature = "unittests")]
pub type __farray_3_7 = __farray<
    Option<
        unsafe fn(
            *mut GenericConstructClosureRegexpDFAEdge,
            *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __farray_3_8 = __farray<
    Option<
        unsafe fn(
            *mut GenericConstructClosureCopyableAnyTuple,
            *mut __base<UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __farray_4_5 =
    __farray<Option<unsafe fn(*mut GenericConstructClosureI8U8, *mut __base<UnionAvailable<UnionI8VariantU8, 0>>)>, 4>;

#[cfg(feature = "unittests")]
pub type __farray_4_6 = __farray<
    Option<unsafe fn(*mut GenericConstructClosureI8U16, *mut __base<UnionAvailable<UnionI8VariantU16, 0>>)>,
    4,
>;

#[cfg(feature = "unittests")]
pub type __farray_3_9 = __farray<
    Option<
        unsafe fn(
            *mut GenericConstructClosureRegexpDFAEdgeVector,
            *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __farray_3_10 = __farray<
    Option<
        unsafe fn(
            *mut GenericAssignClosureMonostateCopyAssignment,
            *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            *const __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __farray_3_11 = __farray<
    Option<
        unsafe fn(
            *mut GenericAssignClosureMonostateMoveAssignment,
            *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
            *mut __base<UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __farray_3_12 = __farray<
    Option<
        unsafe fn(
            *mut GenericAssignClosureFunctionType,
            *mut __base<UnionFunctionType>,
            *mut __base<UnionFunctionType>,
        ),
    >,
    3,
>;

impl<T: Copy, const SIZE: usize> __farray<Option<T>, SIZE> {
    #[inline]
    pub unsafe fn index(&self, __n: usize) -> Ptr<Option<T>> { self.__buf.p().cast::<Option<T>>().add(__n) }
}

#[inline]
pub unsafe fn __throw_bad_variant_access(__msg: Ptr<i8>) -> ! {
    __libcpp_verbose_abort(c"bad_variant_access was thrown in -fno-exceptions mode: %s".as_ptr(), __msg.raw())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __valueless_t {
    pub _empty: u8,
}

pub type Trait = i32;
pub mod trait_ {
    pub const TRIVIALLY_AVAILABLE: i32 = 0;
    pub const AVAILABLE: i32 = 1;
    pub const UNAVAILABLE: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_2<_Types0, _Types1> {
    pub _empty: u8,
    pub _of: PhantomData<(_Types0, _Types1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits<_Types0, _Types1, _Types2, _Types3> {
    pub _empty: u8,
    pub _of: PhantomData<(_Types0, _Types1, _Types2, _Types3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_3<_Types0, _Types1, _Types2> {
    pub _empty: u8,
    pub _of: PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type TraitsString = __traits_3<
    CopyableAny,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

pub type TraitsElementOfImplCorpusType =
    __traits_3<ElementOfImplCorpusType, ElementOfImplCorpusType, tuple_13<ElementOfImplCorpusType, u8, bool>>;

#[cfg(feature = "unittests")]
pub type TraitsI8U8 = __traits<
    ElementOfImplCorpusType,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    list<TupleI8, allocator<TupleI8>>,
    vector<u8, allocator<u8>>,
>;

#[cfg(feature = "unittests")]
pub type TraitsI8U16 = __traits<
    ElementOfImplCorpusType,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    list<TupleI8, allocator<TupleI8>>,
    vector<u16, allocator<u16>>,
>;

#[cfg(feature = "unittests")]
pub type TraitsASTNode =
    __traits_3<monostate, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, vector<ASTNode, allocator<ASTNode>>>;

#[cfg(feature = "unittests")]
pub type TraitsElementOfImplCorpusTypeVariant = __traits_3<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    TupleElementOfImplCorpusTypeTuple,
>;

pub type TraitsDuration = __traits_2<Ok<unique_ptr<Duration, default_delete<Duration>>>, Err<TemporalError>>;

pub type TraitsInstant = __traits_2<Ok<unique_ptr<Instant, default_delete<Instant>>>, Err<TemporalError>>;

pub type TraitsParsedDate = __traits_2<Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>>, Err<TemporalError>>;

pub type TraitsParsedDateTime =
    __traits_2<Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>, Err<TemporalError>>;

pub type TraitsParsedZonedDateTime =
    __traits_2<Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>, Err<TemporalError>>;

pub type TraitsPlainDate = __traits_2<Ok<unique_ptr<PlainDate, default_delete<PlainDate>>>, Err<TemporalError>>;

pub type TraitsPlainDateTime =
    __traits_2<Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>, Err<TemporalError>>;

pub type TraitsPlainMonthDay =
    __traits_2<Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>, Err<TemporalError>>;

pub type TraitsPlainTime = __traits_2<Ok<unique_ptr<PlainTime, default_delete<PlainTime>>>, Err<TemporalError>>;

pub type TraitsPlainYearMonth =
    __traits_2<Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>, Err<TemporalError>>;

pub type TraitsProvider = __traits_2<Ok<unique_ptr<Provider, default_delete<Provider>>>, Err<monostate>>;

pub type TraitsZonedDateTime =
    __traits_2<Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>, Err<TemporalError>>;

pub type TraitsOpIndexF32 = __traits<ValueMatchWildcard<Float32>, OpIndex, Ptr<OpIndex>, f32>;

pub type TraitsOpIndexU32 = __traits<ValueMatchWildcard<Word32>, OpIndex, Ptr<OpIndex>, u32>;

pub type TraitsOpIndexUsize = __traits<ValueMatchWildcard<Word64>, OpIndex, Ptr<OpIndex>, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessUnion {
    pub _empty: u8,
}

impl AccessUnion {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_10(__v: Ptr<UnionCopyableAny0>, p2: in_place_index_t<0>) -> Ptr<__alt<0, CopyableAny>> {
        __v.__head.p()
    }

    #[inline]
    pub unsafe fn __get_alt_6<T: Copy, const N: usize, U: Copy>(
        __v: Ptr<UnionAvailable<T, N, U>>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<N, U>> {
        __v.__head()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_union(
        __v: Ptr<UnionMonostateAvailable>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<0, monostate>> {
        __v.__head()
    }

    #[inline]
    pub unsafe fn __get_alt<const N: usize, const M: usize, T: Copy, U: Copy>(
        __v: Ptr<UnionAvailable_2<N, M, T, U>>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<M, T>> {
        __v.__head()
    }

    #[inline]
    pub unsafe fn __get_alt_4<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: Ptr<__union<N, T, U, M, K>>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<N, T>> {
        __v.__head.p()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_11(__v: Ptr<UnionFunctionType>, p2: in_place_index_t<0>) -> Ptr<__alt<0, FunctionType>> {
        __v.__head.p()
    }

    #[inline]
    pub unsafe fn __get_alt_7<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__union_1<T, U, V>>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<1, T>> {
        __v.__head.p()
    }

    #[inline]
    pub unsafe fn __get_alt_3<const N: usize, T: Copy, const M: usize>(
        __v: Ptr<UnionAvailable_3<N, T, M>>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<N, T>> {
        __v.__head.p()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_12(__v: Ptr<UnionUsize>, p2: in_place_index_t<0>) -> Ptr<__alt<1, usize>> { __v.__head() }

    #[inline]
    pub unsafe fn __get_alt_5<T: Copy, const N: usize, U: Copy>(
        __v: Ptr<UnionTriviallyAvailable_2<T, N, U>>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<N, U>> {
        __v.__head()
    }

    #[inline]
    pub unsafe fn __get_alt_8(
        __v: Ptr<__union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<0, ElementOfImplCorpusType>> {
        __v.__head()
    }

    #[inline]
    pub unsafe fn __get_alt_9<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: Ptr<UnionTriviallyAvailable<N, T, U, M, K>>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<N, T>> {
        __v.__head.p()
    }

    #[inline]
    pub unsafe fn __get_alt_2<const N: usize, T: Copy, const M: usize>(
        __v: Ptr<UnionTriviallyAvailable_3<N, T, M>>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<N, T>> {
        __v.__head.p()
    }

    #[inline]
    pub unsafe fn __get_alt_13(__v: Ptr<UnionProvider>, p2: in_place_index_t<0>) -> Ptr<AltProvider> { __v.__head.p() }

    #[inline]
    pub unsafe fn __get_alt_union_move<T: Copy>(
        __v: Ptr<UnionOk<Ok<T>>>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<0, Ok<T>>> {
        __v.__head()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1_7(__v: Ptr<UnionCopyableAny0>, p2: in_place_index_t<1>) -> Ptr<__alt<1, CopyableAny>> {
        Self::__get_alt_7::<CopyableAny, CopyableAny, CopyableAny>(__v.__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_7(__v: Ptr<UnionCopyableAny0>, p2: in_place_index_t<2>) -> Ptr<__alt<2, CopyableAny>> {
        Self::__get_alt_1_6::<CopyableAny, CopyableAny, CopyableAny>(__v.__tail(), IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_3(__v: Ptr<UnionCopyableAny0>, p2: in_place_index_t<3>) -> Ptr<__alt<3, CopyableAny>> {
        Self::__get_alt_2_4::<CopyableAny, CopyableAny, CopyableAny>(__v.__tail(), IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_1<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy>(
        __v: Ptr<UnionAvailable<T, N, U>>,
        p2: in_place_index_t<1>,
    ) -> Ptr<__alt<M, V>>
    where
        Self: GetAltUnion<T, M, V, W>,
    {
        <Self as GetAltUnion<T, M, V, W>>::__get_alt(__v.__tail.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_3<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy>(
        __v: Ptr<UnionAvailable<T, N, U>>,
        p2: in_place_index_t<2>,
    ) -> Ptr<__alt<M, V>>
    where
        Self: GetAltUnion_2<T, M, V, W, ()>,
    {
        <Self as GetAltUnion_2<T, M, V, W, ()>>::__get_alt(__v.__tail.p(), IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_2<T: Copy>(
        __v: Ptr<
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
        >,
        p2: in_place_index_t<3>,
    ) -> Ptr<__alt<3, vector<T, allocator<T>>>> {
        Self::__get_alt_2_4(__v.__tail.p(), IN_PLACE_INDEX_2)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1_8(__v: Ptr<UnionMonostateAvailable>, p2: in_place_index_t<1>) -> Ptr<__alt<1, usize>> {
        Self::__get_alt_12(__v.__tail.p(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_8(__v: Ptr<UnionMonostateAvailable>, p2: in_place_index_t<2>) -> Ptr<__alt<2, f64>> {
        Self::__get_alt_1_10(__v.__tail.p(), IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_4<T: Copy>(
        __v: Ptr<UnionMonostateAvailable>,
        p2: in_place_index_t<3>,
    ) -> Ptr<__alt<3, string>> {
        Self::__get_alt_2_10::<T>(__v.__tail.p(), IN_PLACE_INDEX_2)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_4_2<T: Copy>(
        __v: Ptr<UnionMonostateAvailable>,
        p2: in_place_index_t<4>,
    ) -> Ptr<AltIRObject> {
        Self::__get_alt_3_5::<T>(__v.__tail.p(), IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_14<const N: usize, const M: usize, T: Copy, U: Copy, const K: usize, V: Copy, W: Copy>(
        __v: Ptr<UnionAvailable_2<N, M, T, U>>,
        p2: in_place_index_t<1>,
    ) -> Ptr<__alt<K, V>>
    where
        Self: GetAltUnion<U, K, V, W>,
    {
        <Self as GetAltUnion<U, K, V, W>>::__get_alt(__v.__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_6<T: Copy>(
        __v: Ptr<UnionElementOfImplCorpusTypeList>,
        p2: in_place_index_t<2>,
    ) -> Ptr<__alt<2, TupleElementOfImplCorpusTypeTuple>> {
        Self::__get_alt_1::<
            UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>,
            1,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            2,
            TupleElementOfImplCorpusTypeTuple,
            T,
        >(__v.__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: Ptr<__union<N, T, U, M, K>>,
        p2: in_place_index_t<1>,
    ) -> Ptr<__alt<M, U>> {
        Self::__get_alt_3::<M, U, K>(__v.__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1_9(__v: Ptr<UnionFunctionType>, p2: in_place_index_t<1>) -> Ptr<__alt<1, StructType>> {
        Self::__get_alt::<4, 1, StructType, UnionAvailable_3<2, ArrayType, 3>>(__v.__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_9<T: Copy>(
        __v: Ptr<UnionFunctionType>,
        p2: in_place_index_t<2>,
    ) -> Ptr<__alt<2, ArrayType>> {
        Self::__get_alt_14::<4, 1, StructType, UnionAvailable_3<2, ArrayType, 3>, 2, ArrayType, T>(
            __v.__tail(),
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_6<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__union_1<T, U, V>>,
        p2: in_place_index_t<1>,
    ) -> Ptr<__alt<2, U>> {
        Self::__get_alt_4::<2, U, V, 3, 4>(__v.__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_4<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__union_1<T, U, V>>,
        p2: in_place_index_t<2>,
    ) -> Ptr<__alt<3, V>> {
        Self::__get_alt_1_3::<2, U, V, 3, 4>(__v.__tail(), IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1_10(__v: Ptr<UnionUsize>, p2: in_place_index_t<1>) -> Ptr<__alt<2, f64>> {
        Self::__get_alt_6(__v.__tail.p(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_10<T: Copy>(__v: Ptr<UnionUsize>, p2: in_place_index_t<2>) -> Ptr<__alt<3, string>> {
        Self::__get_alt_1::<_, _, _, 3, string, T>(__v.__tail.p(), IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_5<T: Copy>(__v: Ptr<UnionUsize>, p2: in_place_index_t<3>) -> Ptr<AltIRObject> {
        Self::__get_alt_2_3::<_, _, _, 4, vector<IRObject, allocator<IRObject>>, T>(__v.__tail.p(), IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy>(
        __v: Ptr<UnionTriviallyAvailable_2<T, N, U>>,
        p2: in_place_index_t<1>,
    ) -> Ptr<__alt<M, V>>
    where
        Self: GetAltUnion<T, M, V, W>,
    {
        <Self as GetAltUnion<T, M, V, W>>::__get_alt(__v.__tail.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_2<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__union_0<T, U, V>>,
        p2: in_place_index_t<1>,
    ) -> Ptr<__alt<1, U>> {
        Self::__get_alt_5(__v.__tail.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<__union_0<T, U, V>>,
        p2: in_place_index_t<2>,
    ) -> Ptr<__alt<2, W>>
    where
        Self: GetAltUnion<T, 2, W, Ptr<T>>,
    {
        Self::__get_alt_1_4::<_, _, _, 2, W, Ptr<T>>(__v.__tail.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: Ptr<UnionTriviallyAvailable<N, T, U, M, K>>,
        p2: in_place_index_t<1>,
    ) -> Ptr<__alt<M, U>> {
        Self::__get_alt_2::<M, U, K>(__v.__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_5<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
        V: Copy,
    >(
        __v: Ptr<UnionTriviallyAvailable_2<UnionTriviallyAvailable<N, T, U, M, K>, L, V>>,
        p2: in_place_index_t<2>,
    ) -> Ptr<__alt<M, U>> {
        Self::__get_alt_1_5(__v.__tail.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_move<T: Copy>(
        __v: Ptr<UnionOk<Ok<T>>>,
        p2: in_place_index_t<1>,
    ) -> Ptr<__alt<1, Err<TemporalError>>> {
        Self::__get_alt_2::<1, Err<TemporalError>, 2>(__v.__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_3_union<T: Copy, U: Copy>(
        __v: Ptr<__union_0<UnionTriviallyAvailable<2, Ptr<OpIndex>, T, 3, 4>, OpIndex, ValueMatchWildcard<U>>>,
        p2: in_place_index_t<3>,
    ) -> Ptr<__alt<3, T>> {
        Self::__get_alt_2_5(__v.__tail.p(), IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_union_2(
        __v: Ptr<UnionMonostateTriviallyAvailable>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<0, monostate>> {
        __v.__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_3(
        __v: Ptr<UnionCompareOperationHint>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<1, CompareOperationHint>> {
        __v.__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_4(
        __v: Ptr<UnionBinaryOperationHint>,
        p2: in_place_index_t<0>,
    ) -> Ptr<__alt<2, BinaryOperationHint>> {
        __v.__head()
    }

    #[inline]
    pub unsafe fn __get_alt_1_union(
        __v: Ptr<UnionMonostateTriviallyAvailable>,
        p2: in_place_index_t<1>,
    ) -> Ptr<__alt<1, CompareOperationHint>> {
        Self::__get_alt_union_3(__v.__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union(
        __v: Ptr<UnionMonostateTriviallyAvailable>,
        p2: in_place_index_t<2>,
    ) -> Ptr<__alt<2, BinaryOperationHint>> {
        Self::__get_alt_1_union_2(__v.__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_2(
        __v: Ptr<UnionCompareOperationHint>,
        p2: in_place_index_t<1>,
    ) -> Ptr<__alt<2, BinaryOperationHint>> {
        Self::__get_alt_union_4(__v.__tail(), IN_PLACE_INDEX_0)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnion<UnionCopyableAny0, 0, CopyableAny, T> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionCopyableAny0>, p2: in_place_index_t<0>) -> Ptr<__alt<0, CopyableAny>> {
        AccessUnion::__get_alt_10(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, V: Copy> GetAltUnion<UnionAvailable<T, N, U>, N, U, V> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionAvailable<T, N, U>>, p2: in_place_index_t<0>) -> Ptr<__alt<N, U>> {
        AccessUnion::__get_alt_6::<T, N, U>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnion<UnionMonostateAvailable, 0, monostate, T> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionMonostateAvailable>, p2: in_place_index_t<0>) -> Ptr<__alt<0, monostate>> {
        AccessUnion::__get_alt_union(__v, p2)
    }
}

impl<const N: usize, const M: usize, T: Copy, U: Copy, V: Copy> GetAltUnion<UnionAvailable_2<N, M, T, U>, M, T, V>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionAvailable_2<N, M, T, U>>, p2: in_place_index_t<0>) -> Ptr<__alt<M, T>> {
        AccessUnion::__get_alt::<N, M, T, U>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAltUnion<__union<N, T, U, M, K>, N, T, V> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__union<N, T, U, M, K>>, p2: in_place_index_t<0>) -> Ptr<__alt<N, T>> {
        AccessUnion::__get_alt_4::<N, T, U, M, K>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnion<UnionFunctionType, 0, FunctionType, T> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionFunctionType>, p2: in_place_index_t<0>) -> Ptr<__alt<0, FunctionType>> {
        AccessUnion::__get_alt_11(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> GetAltUnion<__union_1<T, U, V>, 1, T, W> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__union_1<T, U, V>>, p2: in_place_index_t<0>) -> Ptr<__alt<1, T>> {
        AccessUnion::__get_alt_7::<T, U, V>(__v, p2)
    }
}

impl<const N: usize, T: Copy, const M: usize, U: Copy> GetAltUnion<UnionAvailable_3<N, T, M>, N, T, U> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionAvailable_3<N, T, M>>, p2: in_place_index_t<0>) -> Ptr<__alt<N, T>> {
        AccessUnion::__get_alt_3::<N, T, M>(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, V: Copy> GetAltUnion<UnionTriviallyAvailable_2<T, N, U>, N, U, V>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionTriviallyAvailable_2<T, N, U>>, p2: in_place_index_t<0>) -> Ptr<__alt<N, U>> {
        AccessUnion::__get_alt_5::<T, N, U>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAltUnion<UnionTriviallyAvailable<N, T, U, M, K>, N, T, Ptr<UnionTriviallyAvailable<N, T, U, M, K>>>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionTriviallyAvailable<N, T, U, M, K>>, p2: in_place_index_t<0>) -> Ptr<__alt<N, T>> {
        AccessUnion::__get_alt_9::<N, T, U, M, K>(__v, p2)
    }
}

rt::forward!(AccessUnion as GetAltUnion<UnionMonostateTriviallyAvailable, 0, monostate, Ptr<UnionMonostateTriviallyAvailable>>: __get_alt(__v: Ptr<UnionMonostateTriviallyAvailable>, p2: in_place_index_t<0>) -> Ptr<__alt<0, monostate>> = Self::__get_alt_union_2);

impl<const N: usize, T: Copy, const M: usize, U: Copy> GetAltUnion<UnionTriviallyAvailable_3<N, T, M>, N, T, U>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionTriviallyAvailable_3<N, T, M>>, p2: in_place_index_t<0>) -> Ptr<__alt<N, T>> {
        AccessUnion::__get_alt_2::<N, T, M>(__v, p2)
    }
}

impl<T: Copy> GetAltUnion<UnionProvider, 0, Ok<unique_ptr<Provider, default_delete<Provider>>>, T> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionProvider>, p2: in_place_index_t<0>) -> Ptr<AltProvider> {
        AccessUnion::__get_alt_13(__v, p2)
    }
}

impl<T: Copy> GetAltUnion<UnionOk<Ok<T>>, 0, Ok<T>, UnionOk<Ok<T>>> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionOk<Ok<T>>>, p2: in_place_index_t<0>) -> Ptr<__alt<0, Ok<T>>> {
        AccessUnion::__get_alt_union_move::<T>(__v, p2)
    }
}

pub trait GetAltUnion<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: Ptr<T>, p2: in_place_index_t<0>) -> Ptr<__alt<N, U>>;
}

pub trait GetAltUnion_2<T, const N: usize, U, _Vp, V>: Sized {
    unsafe fn __get_alt(__v: Ptr<T>, p2: in_place_index_t<1>) -> Ptr<__alt<N, U>>;
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnion_2<UnionCopyableAny0, 1, CopyableAny, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionCopyableAny0>, p2: in_place_index_t<1>) -> Ptr<__alt<1, CopyableAny>> {
        AccessUnion::__get_alt_1_7(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnion_3<UnionCopyableAny0, 2, CopyableAny, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionCopyableAny0>, p2: in_place_index_t<2>) -> Ptr<__alt<2, CopyableAny>> {
        AccessUnion::__get_alt_2_7(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnion_4<UnionCopyableAny0, CopyableAny, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionCopyableAny0>, p2: in_place_index_t<3>) -> Ptr<__alt<3, CopyableAny>> {
        AccessUnion::__get_alt_3_3(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy, W_2: Copy>
    GetAltUnion_2<UnionAvailable<T, N, U>, M, V, W, W_2> for AccessUnion
where
    Self: GetAltUnion<T, M, V, W_2>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionAvailable<T, N, U>>, p2: in_place_index_t<1>) -> Ptr<__alt<M, V>> {
        AccessUnion::__get_alt_1::<T, N, U, M, V, W_2>(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy, W_2: Copy>
    GetAltUnion_3<UnionAvailable<T, N, U>, M, V, W, W_2> for AccessUnion
where
    Self: GetAltUnion_2<T, M, V, W_2, ()>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionAvailable<T, N, U>>, p2: in_place_index_t<2>) -> Ptr<__alt<M, V>> {
        AccessUnion::__get_alt_2_3::<T, N, U, M, V, W_2>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    GetAltUnion_4<
        UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >,
        vector<T, allocator<T>>,
        U,
        (),
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
        >,
        p2: in_place_index_t<3>,
    ) -> Ptr<__alt<3, vector<T, allocator<T>>>> {
        AccessUnion::__get_alt_3_2::<T>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnion_2<UnionMonostateAvailable, 1, usize, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionMonostateAvailable>, p2: in_place_index_t<1>) -> Ptr<__alt<1, usize>> {
        AccessUnion::__get_alt_1_8(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnion_3<UnionMonostateAvailable, 2, f64, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionMonostateAvailable>, p2: in_place_index_t<2>) -> Ptr<__alt<2, f64>> {
        AccessUnion::__get_alt_2_8(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy> GetAltUnion_4<UnionMonostateAvailable, string, T, T_2> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionMonostateAvailable>, p2: in_place_index_t<3>) -> Ptr<__alt<3, string>> {
        AccessUnion::__get_alt_3_4::<T_2>(__v, p2)
    }
}

impl<const N: usize, const M: usize, T: Copy, U: Copy, const K: usize, V: Copy, W: Copy, W_2: Copy>
    GetAltUnion_2<UnionAvailable_2<N, M, T, U>, K, V, W, W_2> for AccessUnion
where
    Self: GetAltUnion<U, K, V, W_2>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionAvailable_2<N, M, T, U>>, p2: in_place_index_t<1>) -> Ptr<__alt<K, V>> {
        AccessUnion::__get_alt_14::<N, M, T, U, K, V, W_2>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy> GetAltUnion_3<UnionElementOfImplCorpusTypeList, 2, TupleElementOfImplCorpusTypeTuple, T, T_2>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<UnionElementOfImplCorpusTypeList>,
        p2: in_place_index_t<2>,
    ) -> Ptr<__alt<2, TupleElementOfImplCorpusTypeTuple>> {
        AccessUnion::__get_alt_2_6::<T_2>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAltUnion_2<__union<N, T, U, M, K>, M, U, V, ()> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__union<N, T, U, M, K>>, p2: in_place_index_t<1>) -> Ptr<__alt<M, U>> {
        AccessUnion::__get_alt_1_3::<N, T, U, M, K>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnion_2<UnionFunctionType, 1, StructType, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionFunctionType>, p2: in_place_index_t<1>) -> Ptr<__alt<1, StructType>> {
        AccessUnion::__get_alt_1_9(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy> GetAltUnion_3<UnionFunctionType, 2, ArrayType, T, T_2> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionFunctionType>, p2: in_place_index_t<2>) -> Ptr<__alt<2, ArrayType>> {
        AccessUnion::__get_alt_2_9::<T_2>(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> GetAltUnion_2<__union_1<T, U, V>, 2, U, W, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__union_1<T, U, V>>, p2: in_place_index_t<1>) -> Ptr<__alt<2, U>> {
        AccessUnion::__get_alt_1_6::<T, U, V>(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy, W_2: Copy>
    GetAltUnion_2<UnionTriviallyAvailable_2<T, N, U>, M, V, W, W_2> for AccessUnion
where
    Self: GetAltUnion<T, M, V, W_2>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionTriviallyAvailable_2<T, N, U>>, p2: in_place_index_t<1>) -> Ptr<__alt<M, V>> {
        AccessUnion::__get_alt_1_4::<T, N, U, M, V, W_2>(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy> GetAltUnion_2<__union_0<T, U, V>, 1, U, Ptr<__union_0<T, U, V>>, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__union_0<T, U, V>>, p2: in_place_index_t<1>) -> Ptr<__alt<1, U>> {
        AccessUnion::__get_alt_1_2::<T, U, V>(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> GetAltUnion_3<__union_0<T, U, V>, 2, W, Ptr<__union_0<T, U, V>>, ()>
    for AccessUnion
where
    Self: GetAltUnion<T, 2, W, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__union_0<T, U, V>>, p2: in_place_index_t<2>) -> Ptr<__alt<2, W>> {
        AccessUnion::__get_alt_2_2::<T, U, V, W>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAltUnion_2<UnionTriviallyAvailable<N, T, U, M, K>, M, U, Ptr<UnionTriviallyAvailable<N, T, U, M, K>>, ()>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionTriviallyAvailable<N, T, U, M, K>>, p2: in_place_index_t<1>) -> Ptr<__alt<M, U>> {
        AccessUnion::__get_alt_1_5::<N, T, U, M, K>(__v, p2)
    }
}

rt::forward!(AccessUnion as GetAltUnion_2<UnionMonostateTriviallyAvailable, 1, CompareOperationHint, Ptr<UnionMonostateTriviallyAvailable>, ()>: __get_alt(__v: Ptr<UnionMonostateTriviallyAvailable>, p2: in_place_index_t<1>) -> Ptr<__alt<1, CompareOperationHint>> = Self::__get_alt_1_union);
rt::forward!(AccessUnion as GetAltUnion_3<UnionMonostateTriviallyAvailable, 2, BinaryOperationHint, Ptr<UnionMonostateTriviallyAvailable>, ()>: __get_alt(__v: Ptr<UnionMonostateTriviallyAvailable>, p2: in_place_index_t<2>) -> Ptr<__alt<2, BinaryOperationHint>> = Self::__get_alt_2_union);

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, const L: usize, V: Copy>
    GetAltUnion_3<
        UnionTriviallyAvailable_2<UnionTriviallyAvailable<N, T, U, M, K>, L, V>,
        M,
        U,
        Ptr<UnionTriviallyAvailable_2<UnionTriviallyAvailable<N, T, U, M, K>, L, V>>,
        (),
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<UnionTriviallyAvailable_2<UnionTriviallyAvailable<N, T, U, M, K>, L, V>>,
        p2: in_place_index_t<2>,
    ) -> Ptr<__alt<M, U>> {
        AccessUnion::__get_alt_2_5::<N, T, U, M, K, L, V>(__v, p2)
    }
}

impl<T: Copy> GetAltUnion_2<UnionOk<Ok<T>>, 1, Err<TemporalError>, UnionOk<Ok<T>>, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<UnionOk<Ok<T>>>, p2: in_place_index_t<1>) -> Ptr<__alt<1, Err<TemporalError>>> {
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
    pub unsafe fn __get_alt_0<T: Copy, U: Copy, V: Copy>(__v: Ptr<__base<T>>) -> Ptr<__alt<0, U>>
    where
        AccessUnion: GetAltUnion<T, 0, U, V>,
    {
        <AccessUnion as GetAltUnion<T, 0, U, V>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__impl<__copy_assignment_2<T, U>>>,
    ) -> Ptr<__alt<0, V>>
    where
        AccessUnion: GetAltUnion<U, 0, V, Ptr<U>>,
    {
        <AccessUnion as GetAltUnion<U, 0, V, Ptr<U>>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_4<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>,
    ) -> Ptr<__alt<0, V>>
    where
        AccessUnion: GetAltUnion<U, 0, V, Ptr<U>>,
    {
        <AccessUnion as GetAltUnion<U, 0, V, Ptr<U>>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_6(
        __v: Ptr<__impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>,
    ) -> Ptr<__alt<0, ElementOfImplCorpusType>> {
        AccessUnion::__get_alt_8(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_5<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>,
    ) -> Ptr<__alt<0, T>>
    where
        AccessUnion: GetAltUnion<V, 0, T, Ptr<V>>,
    {
        <AccessUnion as GetAltUnion<V, 0, T, Ptr<V>>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_2<T: Copy, const N: usize, U: Copy, V: Copy>(
        __v: Ptr<__impl<__copy_assignment<T, __copy_constructor<T, UnionAvailable_2<N, 0, U, V>>>>>,
    ) -> Ptr<__alt<0, U>> {
        AccessUnion::__get_alt(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_traits_0<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> Ptr<__alt<0, T>>
    where
        AccessUnion: GetAltUnion<V, 0, T, Ptr<V>>,
    {
        <AccessUnion as GetAltUnion<V, 0, T, Ptr<V>>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__assignment<T, __copy_constructor<T, U>>>,
    ) -> Ptr<__alt<0, V>>
    where
        AccessUnion: GetAltUnion<U, 0, V, Ptr<U>>,
    {
        <AccessUnion as GetAltUnion<U, 0, V, Ptr<U>>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_ok_0_2<T: Copy, U: Copy>(
        __v: Ptr<__impl<__copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>>>,
    ) -> Ptr<__alt<0, Ok<T>>>
    where
        AccessUnion: GetAltUnion<U, 0, Ok<T>, U>,
    {
        <AccessUnion as GetAltUnion<U, 0, Ok<T>, U>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_ok_0<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>>,
    ) -> Ptr<__alt<0, Ok<T>>>
    where
        AccessUnion: GetAltUnion<V, 0, Ok<T>, V>,
    {
        <AccessUnion as GetAltUnion<V, 0, Ok<T>, V>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1<T: Copy, U: Copy, V: Copy, W: Copy>(__v: Ptr<__base<T>>) -> Ptr<__alt<1, U>>
    where
        AccessUnion: GetAltUnion_2<T, 1, U, V, W>,
    {
        <AccessUnion as GetAltUnion_2<T, 1, U, V, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<__impl<__copy_assignment_2<T, U>>>,
    ) -> Ptr<__alt<1, V>>
    where
        AccessUnion: GetAltUnion_2<U, 1, V, Ptr<U>, W>,
    {
        <AccessUnion as GetAltUnion_2<U, 1, V, Ptr<U>, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>,
    ) -> Ptr<__alt<1, V>>
    where
        AccessUnion: GetAltUnion_2<U, 1, V, Ptr<U>, W>,
    {
        <AccessUnion as GetAltUnion_2<U, 1, V, Ptr<U>, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6(
        __v: Ptr<__impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>,
    ) -> Ptr<__alt<1, usize>> {
        AccessUnion::__get_alt_1_2(__v.__data.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<__impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>,
    ) -> Ptr<__alt<1, U>>
    where
        AccessUnion: GetAltUnion_2<V, 1, U, Ptr<V>, W>,
    {
        <AccessUnion as GetAltUnion_2<V, 1, U, Ptr<V>, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_2<T: Copy, const N: usize, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: Ptr<__impl<__copy_assignment<T, __copy_constructor<T, UnionAvailable_2<N, 0, U, V>>>>>,
    ) -> Ptr<__alt<1, W>>
    where
        AccessUnion: GetAltUnion<V, 1, W, X>,
    {
        AccessUnion::__get_alt_14::<N, 0, U, V, 1, W, X>(__v.__data.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_traits_1_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<__assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> Ptr<__alt<1, U>>
    where
        AccessUnion: GetAltUnion_2<V, 1, U, Ptr<V>, W>,
    {
        <AccessUnion as GetAltUnion_2<V, 1, U, Ptr<V>, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_traits_1<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<__assignment<T, __copy_constructor<T, U>>>,
    ) -> Ptr<__alt<1, V>>
    where
        AccessUnion: GetAltUnion_2<U, 1, V, Ptr<U>, W>,
    {
        <AccessUnion as GetAltUnion_2<U, 1, V, Ptr<U>, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_ok_1_2<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__impl<__copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>>>,
    ) -> Ptr<__alt<1, Err<TemporalError>>>
    where
        AccessUnion: GetAltUnion_2<U, 1, Err<TemporalError>, U, V>,
    {
        <AccessUnion as GetAltUnion_2<U, 1, Err<TemporalError>, U, V>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_ok_1<T: Copy>(
        __v: Ptr<__impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<T>>>>>,
    ) -> Ptr<__alt<1, Err<TemporalError>>> {
        AccessUnion::__get_alt_14::<_, _, _, _, 1, Err<TemporalError>, UnionAvailable_3<1, Err<TemporalError>, 2>>(
            __v.__data.p(),
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2<T: Copy, U: Copy, V: Copy, W: Copy>(__v: Ptr<__base<T>>) -> Ptr<__alt<2, U>>
    where
        AccessUnion: GetAltUnion_3<T, 2, U, V, W>,
    {
        <AccessUnion as GetAltUnion_3<T, 2, U, V, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>,
    ) -> Ptr<__alt<2, V>>
    where
        AccessUnion: GetAltUnion_3<U, 2, V, Ptr<U>, W>,
    {
        <AccessUnion as GetAltUnion_3<U, 2, V, Ptr<U>, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_4(
        __v: Ptr<__impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>,
    ) -> Ptr<AltElementOfImplCorpusType> {
        AccessUnion::__get_alt_2_2::<_, _, _, tuple_13<ElementOfImplCorpusType, u8, bool>>(
            __v.__data.p(),
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_3<T: Copy, U: Copy, V: Copy>(
        __v: Ptr<__impl<__copy_assignment_2<T, U>>>,
    ) -> Ptr<__alt<2, V>>
    where
        AccessUnion: GetAltUnion_3<U, 2, V, Ptr<U>, ()>,
    {
        <AccessUnion as GetAltUnion_3<U, 2, V, Ptr<U>, ()>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_2)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_5(__v: Ptr<ImplTuple>) -> Ptr<__alt<2, TupleElementOfImplCorpusTypeTuple>> {
        AccessUnion::__get_alt_2_6::<Ptr<UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>>>(
            __v.__data.p(),
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<__assignment<T, __copy_constructor<T, U>>>,
    ) -> Ptr<__alt<2, V>>
    where
        AccessUnion: GetAltUnion_3<U, 2, V, Ptr<U>, W>,
    {
        <AccessUnion as GetAltUnion_3<U, 2, V, Ptr<U>, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_3<T: Copy, U: Copy, V: Copy, W: Copy>(__v: Ptr<__base<T>>) -> Ptr<__alt<3, U>>
    where
        AccessUnion: GetAltUnion_4<T, U, V, W>,
    {
        <AccessUnion as GetAltUnion_4<T, U, V, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>,
    ) -> Ptr<__alt<3, V>>
    where
        AccessUnion: GetAltUnion_4<U, V, Ptr<U>, W>,
    {
        <AccessUnion as GetAltUnion_4<U, V, Ptr<U>, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_traits_3<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<__assignment<T, __copy_constructor<T, U>>>,
    ) -> Ptr<__alt<3, V>>
    where
        AccessUnion: GetAltUnion_4<U, V, Ptr<U>, W>,
    {
        <AccessUnion as GetAltUnion_4<U, V, Ptr<U>, W>>::__get_alt(__v.__data.p(), IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_value_match_wildcard<T: Copy, U: Copy>(
        __v: Ptr<
            __impl<
                __copy_assignment_2<
                    __traits<ValueMatchWildcard<T>, OpIndex, Ptr<OpIndex>, U>,
                    __union_0<UnionTriviallyAvailable<2, Ptr<OpIndex>, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>,
                >,
            >,
        >,
    ) -> Ptr<__alt<3, U>> {
        AccessUnion::__get_alt_3_union(__v.__data.p(), IN_PLACE_INDEX_3)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_4<T: Copy>(__v: Ptr<__base<UnionMonostateAvailable>>) -> Ptr<AltIRObject> {
        AccessUnion::__get_alt_4_2::<T>(__v.__data.p(), IN_PLACE_INDEX)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_4_2(__v: Ptr<ImplUsize>) -> Ptr<AltIRObject> {
        AccessUnion::__get_alt_4_2::<Ptr<UnionStringBasicString>>(__v.__data.p(), IN_PLACE_INDEX)
    }
}

pub trait GetAltUnion_3<T, const N: usize, U, _Vp, V>: Sized {
    unsafe fn __get_alt(__v: Ptr<T>, p2: in_place_index_t<2>) -> Ptr<__alt<N, U>>;
}

pub trait GetAltUnion_4<T, U, _Vp, V>: Sized {
    unsafe fn __get_alt(__v: Ptr<T>, p2: in_place_index_t<3>) -> Ptr<__alt<3, U>>;
}

impl<T: Copy, U: Copy, V: Copy, V_2: Copy> GetAltBase<T, 0, U, V, V_2, ()> for AccessBase
where
    AccessUnion: GetAltUnion<T, 0, U, V_2>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__base<T>>) -> Ptr<__alt<0, U>> { AccessBase::__get_alt_0::<T, U, V_2>(__v) }
}

impl<T: Copy, U: Copy, V: Copy> GetAlt<__copy_assignment_2<T, U>, 0, V, Ptr<__impl<__copy_assignment_2<T, U>>>, ()>
    for AccessBase
where
    AccessUnion: GetAltUnion<U, 0, V, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__impl<__copy_assignment_2<T, U>>>) -> Ptr<__alt<0, V>> {
        AccessBase::__get_alt_0_3::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        __copy_assignment<T, __copy_constructor<T, U>>,
        0,
        V,
        Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>,
        (),
    > for AccessBase
where
    AccessUnion: GetAltUnion<U, 0, V, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>) -> Ptr<__alt<0, V>> {
        AccessBase::__get_alt_0_4::<T, U, V>(__v)
    }
}

impl
    GetAlt<
        __copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        0,
        ElementOfImplCorpusType,
        Ptr<__impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>,
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<__impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>,
    ) -> Ptr<__alt<0, ElementOfImplCorpusType>> {
        AccessBase::__get_alt_0_6(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>,
        0,
        T,
        Ptr<__impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>,
        (),
    > for AccessBase
where
    AccessUnion: GetAltUnion<V, 0, T, Ptr<V>>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<__impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>,
    ) -> Ptr<__alt<0, T>> {
        AccessBase::__get_alt_0_5::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy>
    GetAlt<
        __copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>,
        0,
        Ok<T>,
        __impl<__copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>>,
        (),
    > for AccessBase
where
    AccessUnion: GetAltUnion<U, 0, Ok<T>, U>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<__impl<__copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>>>,
    ) -> Ptr<__alt<0, Ok<T>>> {
        AccessBase::__get_alt_ok_0_2::<T, U>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAltDuration<T, U, V, 0, Ok<T>, __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>> for AccessBase
where
    AccessUnion: GetAltUnion<V, 0, Ok<T>, V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<__impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>>,
    ) -> Ptr<__alt<0, Ok<T>>> {
        AccessBase::__get_alt_ok_0::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, V_2: Copy, W: Copy> GetAltBase<T, 1, U, V, V_2, W> for AccessBase
where
    AccessUnion: GetAltUnion_2<T, 1, U, V_2, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__base<T>>) -> Ptr<__alt<1, U>> { AccessBase::__get_alt_1::<T, U, V_2, W>(__v) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt<__copy_assignment_2<T, U>, 1, V, Ptr<__impl<__copy_assignment_2<T, U>>>, W> for AccessBase
where
    AccessUnion: GetAltUnion_2<U, 1, V, Ptr<U>, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__impl<__copy_assignment_2<T, U>>>) -> Ptr<__alt<1, V>> {
        AccessBase::__get_alt_1_3::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt<
        __copy_assignment<T, __copy_constructor<T, U>>,
        1,
        V,
        Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>,
        W,
    > for AccessBase
where
    AccessUnion: GetAltUnion_2<U, 1, V, Ptr<U>, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>) -> Ptr<__alt<1, V>> {
        AccessBase::__get_alt_1_4::<T, U, V, W>(__v)
    }
}

impl
    GetAlt<
        __copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        1,
        ElementOfImplCorpusType,
        Ptr<__impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>,
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<__impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>,
    ) -> Ptr<__alt<1, usize>> {
        AccessBase::__get_alt_1_6(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt<
        __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>,
        1,
        U,
        Ptr<__impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>,
        W,
    > for AccessBase
where
    AccessUnion: GetAltUnion_2<V, 1, U, Ptr<V>, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<__impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>,
    ) -> Ptr<__alt<1, U>> {
        AccessBase::__get_alt_1_5::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        __copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>,
        1,
        Err<TemporalError>,
        __impl<__copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>>,
        V,
    > for AccessBase
where
    AccessUnion: GetAltUnion_2<U, 1, Err<TemporalError>, U, V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<__impl<__copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>>>,
    ) -> Ptr<__alt<1, Err<TemporalError>>> {
        AccessBase::__get_alt_ok_1_2::<T, U, V>(__v)
    }
}

impl<T: Copy>
    GetAltDuration<
        T,
        TemporalError,
        UnionAvailable_2<4, 0, Ok<T>>,
        1,
        Err<TemporalError>,
        __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<T>>>>,
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<__impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<T>>>>>,
    ) -> Ptr<__alt<1, Err<TemporalError>>> {
        AccessBase::__get_alt_ok_1::<T>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, V_2: Copy, W: Copy> GetAltBase<T, 2, U, V, V_2, W> for AccessBase
where
    AccessUnion: GetAltUnion_3<T, 2, U, V_2, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__base<T>>) -> Ptr<__alt<2, U>> { AccessBase::__get_alt_2::<T, U, V_2, W>(__v) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt<
        __copy_assignment<T, __copy_constructor<T, U>>,
        2,
        V,
        Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>,
        W,
    > for AccessBase
where
    AccessUnion: GetAltUnion_3<U, 2, V, Ptr<U>, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>) -> Ptr<__alt<2, V>> {
        AccessBase::__get_alt_2_2::<T, U, V, W>(__v)
    }
}

impl
    GetAlt<
        __copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        2,
        tuple_13<ElementOfImplCorpusType, u8, bool>,
        Ptr<__impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>,
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<__impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>,
    ) -> Ptr<AltElementOfImplCorpusType> {
        AccessBase::__get_alt_2_4(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy> GetAlt<__copy_assignment_2<T, U>, 2, V, Ptr<__impl<__copy_assignment_2<T, U>>>, ()>
    for AccessBase
where
    AccessUnion: GetAltUnion_3<U, 2, V, Ptr<U>, ()>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__impl<__copy_assignment_2<T, U>>>) -> Ptr<__alt<2, V>> {
        AccessBase::__get_alt_2_3::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, V_2: Copy, W: Copy> GetAltBase<T, 3, U, V, V_2, W> for AccessBase
where
    AccessUnion: GetAltUnion_4<T, U, V_2, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__base<T>>) -> Ptr<__alt<3, U>> { AccessBase::__get_alt_3::<T, U, V_2, W>(__v) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt<
        __copy_assignment<T, __copy_constructor<T, U>>,
        3,
        V,
        Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>,
        W,
    > for AccessBase
where
    AccessUnion: GetAltUnion_4<U, V, Ptr<U>, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__impl<__copy_assignment<T, __copy_constructor<T, U>>>>) -> Ptr<__alt<3, V>> {
        AccessBase::__get_alt_3_2::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy>
    GetAlt<
        __copy_assignment_2<
            __traits<ValueMatchWildcard<T>, OpIndex, Ptr<OpIndex>, U>,
            __union_0<UnionTriviallyAvailable<2, Ptr<OpIndex>, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>,
        >,
        3,
        U,
        Ptr<
            __impl<
                __copy_assignment_2<
                    __traits<ValueMatchWildcard<T>, OpIndex, Ptr<OpIndex>, U>,
                    __union_0<UnionTriviallyAvailable<2, Ptr<OpIndex>, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>,
                >,
            >,
        >,
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<
            __impl<
                __copy_assignment_2<
                    __traits<ValueMatchWildcard<T>, OpIndex, Ptr<OpIndex>, U>,
                    __union_0<UnionTriviallyAvailable<2, Ptr<OpIndex>, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>,
                >,
            >,
        >,
    ) -> Ptr<__alt<3, U>> {
        AccessBase::__get_alt_value_match_wildcard::<T, U>(__v)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy> GetAltBase<UnionMonostateAvailable, 4, vector<IRObject, allocator<IRObject>>, T, T_2, ()>
    for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<__base<UnionMonostateAvailable>>) -> Ptr<AltIRObject> {
        AccessBase::__get_alt_4::<T_2>(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAlt<
        __copy_assignment<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
        4,
        vector<IRObject, allocator<IRObject>>,
        Ptr<ImplUsize>,
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<ImplUsize>) -> Ptr<AltIRObject> { AccessBase::__get_alt_4_2(__v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant {
    pub _empty: u8,
}

impl __variant {
    #[inline]
    pub unsafe fn __get_alt_3<const IP: usize, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: Ptr<variant_3<T, U>>,
    ) -> Ptr<__alt<IP, V>>
    where
        AccessBase: GetAlt<__copy_assignment_2<T, U>, IP, V, W, X>,
    {
        <AccessBase as GetAlt<__copy_assignment_2<T, U>, IP, V, W, X>>::__get_alt(__v.__impl.p())
    }

    #[inline]
    pub unsafe fn __get_alt<const IP: usize, T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<variant<T, U>>,
    ) -> Ptr<__alt<IP, V>>
    where
        AccessBase: GetAlt<__copy_assignment<T, U>, IP, V, Ptr<__impl<__copy_assignment<T, U>>>, W>,
    {
        <AccessBase as GetAlt<__copy_assignment<T, U>, IP, V, Ptr<__impl<__copy_assignment<T, U>>>, W>>::__get_alt(
            __v.__impl.p(),
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2<const IP: usize, const N: usize, T: Copy, U: Copy, V: Copy>(
        __v: Ptr<variant_2<N, T>>,
    ) -> Ptr<__alt<IP, U>>
    where
        AccessBase: GetAlt<T, IP, U, Ptr<__impl<T>>, V>,
    {
        <AccessBase as GetAlt<T, IP, U, Ptr<__impl<T>>, V>>::__get_alt(__v.__impl.p())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_0(__v: Ptr<VariantElementOfImplCorpusType>) -> Ptr<AltElementOfImplCorpusTypeVariant> {
        AccessBase::__get_alt_0_2(__v.__impl.p())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_val_type<const IP: usize, T: Copy, U: Copy>(__v: Ptr<ValType>) -> Ptr<__alt<IP, T>>
    where
        AccessBase: GetAlt<__copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>, IP, T, Ptr<ImplRefType>, U>,
    {
        <AccessBase as GetAlt<
            __copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>,
            IP,
            T,
            Ptr<ImplRefType>,
            U,
        >>::__get_alt(__v.__impl.p())
    }

    #[inline]
    pub unsafe fn __get_alt_ok_variant<const IP: usize, T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: Ptr<VariantOk<Ok<T>, Err<U>, V>>,
    ) -> Ptr<__alt<IP, W>>
    where
        AccessBase: GetAltDuration<T, U, V, IP, W, __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>>,
    {
        <AccessBase as GetAltDuration<T, U, V, IP, W, __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>>>::__get_alt(__v.__impl.p())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1(__v: Ptr<VariantElementOfImplCorpusType>) -> Ptr<AltTuple> {
        AccessBase::__get_alt_1_2::<_, _, _, _, _, Ptr<UnionTupleVariant>>(__v.__impl.p())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_2(
        __v: Ptr<VariantElementOfImplCorpusType>,
    ) -> Ptr<__alt<2, TupleElementOfImplCorpusTypeTuple>> {
        AccessBase::__get_alt_2_5(__v.__impl.p())
    }

    #[inline]
    pub unsafe fn __get_alt_0_string(__v: Ptr<VariantString>) -> Ptr<__alt<0, Ok<string>>> {
        AccessBase::__get_alt_0_2(__v.__impl.p())
    }

    #[inline]
    pub unsafe fn __get_alt_1_string(__v: Ptr<VariantString>) -> Ptr<__alt<1, Err<TemporalError>>> {
        AccessBase::__get_alt_1_2::<_, _, _, _, _, UnionAvailable_3<1, Err<TemporalError>, 2>>(__v.__impl.p())
    }
}

pub trait GetAlt<T, const IP: usize, U, _Vp, V>: Sized {
    unsafe fn __get_alt(__v: Ptr<__impl<T>>) -> Ptr<__alt<IP, U>>;
}

pub trait GetAltDuration<T, U, V, const IP: usize, W, _Vp>: Sized {
    unsafe fn __get_alt(__v: Ptr<_Vp>) -> Ptr<__alt<IP, W>>;
}

impl<T: Copy, U: Copy, const IP: usize, V: Copy, W: Copy, W_2: Copy, X: Copy>
    GetAltVariant<variant_3<T, U>, IP, V, W, W_2, X> for __variant
where
    AccessBase: GetAlt<__copy_assignment_2<T, U>, IP, V, W_2, X>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<variant_3<T, U>>) -> Ptr<__alt<IP, V>> {
        __variant::__get_alt_3::<IP, T, U, V, W_2, X>(__v)
    }
}

impl<T: Copy, U: Copy, const IP: usize, V: Copy, W: Copy> GetAltVariant<variant<T, U>, IP, V, Ptr<variant<T, U>>, W, ()>
    for __variant
where
    AccessBase: GetAlt<__copy_assignment<T, U>, IP, V, Ptr<__impl<__copy_assignment<T, U>>>, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<variant<T, U>>) -> Ptr<__alt<IP, V>> { __variant::__get_alt::<IP, T, U, V, W>(__v) }
}

#[cfg(feature = "unittests")]
impl
    GetAltVariant<
        variant_2<8, CopyAssignmentElementOfImplCorpusType>,
        0,
        tuple_1_3,
        Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>,
        (),
        (),
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>) -> Ptr<__alt<0, tuple_1_3>> {
        __variant::__get_alt_2::<0, 8, CopyAssignmentElementOfImplCorpusType, tuple_1_3, ()>(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAltVariant<
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        0,
        TupleElementOfImplCorpusTypeVariant,
        Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
        (),
        (),
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
    ) -> Ptr<__alt<0, TupleElementOfImplCorpusTypeVariant>> {
        __variant::__get_alt_2::<
            0,
            8,
            CopyAssignmentElementOfImplCorpusTypeTuple,
            TupleElementOfImplCorpusTypeVariant,
            (),
        >(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAltVariant<
        variant_2<8, CopyAssignmentArrayType>,
        0,
        FunctionType,
        Ptr<variant_2<8, CopyAssignmentArrayType>>,
        (),
        (),
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<variant_2<8, CopyAssignmentArrayType>>) -> Ptr<__alt<0, FunctionType>> {
        __variant::__get_alt_2::<0, 8, CopyAssignmentArrayType, FunctionType, ()>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAltVariant<VariantNumType, 0, NumType, Ptr<VariantNumType>, (), ()> for __variant {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<VariantNumType>) -> Ptr<__alt<0, NumType>> {
        __variant::__get_alt_2::<0, 4, __copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>, NumType, ()>(
            __v,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    GetAltVariant<
        variant_2<8, CopyAssignmentElementOfImplCorpusType>,
        1,
        tuple::TupleElementOfImplCorpusTypeVariant,
        Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>,
        (),
        (),
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>,
    ) -> Ptr<__alt<1, tuple::TupleElementOfImplCorpusTypeVariant>> {
        __variant::__get_alt_2::<
            1,
            8,
            CopyAssignmentElementOfImplCorpusType,
            tuple::TupleElementOfImplCorpusTypeVariant,
            Ptr<UnionTriviallyAvailable_3<1, tuple::TupleElementOfImplCorpusTypeVariant, 2>>,
        >(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAltVariant<
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        1,
        TupleTuple<tuple_1_3>,
        Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
        (),
        (),
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
    ) -> Ptr<__alt<1, TupleTuple<tuple_1_3>>> {
        __variant::__get_alt_2::<1, 8, CopyAssignmentElementOfImplCorpusTypeTuple, TupleTuple<tuple_1_3>, ()>(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAltVariant<
        variant_2<8, CopyAssignmentArrayType>,
        1,
        StructType,
        Ptr<variant_2<8, CopyAssignmentArrayType>>,
        (),
        (),
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<variant_2<8, CopyAssignmentArrayType>>) -> Ptr<__alt<1, StructType>> {
        __variant::__get_alt_2::<1, 8, CopyAssignmentArrayType, StructType, ()>(__v)
    }
}

#[cfg(feature = "unittests")]
impl GetAltVariant<VariantNumType, 1, RefType, Ptr<VariantNumType>, (), ()> for __variant {
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<VariantNumType>) -> Ptr<__alt<1, RefType>> {
        __variant::__get_alt_2::<
            1,
            4,
            __copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>,
            RefType,
            Ptr<UnionTriviallyAvailable_3<1, RefType, 2>>,
        >(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAltVariant<
        variant_2<8, CopyAssignmentArrayType>,
        2,
        ArrayType,
        Ptr<variant_2<8, CopyAssignmentArrayType>>,
        (),
        (),
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<variant_2<8, CopyAssignmentArrayType>>) -> Ptr<__alt<2, ArrayType>> {
        __variant::__get_alt_2::<2, 8, CopyAssignmentArrayType, ArrayType, Ptr<UnionAvailable_3<2, ArrayType, 3>>>(__v)
    }
}

#[cfg(feature = "unittests")]
impl
    GetAltVariant<
        VariantElementOfImplCorpusType,
        0,
        TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        Ptr<VariantElementOfImplCorpusType>,
        (),
        (),
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<VariantElementOfImplCorpusType>) -> Ptr<AltElementOfImplCorpusTypeVariant> {
        __variant::__get_alt_0(__v)
    }
}

rt::forward!(__variant as GetAltVariant<VariantString, 0, Ok<string>, VariantString, (), ()>: __get_alt(__v: Ptr<VariantString>) -> Ptr<__alt<0, Ok<string>>> = Self::__get_alt_0_string);

#[cfg(feature = "unittests")]
impl
    GetAltVariant<
        VariantElementOfImplCorpusType,
        1,
        TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
        Ptr<VariantElementOfImplCorpusType>,
        (),
        (),
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<VariantElementOfImplCorpusType>) -> Ptr<AltTuple> { __variant::__get_alt_1(__v) }
}

rt::forward!(__variant as GetAltVariant<VariantString, 1, Err<TemporalError>, VariantString, (), ()>: __get_alt(__v: Ptr<VariantString>) -> Ptr<__alt<1, Err<TemporalError>>> = Self::__get_alt_1_string);

#[cfg(feature = "unittests")]
impl
    GetAltVariant<
        VariantElementOfImplCorpusType,
        2,
        TupleElementOfImplCorpusTypeTuple,
        Ptr<VariantElementOfImplCorpusType>,
        (),
        (),
    > for __variant
{
    #[inline(always)]
    unsafe fn __get_alt(__v: Ptr<VariantElementOfImplCorpusType>) -> Ptr<__alt<2, TupleElementOfImplCorpusTypeTuple>> {
        __variant::__get_alt_2_2(__v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitationBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_dispatcher_2<const IS0: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_dispatcher<const IS0: usize> {
    pub _empty: u8,
}

impl<const IS0: usize> __base_dispatcher_2<IS0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __dispatch<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        __f: Ptr<GenericAssignClosure<__traits_3<T, U, V>, W, X>>,
        __vs: Ptr<__base<X>>,
        __vs_2: Ptr<__base<X>>,
    ) where
        __assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, X>>: AssignAlt<IS0, Y, Y, Z>,
        AccessBase: GetAltBase<X, IS0, Y, Ptr<__base<X>>, Ptr<X>, T2> + GetAltBase<X, IS0, Y, T2_2, T2_3, T2_4>,
    {
        __invoke_generic_assign_closure::<_, _, _, _, _, _, _, Z>(
            __f,
            <AccessBase as GetAltBase<X, IS0, Y, Ptr<__base<X>>, Ptr<X>, T2>>::__get_alt(__vs),
            <AccessBase as GetAltBase<X, IS0, Y, T2_2, T2_3, T2_4>>::__get_alt(__vs_2),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_convert_to_bool___value_visitor_move<T: Copy, U: Copy, V: Copy>(
        __f: Ptr<__value_visitor<__convert_to_bool<T>>>,
        __vs: Ptr<__base<U>>,
        __vs_2: Ptr<__base<U>>,
    ) -> bool
    where
        __convert_to_bool<T>: CallWithT1<V, Ptr<V>>,
        AccessBase: GetAltBase<U, IS0, V, Ptr<__base<U>>, Ptr<U>, ()>,
    {
        __invoke_convert_to_bool_value_visitor(
            __f,
            *<AccessBase as GetAltBase<U, IS0, V, Ptr<__base<U>>, Ptr<U>, ()>>::__get_alt(__vs),
            *<AccessBase as GetAltBase<U, IS0, V, Ptr<__base<U>>, Ptr<U>, ()>>::__get_alt(__vs_2),
        )
    }
}

impl __base_dispatcher_2<0> {
    pub unsafe fn __dispatch_plain_void_equal_to_0_2(
        p0: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        p1: *const __base<UnionMonostateTriviallyAvailable>,
        p2: *const __base<UnionMonostateTriviallyAvailable>,
    ) -> bool {
        Self::__dispatch_convert_to_bool___value_visitor_move::<EqualToVoid, UnionMonostateTriviallyAvailable, monostate>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }
}

impl<const IS0: usize> __base_dispatcher<IS0> {
    #[inline]
    pub unsafe fn __dispatch<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        __f: Ptr<T>,
        __vs: Ptr<__base<U>>,
    ) where
        Ptr<T>: InvokeGenericConstructClosure<Ptr<__alt<IS0, V>>, W, X>,
        AccessBase: GetAltBase<U, IS0, V, Y, Z, T2>,
    {
        <Ptr<T> as InvokeGenericConstructClosure<Ptr<__alt<IS0, V>>, W, X>>::__invoke(
            __f,
            <AccessBase as GetAltBase<U, IS0, V, Y, Z, T2>>::__get_alt(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_base_ref<T: Copy, U: Copy>(__f: Ptr<DestroyClosure<T>>, __vs: Ptr<__base<U>>) {}

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __dispatch_generic_construct_closure<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        __f: Ptr<GenericConstructClosure<T, U, V>>,
        __vs: Ptr<__base<V>>,
    ) where
        GenericConstructClosure<T, U, V>: CallWithRhsAlt<__alt<IS0, W>, X, Y>,
        AccessBase: GetAltBase<V, IS0, W, Z, T2, ()>,
    {
        __invoke_generic_construct_closure::<X, _, _, _, _, Y>(
            __f,
            *<AccessBase as GetAltBase<V, IS0, W, Z, T2, ()>>::__get_alt(__vs),
        );
    }
}

impl __base_dispatcher<0> {
    pub unsafe fn __dispatch_plain_0_ref_10(p0: *mut DestroyClosureString, p1: *mut BaseTemporalErrorString) {
        Self::__dispatch::<
            DestroyClosureString,
            UnionAvailable_2<4, 0, Ok<string>>,
            Ok<string>,
            Ptr<__alt<0, Ok<string>>>,
            (),
            Ptr<BaseTemporalErrorString>,
            Ptr<UnionAvailable_2<4, 0, Ok<string>>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_11(p0: *mut DestroyClosure<TraitsDuration>, p1: *mut __base<UnionDuration>) {
        Self::__dispatch::<
            DestroyClosure<TraitsDuration>,
            UnionDuration,
            Ok<unique_ptr<Duration, default_delete<Duration>>>,
            Ptr<AltDuration>,
            (),
            Ptr<__base<UnionDuration>>,
            Ptr<UnionDuration>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_12(p0: *mut DestroyClosure<TraitsInstant>, p1: *mut __base<UnionInstant>) {
        Self::__dispatch::<
            DestroyClosure<TraitsInstant>,
            UnionInstant,
            Ok<unique_ptr<Instant, default_delete<Instant>>>,
            Ptr<AltInstant>,
            (),
            Ptr<__base<UnionInstant>>,
            Ptr<UnionInstant>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_13(
        p0: *mut DestroyClosure<TraitsParsedDate>,
        p1: *mut __base<UnionParsedDate>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsParsedDate>,
            UnionParsedDate,
            Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>>,
            Ptr<AltParsedDate>,
            (),
            Ptr<__base<UnionParsedDate>>,
            Ptr<UnionParsedDate>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_14(
        p0: *mut DestroyClosure<TraitsParsedDateTime>,
        p1: *mut __base<UnionParsedDateTime>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsParsedDateTime>,
            UnionParsedDateTime,
            Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>,
            Ptr<AltParsedDateTime>,
            (),
            Ptr<__base<UnionParsedDateTime>>,
            Ptr<UnionParsedDateTime>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_15(
        p0: *mut DestroyClosure<TraitsParsedZonedDateTime>,
        p1: *mut __base<UnionParsedZonedDateTime>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsParsedZonedDateTime>,
            UnionParsedZonedDateTime,
            Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>,
            Ptr<AltParsedZonedDateTime>,
            (),
            Ptr<__base<UnionParsedZonedDateTime>>,
            Ptr<UnionParsedZonedDateTime>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_16(p0: *mut DestroyClosure<TraitsPlainDate>, p1: *mut __base<UnionPlainDate>) {
        Self::__dispatch::<
            DestroyClosure<TraitsPlainDate>,
            UnionPlainDate,
            Ok<unique_ptr<PlainDate, default_delete<PlainDate>>>,
            Ptr<AltPlainDate>,
            (),
            Ptr<__base<UnionPlainDate>>,
            Ptr<UnionPlainDate>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_17(
        p0: *mut DestroyClosure<TraitsPlainDateTime>,
        p1: *mut __base<UnionPlainDateTime>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsPlainDateTime>,
            UnionPlainDateTime,
            Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>,
            Ptr<AltPlainDateTime>,
            (),
            Ptr<__base<UnionPlainDateTime>>,
            Ptr<UnionPlainDateTime>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_18(
        p0: *mut DestroyClosure<TraitsPlainMonthDay>,
        p1: *mut __base<UnionPlainMonthDay>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsPlainMonthDay>,
            UnionPlainMonthDay,
            Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>,
            Ptr<AltPlainMonthDay>,
            (),
            Ptr<__base<UnionPlainMonthDay>>,
            Ptr<UnionPlainMonthDay>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_19(p0: *mut DestroyClosure<TraitsPlainTime>, p1: *mut __base<UnionPlainTime>) {
        Self::__dispatch::<
            DestroyClosure<TraitsPlainTime>,
            UnionPlainTime,
            Ok<unique_ptr<PlainTime, default_delete<PlainTime>>>,
            Ptr<AltPlainTime>,
            (),
            Ptr<__base<UnionPlainTime>>,
            Ptr<UnionPlainTime>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_20(
        p0: *mut DestroyClosure<TraitsPlainYearMonth>,
        p1: *mut __base<UnionPlainYearMonth>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsPlainYearMonth>,
            UnionPlainYearMonth,
            Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>,
            Ptr<AltPlainYearMonth>,
            (),
            Ptr<__base<UnionPlainYearMonth>>,
            Ptr<UnionPlainYearMonth>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_21(p0: *mut DestroyClosure<TraitsProvider>, p1: *mut __base<UnionProvider>) {
        Self::__dispatch::<
            DestroyClosure<TraitsProvider>,
            UnionProvider,
            Ok<unique_ptr<Provider, default_delete<Provider>>>,
            Ptr<AltProvider>,
            (),
            Ptr<__base<UnionProvider>>,
            Ptr<UnionProvider>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_22(
        p0: *mut DestroyClosure<TraitsZonedDateTime>,
        p1: *mut __base<UnionZonedDateTime>,
    ) {
        Self::__dispatch::<
            DestroyClosure<TraitsZonedDateTime>,
            UnionZonedDateTime,
            Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>,
            Ptr<AltZonedDateTime>,
            (),
            Ptr<__base<UnionZonedDateTime>>,
            Ptr<UnionZonedDateTime>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_0_ref_23(
        p0: *mut DestroyClosureOwnedRelativeTo,
        p1: *mut BaseTemporalErrorOwnedRelativeTo,
    ) {
        Self::__dispatch::<
            DestroyClosureOwnedRelativeTo,
            UnionAvailable_2<4, 0, Ok<OwnedRelativeTo>>,
            Ok<OwnedRelativeTo>,
            Ptr<__alt<0, Ok<OwnedRelativeTo>>>,
            (),
            Ptr<BaseTemporalErrorOwnedRelativeTo>,
            Ptr<UnionAvailable_2<4, 0, Ok<OwnedRelativeTo>>>,
            (),
        >(Ptr::new(p0), Ptr::new(p1))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __dispatch_generic_construct_closure_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        __f: Ptr<GenericConstructClosure<T, U, V>>,
        __vs: Ptr<__base<V>>,
    ) where
        Ptr<V>: ConstructAtCopyAssignable<in_place_index_t<0>, Ptr<W>, X, ()>,
        AccessUnion: GetAltUnion<V, 0, W, Y>,
    {
        __invoke_generic_construct_closure_4::<_, _, _, _, X>(__f, AccessBase::__get_alt_0::<_, W, Y>(__vs));
    }
}

impl __base_dispatcher_2<1> {
    #[inline]
    pub unsafe fn __dispatch_convert_to_bool___value_visitor_move_2<T: Copy>(
        __f: Ptr<__value_visitor<__convert_to_bool<T>>>,
        __vs: Ptr<__base<UnionI32Available>>,
        __vs_2: Ptr<__base<UnionI32Available>>,
    ) -> bool
    where
        __convert_to_bool<T>: CallWithT1<Ptr<string>, Ptr<string>>,
    {
        __invoke_convert_to_bool_value_visitor::<_, _, 1, string>(
            __f,
            AccessBase::__get_alt_1::<_, string, Ptr<UnionI32Available>, Ptr<UnionAvailable_3<1, string, 2>>>(__vs),
            AccessBase::__get_alt_1::<_, string, Ptr<UnionI32Available>, Ptr<UnionAvailable_3<1, string, 2>>>(__vs_2),
        )
    }

    pub unsafe fn __dispatch_plain_void_equal_to_1_2(
        p0: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        p1: *const __base<UnionMonostateTriviallyAvailable>,
        p2: *const __base<UnionMonostateTriviallyAvailable>,
    ) -> bool {
        Self::__dispatch_convert_to_bool___value_visitor_move::<
            EqualToVoid,
            UnionMonostateTriviallyAvailable,
            CompareOperationHint,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }
}

impl __base_dispatcher<1> {
    pub unsafe fn __dispatch_plain_1_ref_10(p0: *mut DestroyClosureString, p1: *mut BaseTemporalErrorString) {
        Self::__dispatch_base_ref::<__traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<string>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __dispatch_plain_1_ref_11(p0: *mut DestroyClosure<TraitsDuration>, p1: *mut __base<UnionDuration>) {
        Self::__dispatch_base_ref::<TraitsDuration, UnionDuration>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_12(p0: *mut DestroyClosure<TraitsInstant>, p1: *mut __base<UnionInstant>) {
        Self::__dispatch_base_ref::<TraitsInstant, UnionInstant>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_13(
        p0: *mut DestroyClosure<TraitsParsedDate>,
        p1: *mut __base<UnionParsedDate>,
    ) {
        Self::__dispatch_base_ref::<TraitsParsedDate, UnionParsedDate>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_14(
        p0: *mut DestroyClosure<TraitsParsedDateTime>,
        p1: *mut __base<UnionParsedDateTime>,
    ) {
        Self::__dispatch_base_ref::<TraitsParsedDateTime, UnionParsedDateTime>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_15(
        p0: *mut DestroyClosure<TraitsParsedZonedDateTime>,
        p1: *mut __base<UnionParsedZonedDateTime>,
    ) {
        Self::__dispatch_base_ref::<TraitsParsedZonedDateTime, UnionParsedZonedDateTime>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_16(p0: *mut DestroyClosure<TraitsPlainDate>, p1: *mut __base<UnionPlainDate>) {
        Self::__dispatch_base_ref::<TraitsPlainDate, UnionPlainDate>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_17(
        p0: *mut DestroyClosure<TraitsPlainDateTime>,
        p1: *mut __base<UnionPlainDateTime>,
    ) {
        Self::__dispatch_base_ref::<TraitsPlainDateTime, UnionPlainDateTime>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_18(
        p0: *mut DestroyClosure<TraitsPlainMonthDay>,
        p1: *mut __base<UnionPlainMonthDay>,
    ) {
        Self::__dispatch_base_ref::<TraitsPlainMonthDay, UnionPlainMonthDay>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_19(p0: *mut DestroyClosure<TraitsPlainTime>, p1: *mut __base<UnionPlainTime>) {
        Self::__dispatch_base_ref::<TraitsPlainTime, UnionPlainTime>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_20(
        p0: *mut DestroyClosure<TraitsPlainYearMonth>,
        p1: *mut __base<UnionPlainYearMonth>,
    ) {
        Self::__dispatch_base_ref::<TraitsPlainYearMonth, UnionPlainYearMonth>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_21(p0: *mut DestroyClosure<TraitsProvider>, p1: *mut __base<UnionProvider>) {
        Self::__dispatch_base_ref::<TraitsProvider, UnionProvider>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_22(
        p0: *mut DestroyClosure<TraitsZonedDateTime>,
        p1: *mut __base<UnionZonedDateTime>,
    ) {
        Self::__dispatch_base_ref::<TraitsZonedDateTime, UnionZonedDateTime>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __dispatch_plain_1_ref_23(
        p0: *mut DestroyClosureOwnedRelativeTo,
        p1: *mut BaseTemporalErrorOwnedRelativeTo,
    ) {
        Self::__dispatch_base_ref::<
            __traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>,
            UnionAvailable_2<4, 0, Ok<OwnedRelativeTo>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __dispatch_generic_construct_closure_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        __f: Ptr<GenericConstructClosure<T, U, V>>,
        __vs: Ptr<__base<V>>,
    ) where
        V: NewWithInPlaceIndexTAndArgs<1, Ptr<W>, X>,
        AccessUnion: GetAltUnion_2<V, 1, W, Y, Z>,
    {
        __invoke_generic_construct_closure_2::<_, _, _, _, X>(__f, AccessBase::__get_alt_1::<_, W, Y, Z>(__vs));
    }
}

impl __base_dispatcher_2<2> {
    pub unsafe fn __dispatch_plain_void_equal_to_2(
        p0: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        p1: *const __base<UnionMonostateTriviallyAvailable>,
        p2: *const __base<UnionMonostateTriviallyAvailable>,
    ) -> bool {
        Self::__dispatch_convert_to_bool___value_visitor_move::<
            EqualToVoid,
            UnionMonostateTriviallyAvailable,
            BinaryOperationHint,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __base_dispatcher<2> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __dispatch_generic_construct_closure_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        __f: Ptr<GenericConstructClosure<T, U, UnionAvailable<V, 0, W>>>,
        __vs: Ptr<__base<UnionAvailable<V, 0, W>>>,
    ) where
        UnionAvailable<V, 0, W>: memory::ConstructInPlaceIndexT<2, X, Y>,
        AccessUnion: GetAltUnion_2<V, 2, X, T2, ()>,
    {
        __invoke_generic_construct_closure_3::<_, _, _, _, _, Y>(__f, AccessBase::__get_alt_2::<_, X, Z, T2>(__vs));
    }
}

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_at_monostate(
        __index: usize,
        __visitor: Ptr<__value_visitor<__convert_to_bool<EqualToVoid>>>,
        __vs: Ptr<__impl<CopyAssignmentBinaryOperationHint>>,
        __vs_2: Ptr<__impl<CopyAssignmentBinaryOperationHint>>,
    ) -> bool {
        rt::known(*VISIT_ALT_AT_FDIAGONAL.p().index(__index))(
            __visitor.raw(),
            __base::<UnionMonostateTriviallyAvailable>::__as_base(&*__vs).raw(),
            __base::<UnionMonostateTriviallyAvailable>::__as_base(&*__vs_2).raw(),
        )
    }
}

pub static VISIT_ALT_AT_FDIAGONAL: rt::Const<__farray_3> = rt::Const::new(__farray_3 {
    __buf: [
        Some(__base_dispatcher_2::<0>::__dispatch_plain_void_equal_to_0_2),
        Some(__base_dispatcher_2::<1>::__dispatch_plain_void_equal_to_1_2),
        Some(__base_dispatcher_2::<2>::__dispatch_plain_void_equal_to_2),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_string(__visitor: Ptr<DestroyClosureString>, __vs: Ptr<DtorStringBasicString>) {
        rt::known(*Self::__at::<2, __traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<string>>>(
            VISIT_ALT_FMATRIX_STRING.p(),
            BaseTemporalErrorString::index(&*__vs),
        ))(__visitor.raw(), BaseTemporalErrorString::__as_base_mut(&*__vs).raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_duration(
        __visitor: Ptr<DestroyClosure<TraitsDuration>>,
        __vs: Ptr<__dtor<TraitsDuration, UnionDuration>>,
    ) {
        rt::known(*Self::__at::<2, TraitsDuration, UnionDuration>(VISIT_ALT_FMATRIX_DURATION.p(), __vs.index()))(
            __visitor.raw(),
            __vs.__as_base_mut().raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_instant(
        __visitor: Ptr<DestroyClosure<TraitsInstant>>,
        __vs: Ptr<__dtor<TraitsInstant, UnionInstant>>,
    ) {
        rt::known(*Self::__at::<2, TraitsInstant, UnionInstant>(VISIT_ALT_FMATRIX_INSTANT.p(), __vs.index()))(
            __visitor.raw(),
            __vs.__as_base_mut().raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_parsed_date(
        __visitor: Ptr<DestroyClosure<TraitsParsedDate>>,
        __vs: Ptr<__dtor<TraitsParsedDate, UnionParsedDate>>,
    ) {
        rt::known(*Self::__at::<2, TraitsParsedDate, UnionParsedDate>(VISIT_ALT_FMATRIX_PARSED_DATE.p(), __vs.index()))(
            __visitor.raw(),
            __vs.__as_base_mut().raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_parsed_date_time(
        __visitor: Ptr<DestroyClosure<TraitsParsedDateTime>>,
        __vs: Ptr<__dtor<TraitsParsedDateTime, UnionParsedDateTime>>,
    ) {
        rt::known(*Self::__at::<2, TraitsParsedDateTime, UnionParsedDateTime>(
            VISIT_ALT_FMATRIX_PARSED_DATE_TIME.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_parsed_zoned_date_time(
        __visitor: Ptr<DestroyClosure<TraitsParsedZonedDateTime>>,
        __vs: Ptr<__dtor<TraitsParsedZonedDateTime, UnionParsedZonedDateTime>>,
    ) {
        rt::known(*Self::__at::<2, TraitsParsedZonedDateTime, UnionParsedZonedDateTime>(
            VISIT_ALT_FMATRIX_PARSED_ZONED_DATE_TIME.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_date(
        __visitor: Ptr<DestroyClosure<TraitsPlainDate>>,
        __vs: Ptr<__dtor<TraitsPlainDate, UnionPlainDate>>,
    ) {
        rt::known(*Self::__at::<2, TraitsPlainDate, UnionPlainDate>(VISIT_ALT_FMATRIX_PLAIN_DATE.p(), __vs.index()))(
            __visitor.raw(),
            __vs.__as_base_mut().raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_date_time(
        __visitor: Ptr<DestroyClosure<TraitsPlainDateTime>>,
        __vs: Ptr<__dtor<TraitsPlainDateTime, UnionPlainDateTime>>,
    ) {
        rt::known(*Self::__at::<2, TraitsPlainDateTime, UnionPlainDateTime>(
            VISIT_ALT_FMATRIX_PLAIN_DATE_TIME.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_month_day(
        __visitor: Ptr<DestroyClosure<TraitsPlainMonthDay>>,
        __vs: Ptr<__dtor<TraitsPlainMonthDay, UnionPlainMonthDay>>,
    ) {
        rt::known(*Self::__at::<2, TraitsPlainMonthDay, UnionPlainMonthDay>(
            VISIT_ALT_FMATRIX_PLAIN_MONTH_DAY.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_time(
        __visitor: Ptr<DestroyClosure<TraitsPlainTime>>,
        __vs: Ptr<__dtor<TraitsPlainTime, UnionPlainTime>>,
    ) {
        rt::known(*Self::__at::<2, TraitsPlainTime, UnionPlainTime>(VISIT_ALT_FMATRIX_PLAIN_TIME.p(), __vs.index()))(
            __visitor.raw(),
            __vs.__as_base_mut().raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_year_month(
        __visitor: Ptr<DestroyClosure<TraitsPlainYearMonth>>,
        __vs: Ptr<__dtor<TraitsPlainYearMonth, UnionPlainYearMonth>>,
    ) {
        rt::known(*Self::__at::<2, TraitsPlainYearMonth, UnionPlainYearMonth>(
            VISIT_ALT_FMATRIX_PLAIN_YEAR_MONTH.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_provider(
        __visitor: Ptr<DestroyClosure<TraitsProvider>>,
        __vs: Ptr<__dtor<TraitsProvider, UnionProvider>>,
    ) {
        rt::known(*Self::__at::<2, TraitsProvider, UnionProvider>(VISIT_ALT_FMATRIX_PROVIDER.p(), __vs.index()))(
            __visitor.raw(),
            __vs.__as_base_mut().raw(),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_zoned_date_time(
        __visitor: Ptr<DestroyClosure<TraitsZonedDateTime>>,
        __vs: Ptr<__dtor<TraitsZonedDateTime, UnionZonedDateTime>>,
    ) {
        rt::known(*Self::__at::<2, TraitsZonedDateTime, UnionZonedDateTime>(
            VISIT_ALT_FMATRIX_ZONED_DATE_TIME.p(),
            __vs.index(),
        ))(__visitor.raw(), __vs.__as_base_mut().raw());
    }

    #[inline]
    pub unsafe fn __visit_alt_owned_relative_to(
        __visitor: Ptr<DestroyClosureOwnedRelativeTo>,
        __vs: Ptr<DtorOwnedRelativeTo>,
    ) {
        rt::known(*Self::__at::<
            2,
            __traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>,
            UnionAvailable_2<4, 0, Ok<OwnedRelativeTo>>,
        >(VISIT_ALT_FMATRIX_OWNED_RELATIVE_TO.p(), BaseTemporalErrorOwnedRelativeTo::index(&*__vs)))(
            __visitor.raw(),
            BaseTemporalErrorOwnedRelativeTo::__as_base_mut(&*__vs).raw(),
        );
    }
}

pub static VISIT_ALT_FMATRIX_PARSED_DATE: rt::Const<__farray_2_7> = rt::Const::new(__farray_2_7 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_13),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_13),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_TIME: rt::Const<__farray_2_13> = rt::Const::new(__farray_2_13 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_19),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_19),
    ],
});

pub static VISIT_ALT_FMATRIX_PROVIDER: rt::Const<__farray_2_15> = rt::Const::new(__farray_2_15 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_21),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_21),
    ],
});

pub static VISIT_ALT_FMATRIX_OWNED_RELATIVE_TO: rt::Const<
    __farray<Option<unsafe fn(*mut DestroyClosureOwnedRelativeTo, *mut BaseTemporalErrorOwnedRelativeTo)>, 2>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut DestroyClosureOwnedRelativeTo, *mut BaseTemporalErrorOwnedRelativeTo)>,
    2,
> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_23),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_23),
    ],
});

pub static VISIT_ALT_FMATRIX_INSTANT: rt::Const<__farray_2_6> = rt::Const::new(__farray_2_6 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_12),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_12),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_MONTH_DAY: rt::Const<__farray_2_12> = rt::Const::new(__farray_2_12 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_18),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_18),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_DATE: rt::Const<__farray_2_10> = rt::Const::new(__farray_2_10 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_16),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_16),
    ],
});

pub static VISIT_ALT_FMATRIX_PARSED_ZONED_DATE_TIME: rt::Const<__farray_2_9> = rt::Const::new(__farray_2_9 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_15),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_15),
    ],
});

pub static VISIT_ALT_FMATRIX_ZONED_DATE_TIME: rt::Const<__farray_2_16> = rt::Const::new(__farray_2_16 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_22),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_22),
    ],
});

pub static VISIT_ALT_FMATRIX_PARSED_DATE_TIME: rt::Const<__farray_2_8> = rt::Const::new(__farray_2_8 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_14),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_14),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_YEAR_MONTH: rt::Const<__farray_2_14> = rt::Const::new(__farray_2_14 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_20),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_20),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_DATE_TIME: rt::Const<__farray_2_11> = rt::Const::new(__farray_2_11 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_17),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_17),
    ],
});

pub static VISIT_ALT_FMATRIX_DURATION: rt::Const<__farray_2_5> = rt::Const::new(__farray_2_5 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_11),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_11),
    ],
});

pub static VISIT_ALT_FMATRIX_STRING: rt::Const<
    __farray<Option<unsafe fn(*mut DestroyClosureString, *mut BaseTemporalErrorString)>, 2>,
> = rt::Const::new(__farray::<Option<unsafe fn(*mut DestroyClosureString, *mut BaseTemporalErrorString)>, 2> {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_10),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_10),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __at<const NP: usize, T: Copy, U: Copy>(
        __elems: Ptr<__farray<Option<unsafe fn(*mut DestroyClosure<T>, *mut __base<U>)>, NP>>,
        __index: usize,
    ) -> Ptr<Option<unsafe fn(*mut DestroyClosure<T>, *mut __base<U>)>> {
        __elems.index(__index)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyableAny<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0, GenericConstructClosureCopyableAnyCopyConstructor>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureCopyableAnyCopyConstructor>, __vs: Ptr<CopyConstructorCopyableAny>) = Self::__visit_alt_at_copyable_any_copy_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyableAny<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>, GenericConstructClosureCopyableAnyList>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureCopyableAnyList>, __vs: Ptr<CopyConstructorStringTuple>) = Self::__visit_alt_at_copyable_any_copy_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyableAny<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>, GenericConstructClosureU8>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureU8>, __vs: Ptr<__copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>) = Self::__visit_alt_at_element_of_impl_corpus_type_copy_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyableAny<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>, GenericConstructClosureU16>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureU16>, __vs: Ptr<__copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>) = Self::__visit_alt_at_element_of_impl_corpus_type_copy_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyableAny<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>, GenericConstructClosureRegexpDFAEdge>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureRegexpDFAEdge>, __vs: Ptr<CopyConstructorASTNode>) = Self::__visit_alt_at_monostate_copy_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyableAny<TraitsF64, UnionMonostateAvailable, GenericConstructClosureString>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureString>, __vs: Ptr<__copy_constructor<TraitsF64, UnionMonostateAvailable>>) = Self::__visit_alt_at_monostate_copy_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsElementOfImplCorpusTypeVariant, Ptr<__copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>, UnionElementOfImplCorpusTypeList, __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>, GenericConstructClosureElementOfImplCorpusTypeTuple>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureElementOfImplCorpusTypeTuple>, __vs: Ptr<__copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>) = Self::__visit_alt_at_variant);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyableAny<__traits_2<TupleVariant, TupleVariant>, UnionTupleList, GenericConstructClosureElementOfImplCorpusType>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureElementOfImplCorpusType>, __vs: Ptr<__copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>) = Self::__visit_alt_at_variant_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyableAny<__traits_3<FunctionType, StructType, ArrayType>, UnionFunctionType, GenericConstructClosureFunctionType>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureFunctionType>, __vs: Ptr<CopyConstructorArrayType>) = Self::__visit_alt_at_function_type_copy_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, MoveConstructorCopyableAny, UnionCopyableAny0, MoveConstructorCopyableAny, GenericConstructClosureCopyableAnyMoveConstructor>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureCopyableAnyMoveConstructor>, __vs: Ptr<MoveConstructorCopyableAny>) = Self::__visit_alt_at_copyable_any_move_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsString, MoveConstructorStringTuple, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>, MoveConstructorStringTuple, GenericConstructClosureCopyableAnyTuple>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureCopyableAnyTuple>, __vs: Ptr<MoveConstructorStringTuple>) = Self::__visit_alt_at_copyable_any_move_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsI8U8, __move_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>, UnionAvailable<UnionI8VariantU8, 0>, __move_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>, GenericConstructClosureI8U8>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureI8U8>, __vs: Ptr<__move_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>) = Self::__visit_alt_at_element_of_impl_corpus_type_move_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsI8U16, __move_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>, UnionAvailable<UnionI8VariantU16, 0>, __move_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>, GenericConstructClosureI8U16>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureI8U16>, __vs: Ptr<__move_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>) = Self::__visit_alt_at_element_of_impl_corpus_type_move_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsASTNode, MoveConstructorASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>, MoveConstructorASTNode, GenericConstructClosureRegexpDFAEdgeVector>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureRegexpDFAEdgeVector>, __vs: Ptr<MoveConstructorASTNode>) = Self::__visit_alt_at_monostate_move_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsF64, __move_constructor<TraitsF64, UnionMonostateAvailable>, UnionMonostateAvailable, __move_constructor<TraitsF64, UnionMonostateAvailable>, GenericConstructClosureUsize>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureUsize>, __vs: Ptr<__move_constructor<TraitsF64, UnionMonostateAvailable>>) = Self::__visit_alt_at_monostate_move_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsElementOfImplCorpusTypeVariant, __move_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>, UnionElementOfImplCorpusTypeList, __move_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>, GenericConstructClosureTupleVariant>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureTupleVariant>, __vs: Ptr<__move_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>) = Self::__visit_alt_at_tuple);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<__traits_2<TupleVariant, TupleVariant>, __move_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>, UnionTupleList, __move_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>, GenericConstructClosureTupleList>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureTupleList>, __vs: Ptr<__move_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>) = Self::__visit_alt_at_tuple_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<__traits_3<FunctionType, StructType, ArrayType>, MoveConstructorArrayType, UnionFunctionType, MoveConstructorArrayType, GenericConstructClosureStructType>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericConstructClosureStructType>, __vs: Ptr<MoveConstructorArrayType>) = Self::__visit_alt_at_function_type_move_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtGenericAssignClosure<monostate, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, vector<ASTNode, allocator<ASTNode>>, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>, GenericAssignClosureMonostateMoveAssignment, Ptr<__assignment<TraitsASTNode, CopyConstructorASTNode>>>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericAssignClosureMonostateMoveAssignment>, __vs: Ptr<__assignment<TraitsASTNode, CopyConstructorASTNode>>, __vs_2: Ptr<__move_assignment<TraitsASTNode, CopyConstructorASTNode>>) = Self::__visit_alt_at_monostate_assignment_move_assignment);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtGenericAssignClosure<FunctionType, StructType, ArrayType, UnionFunctionType, GenericAssignClosureFunctionType, Ptr<AssignmentStructType>>: __visit_alt_at(__index: usize, __visitor: Ptr<GenericAssignClosureFunctionType>, __vs: Ptr<AssignmentStructType>, __vs_2: Ptr<MoveAssignmentArrayType>) = Self::__visit_alt_at_function_type_assignment);
#[cfg(feature = "fuzzers")]
rt::forward!(VisitationBase as VisitAltAtVoid<EqualToVoid, __value_visitor<__convert_to_bool<EqualToVoid>>>: __visit_alt_at(__index: usize, __visitor: Ptr<__value_visitor<__convert_to_bool<EqualToVoid>>>, __vs: Ptr<__impl<CopyAssignmentI8I32>>, __vs_2: Ptr<__impl<CopyAssignmentI8I32>>) -> bool = Self::__visit_alt_at_i32_equal_to);
#[cfg(feature = "fuzzers")]
rt::forward!(VisitationBase as VisitAltAtVoid<not_equal_to, __value_visitor<__convert_to_bool<not_equal_to>>>: __visit_alt_at(__index: usize, __visitor: Ptr<__value_visitor<__convert_to_bool<not_equal_to>>>, __vs: Ptr<__impl<CopyAssignmentI8I32>>, __vs_2: Ptr<__impl<CopyAssignmentI8I32>>) -> bool = Self::__visit_alt_at_i32_not_equal_to);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0, DestroyClosureCopyableAny, Ptr<DtorCopyableAny>>: __visit_alt(__visitor: Ptr<DestroyClosureCopyableAny>, __vs: Ptr<DtorCopyableAny>) = Self::__visit_alt_copyable_any);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>, DestroyClosure<TraitsString>, Ptr<DtorStringTuple>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsString>>, __vs: Ptr<DtorStringTuple>) = Self::__visit_alt_copyable_any_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>, DestroyClosure<TraitsI8U8>, Ptr<__dtor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsI8U8>>, __vs: Ptr<__dtor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>) = Self::__visit_alt_element_of_impl_corpus_type);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>, DestroyClosure<TraitsI8U16>, Ptr<__dtor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsI8U16>>, __vs: Ptr<__dtor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>) = Self::__visit_alt_element_of_impl_corpus_type_2);
#[cfg(feature = "fuzzers")]
rt::forward!(VisitationBase as VisitAlt<__traits_2<i32, string>, UnionI32Available, DestroyClosure<__traits_2<i32, string>>, Ptr<__dtor<__traits_2<i32, string>, UnionI32Available>>>: __visit_alt(__visitor: Ptr<DestroyClosure<__traits_2<i32, string>>>, __vs: Ptr<__dtor<__traits_2<i32, string>, UnionI32Available>>) = Self::__visit_alt_i32);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>, DestroyClosure<TraitsASTNode>, Ptr<DtorASTNode>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsASTNode>>, __vs: Ptr<DtorASTNode>) = Self::__visit_alt_monostate);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsF64, UnionMonostateAvailable, DestroyClosure<TraitsF64>, Ptr<__dtor<TraitsF64, UnionMonostateAvailable>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsF64>>, __vs: Ptr<__dtor<TraitsF64, UnionMonostateAvailable>>) = Self::__visit_alt_monostate_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList, DestroyClosure<TraitsElementOfImplCorpusTypeVariant>, Ptr<__dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsElementOfImplCorpusTypeVariant>>, __vs: Ptr<__dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>) = Self::__visit_alt_variant);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<__traits_2<TupleVariant, TupleVariant>, UnionTupleList, DestroyClosure<__traits_2<TupleVariant, TupleVariant>>, Ptr<__dtor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>>: __visit_alt(__visitor: Ptr<DestroyClosure<__traits_2<TupleVariant, TupleVariant>>>, __vs: Ptr<__dtor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>) = Self::__visit_alt_variant_2);
rt::forward!(VisitationBase as VisitAlt<__traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<string>>, DestroyClosureString, Ptr<DtorStringBasicString>>: __visit_alt(__visitor: Ptr<DestroyClosureString>, __vs: Ptr<DtorStringBasicString>) = Self::__visit_alt_string);
rt::forward!(VisitationBase as VisitAlt<TraitsDuration, UnionDuration, DestroyClosure<TraitsDuration>, Ptr<__dtor<TraitsDuration, UnionDuration>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsDuration>>, __vs: Ptr<__dtor<TraitsDuration, UnionDuration>>) = Self::__visit_alt_duration);
rt::forward!(VisitationBase as VisitAlt<TraitsInstant, UnionInstant, DestroyClosure<TraitsInstant>, Ptr<__dtor<TraitsInstant, UnionInstant>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsInstant>>, __vs: Ptr<__dtor<TraitsInstant, UnionInstant>>) = Self::__visit_alt_instant);
rt::forward!(VisitationBase as VisitAlt<TraitsParsedDate, UnionParsedDate, DestroyClosure<TraitsParsedDate>, Ptr<__dtor<TraitsParsedDate, UnionParsedDate>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsParsedDate>>, __vs: Ptr<__dtor<TraitsParsedDate, UnionParsedDate>>) = Self::__visit_alt_parsed_date);
rt::forward!(VisitationBase as VisitAlt<TraitsParsedDateTime, UnionParsedDateTime, DestroyClosure<TraitsParsedDateTime>, Ptr<__dtor<TraitsParsedDateTime, UnionParsedDateTime>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsParsedDateTime>>, __vs: Ptr<__dtor<TraitsParsedDateTime, UnionParsedDateTime>>) = Self::__visit_alt_parsed_date_time);
rt::forward!(VisitationBase as VisitAlt<TraitsParsedZonedDateTime, UnionParsedZonedDateTime, DestroyClosure<TraitsParsedZonedDateTime>, Ptr<__dtor<TraitsParsedZonedDateTime, UnionParsedZonedDateTime>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsParsedZonedDateTime>>, __vs: Ptr<__dtor<TraitsParsedZonedDateTime, UnionParsedZonedDateTime>>) = Self::__visit_alt_parsed_zoned_date_time);
rt::forward!(VisitationBase as VisitAlt<TraitsPlainDate, UnionPlainDate, DestroyClosure<TraitsPlainDate>, Ptr<__dtor<TraitsPlainDate, UnionPlainDate>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsPlainDate>>, __vs: Ptr<__dtor<TraitsPlainDate, UnionPlainDate>>) = Self::__visit_alt_plain_date);
rt::forward!(VisitationBase as VisitAlt<TraitsPlainDateTime, UnionPlainDateTime, DestroyClosure<TraitsPlainDateTime>, Ptr<__dtor<TraitsPlainDateTime, UnionPlainDateTime>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsPlainDateTime>>, __vs: Ptr<__dtor<TraitsPlainDateTime, UnionPlainDateTime>>) = Self::__visit_alt_plain_date_time);
rt::forward!(VisitationBase as VisitAlt<TraitsPlainMonthDay, UnionPlainMonthDay, DestroyClosure<TraitsPlainMonthDay>, Ptr<__dtor<TraitsPlainMonthDay, UnionPlainMonthDay>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsPlainMonthDay>>, __vs: Ptr<__dtor<TraitsPlainMonthDay, UnionPlainMonthDay>>) = Self::__visit_alt_plain_month_day);
rt::forward!(VisitationBase as VisitAlt<TraitsPlainTime, UnionPlainTime, DestroyClosure<TraitsPlainTime>, Ptr<__dtor<TraitsPlainTime, UnionPlainTime>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsPlainTime>>, __vs: Ptr<__dtor<TraitsPlainTime, UnionPlainTime>>) = Self::__visit_alt_plain_time);
rt::forward!(VisitationBase as VisitAlt<TraitsPlainYearMonth, UnionPlainYearMonth, DestroyClosure<TraitsPlainYearMonth>, Ptr<__dtor<TraitsPlainYearMonth, UnionPlainYearMonth>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsPlainYearMonth>>, __vs: Ptr<__dtor<TraitsPlainYearMonth, UnionPlainYearMonth>>) = Self::__visit_alt_plain_year_month);
rt::forward!(VisitationBase as VisitAlt<TraitsProvider, UnionProvider, DestroyClosure<TraitsProvider>, Ptr<__dtor<TraitsProvider, UnionProvider>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsProvider>>, __vs: Ptr<__dtor<TraitsProvider, UnionProvider>>) = Self::__visit_alt_provider);
rt::forward!(VisitationBase as VisitAlt<TraitsZonedDateTime, UnionZonedDateTime, DestroyClosure<TraitsZonedDateTime>, Ptr<__dtor<TraitsZonedDateTime, UnionZonedDateTime>>>: __visit_alt(__visitor: Ptr<DestroyClosure<TraitsZonedDateTime>>, __vs: Ptr<__dtor<TraitsZonedDateTime, UnionZonedDateTime>>) = Self::__visit_alt_zoned_date_time);
rt::forward!(VisitationBase as VisitAlt<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<OwnedRelativeTo>>, DestroyClosureOwnedRelativeTo, Ptr<DtorOwnedRelativeTo>>: __visit_alt(__visitor: Ptr<DestroyClosureOwnedRelativeTo>, __vs: Ptr<DtorOwnedRelativeTo>) = Self::__visit_alt_owned_relative_to);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<__traits_3<FunctionType, StructType, ArrayType>, UnionFunctionType, DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>, Ptr<DtorArrayType>>: __visit_alt(__visitor: Ptr<DestroyClosure<__traits_3<FunctionType, StructType, ArrayType>>>, __vs: Ptr<DtorArrayType>) = Self::__visit_alt_function_type);

pub trait InvokeGenericConstructClosure<T, _Args1, U>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T);
}

pub trait GetAltBase<T, const IP: usize, U, _Vp, V, W>: Sized {
    unsafe fn __get_alt(__v: Ptr<__base<T>>) -> Ptr<__alt<IP, U>>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitationVariant {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __value_visitor<_Visitor> {
    pub __visitor: Ptr<_Visitor>,
}

impl<T: Copy> __value_visitor<__convert_to_bool<T>> {
    #[inline]
    pub unsafe fn call<const N: usize, U: Copy>(&self, __alts: __alt<N, U>, __alts_2: __alt<N, U>) -> bool
    where
        __convert_to_bool<T>: CallWithT1<U, Ptr<U>>,
    {
        __invoke_convert_to_bool::<_, _, U>(*self.__visitor, __alts.__value, __alts_2.__value)
    }

    #[inline]
    pub unsafe fn call_2(&self, __alts: Ptr<__alt<1, string>>, __alts_2: Ptr<__alt<1, string>>) -> bool
    where
        __convert_to_bool<T>: CallWithT1<Ptr<string>, Ptr<string>>,
    {
        __invoke_convert_to_bool::<T, Ptr<string>, string>(*self.__visitor, __alts.__value.p(), __alts_2.__value.p())
    }
}

impl VisitationVariant {
    #[inline]
    pub unsafe fn __visit_alt_at<T: Copy>(
        __index: usize,
        __visitor: Ptr<__value_visitor<__convert_to_bool<T>>>,
        __vs: Ptr<VariantI8I32>,
        __vs_2: Ptr<VariantI8I32>,
    ) -> bool
    where
        VisitationBase: VisitAltAtVoid<T, __value_visitor<__convert_to_bool<T>>>,
    {
        <VisitationBase as VisitAltAtVoid<T, __value_visitor<__convert_to_bool<T>>>>::__visit_alt_at(
            __index,
            __visitor,
            __vs.__impl.p(),
            __vs_2.__impl.p(),
        )
    }

    #[inline]
    pub unsafe fn __visit_value_at<T: Copy, U: Copy>(
        __index: usize,
        __visitor: Ptr<__convert_to_bool<T>>,
        __vs: Ptr<U>,
        __vs_2: Ptr<U>,
    ) -> bool
    where
        Self: VisitAltAtVoidVariant<T, U, __value_visitor<__convert_to_bool<T>>, Ptr<U>>,
    {
        <Self as VisitAltAtVoidVariant<T, U, __value_visitor<__convert_to_bool<T>>, Ptr<U>>>::__visit_alt_at(
            __index,
            Ptr::to(&mut Self::__make_value_visitor(__visitor)),
            __vs,
            __vs_2,
        )
    }

    #[inline]
    pub unsafe fn __make_value_visitor<T: Copy>(
        __visitor: Ptr<__convert_to_bool<T>>,
    ) -> __value_visitor<__convert_to_bool<T>> {
        __value_visitor::<__convert_to_bool<T>> { __visitor }
    }

    #[inline]
    pub unsafe fn __visit_alt_at_void(
        __index: usize,
        __visitor: Ptr<__value_visitor<__convert_to_bool<EqualToVoid>>>,
        __vs: Ptr<VariantBinaryOperationHint>,
        __vs_2: Ptr<VariantBinaryOperationHint>,
    ) -> bool {
        VisitationBase::__visit_alt_at_monostate(__index, __visitor, __vs.__impl.p(), __vs_2.__impl.p())
    }
}

pub trait VisitAltAtVoid<T, _Visitor>: Sized {
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: Ptr<_Visitor>,
        __vs: Ptr<__impl<CopyAssignmentI8I32>>,
        __vs_2: Ptr<__impl<CopyAssignmentI8I32>>,
    ) -> bool;
}

impl<T: Copy> VisitAltAtVoidVariant<T, VariantI8I32, __value_visitor<__convert_to_bool<T>>, Ptr<VariantI8I32>>
    for VisitationVariant
where
    VisitationBase: VisitAltAtVoid<T, __value_visitor<__convert_to_bool<T>>>,
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: Ptr<__value_visitor<__convert_to_bool<T>>>,
        __vs: Ptr<VariantI8I32>,
        __vs_2: Ptr<VariantI8I32>,
    ) -> bool {
        VisitationVariant::__visit_alt_at::<T>(__index, __visitor, __vs, __vs_2)
    }
}

rt::forward!(VisitationVariant as VisitAltAtVoidVariant<EqualToVoid, VariantBinaryOperationHint, __value_visitor<__convert_to_bool<EqualToVoid>>, Ptr<VariantBinaryOperationHint>>: __visit_alt_at(__index: usize, __visitor: Ptr<__value_visitor<__convert_to_bool<EqualToVoid>>>, __vs: Ptr<VariantBinaryOperationHint>, __vs_2: Ptr<VariantBinaryOperationHint>) -> bool = Self::__visit_alt_at_void);

pub trait VisitAltAtVoidVariant<T, U, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt_at(__index: usize, __visitor: Ptr<_Visitor>, __vs: _Vs0, __vs_2: _Vs0) -> bool;
}

impl<const N: usize, U: Copy, T: Copy> CallWith2Alts<__alt<N, U>, Ptr<__alt<N, U>>>
    for __value_visitor<__convert_to_bool<T>>
where
    __convert_to_bool<T>: CallWithT1<U, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn call(&self, __alts: __alt<N, U>, __alts_2: __alt<N, U>) -> bool {
        __value_visitor::<__convert_to_bool<T>>::call::<N, U>(self, __alts, __alts_2)
    }
}

impl<T: Copy> CallWith2Alts<Ptr<__alt<1, string>>, Ptr<__alt<1, string>>> for __value_visitor<__convert_to_bool<T>>
where
    __convert_to_bool<T>: CallWithT1<Ptr<string>, Ptr<string>>,
{
    #[inline(always)]
    unsafe fn call(&self, __alts: Ptr<__alt<1, string>>, __alts_2: Ptr<__alt<1, string>>) -> bool {
        __value_visitor::<__convert_to_bool<T>>::call_2(self, __alts, __alts_2)
    }
}

// Adding semi-colons in macro expansions helps clang-format to do a better job.
// This macro is used to avoid compilation errors due to "stray" semi-colons.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt<const INDEX: usize, _Tp> {
    pub __value: _Tp,
}

#[cfg(feature = "unittests")]
impl<const INDEX: usize> __alt<INDEX, CopyableAny> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn new_copyable_any(p1: in_place_t, __args: Ptr<CopyableAny>) -> Self {
        Self { __value: CopyableAny::new_copy(__args) }
    }
}

#[cfg(feature = "unittests")]
pub type AltElementOfImplCorpusTypeVariant =
    __alt<0, TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>;

#[cfg(feature = "unittests")]
impl<const INDEX: usize> __alt<INDEX, TupleVariant> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, __args: Ptr<TupleVariant>) { self.__value.construct_copy(__args); }

    #[inline]
    pub unsafe fn construct_list(&self, p1: in_place_t, __args: Ptr<TupleVariant>) {
        self.__value.construct_move(__args);
    }
}

impl<T: Copy> __alt<0, Ok<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Ok<T>: Destroy_3,
    {
        <Ok<T> as Destroy_3>::destroy(&self.__value);
    }
}

pub type AltDuration = __alt<0, Ok<unique_ptr<Duration, default_delete<Duration>>>>;

pub type AltInstant = __alt<0, Ok<unique_ptr<Instant, default_delete<Instant>>>>;

pub type AltParsedDate = __alt<0, Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>>>;

pub type AltParsedDateTime = __alt<0, Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>>;

pub type AltParsedZonedDateTime = __alt<0, Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>>;

pub type AltPlainDate = __alt<0, Ok<unique_ptr<PlainDate, default_delete<PlainDate>>>>;

pub type AltPlainDateTime = __alt<0, Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>>;

pub type AltPlainMonthDay = __alt<0, Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>>;

pub type AltPlainTime = __alt<0, Ok<unique_ptr<PlainTime, default_delete<PlainTime>>>>;

pub type AltPlainYearMonth = __alt<0, Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>>;

pub type AltProvider = __alt<0, Ok<unique_ptr<Provider, default_delete<Provider>>>>;

pub type AltZonedDateTime = __alt<0, Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>>;

#[cfg(feature = "unittests")]
pub type AltI8Variant = __alt<1, list<TupleI8Variant, allocator<TupleI8Variant>>>;

impl<const INDEX: usize, T: Copy> __alt<INDEX, list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
    {
        self.__value.destroy::<()>();
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, __args: Ptr<list<T, allocator<T>>>)
    where
        __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
    {
        self.__value.construct_copy(__args);
    }

    #[inline]
    pub unsafe fn construct_tuple(&self, p1: in_place_t, __args: Ptr<list<T, allocator<T>>>) {
        self.__value.construct_move(__args);
    }
}

impl<const INDEX: usize> __alt<INDEX, string> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }
}

#[cfg(feature = "unittests")]
pub type AltCopyableAny = __alt<1, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

impl<const INDEX: usize, T: Copy> __alt<INDEX, TupleList<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
    {
        self.__value.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, __args: Ptr<TupleList<list<T, allocator<T>>>>)
    where
        __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
    {
        self.__value.construct_copy(__args);
    }

    #[inline]
    pub unsafe fn construct_list(&self, p1: in_place_t, __args: Ptr<TupleList<list<T, allocator<T>>>>) {
        self.__value.construct_move(__args);
    }
}

#[cfg(feature = "unittests")]
pub type AltTuple = __alt<
    1,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AltRegexpDFAEdge = __alt<1, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>;

impl<const INDEX: usize, T: Copy> __alt<INDEX, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        Ptr<T>: DestroyAt<()>,
    {
        self.__value.destroy_2();
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new_4(p1: in_place_t, __args: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { __value: vector::new_copy(__args) }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new_5(p1: in_place_t, __args: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
    {
        Self { __value: vector::<T, allocator<T>>::new_copy_vector(__args) }
    }
}

#[cfg(feature = "unittests")]
pub type AltI8Tuple = __alt<2, list<TupleI8, allocator<TupleI8>>>;

pub type AltElementOfImplCorpusType = __alt<2, tuple_13<ElementOfImplCorpusType, u8, bool>>;

#[cfg(feature = "unittests")]
pub type AltString =
    __alt<2, TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type AltASTNode = __alt<2, vector<ASTNode, allocator<ASTNode>>>;

pub type AltU8 = __alt<3, vector<u8, allocator<u8>>>;

pub type AltU16 = __alt<3, vector<u16, allocator<u16>>>;

#[cfg(feature = "unittests")]
pub type AltIRObject = __alt<4, vector<IRObject, allocator<IRObject>>>;

pub trait Destroy_3: Sized {
    unsafe fn destroy(&self);
}

#[cfg(feature = "unittests")]
impl<const INDEX: usize> Destroy_2 for __alt<INDEX, CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(&self) { __alt::<INDEX, CopyableAny>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(AltElementOfImplCorpusTypeVariant as Destroy_2: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<const INDEX: usize> Destroy_2 for __alt<INDEX, TupleVariant> {
    #[inline(always)]
    unsafe fn destroy(&self) { __alt::<INDEX, TupleVariant>::destroy(self) }
}

impl<T: Copy> Destroy_2 for __alt<0, Ok<T>>
where
    Ok<T>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __alt::<0, Ok<T>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(__alt<0, FunctionType> as Destroy_2: destroy(&self) = Self::destroy);

impl<const INDEX: usize, T: Copy> Destroy_2 for __alt<INDEX, list<T, allocator<T>>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __alt::<INDEX, list<T, allocator<T>>>::destroy(self) }
}

impl<const INDEX: usize> Destroy_2 for __alt<INDEX, string> {
    #[inline(always)]
    unsafe fn destroy(&self) { __alt::<INDEX, string>::destroy(self) }
}

impl<const INDEX: usize, T: Copy> Destroy_2 for __alt<INDEX, TupleList<list<T, allocator<T>>>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __alt::<INDEX, TupleList<list<T, allocator<T>>>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(AltRegexpDFAEdge as Destroy_2: destroy(&self) = Self::destroy);

impl<T: Copy> Destroy_2 for __alt<3, vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn destroy(&self) { __alt::<3, vector<T, allocator<T>>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(__alt<1, StructType> as Destroy_2: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AltASTNode as Destroy_2: destroy(&self) = Self::destroy_2);
#[cfg(feature = "unittests")]
rt::forward!(AltIRObject as Destroy_2: destroy(&self) = Self::destroy_2);

impl<const INDEX: usize, _Tp: Copy> __alt<INDEX, _Tp> {
    #[inline]
    pub unsafe fn new(p1: in_place_t, __args: _Tp) -> Self { Self { __value: __args } }

    #[inline]
    pub unsafe fn new_2<T: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: NewWithZone<T, false, (), (), (), false>,
    {
        Self { __value: <_Tp as NewWithZone<T, false, (), (), (), false>>::new(__args) }
    }

    #[inline]
    pub unsafe fn new_3(p1: in_place_t, __args: Ptr<_Tp>) -> Self { Self { __value: *__args } }

    #[inline]
    pub unsafe fn from_in_place_t(p1: in_place_t) -> Self
    where
        _Tp: v8_maybe::New,
    {
        Self { __value: <_Tp as v8_maybe::New>::new() }
    }
}

impl __alt<2, Ptr<OpIndex>> {
    #[inline]
    pub unsafe fn new_v_ptr_ref<T: Copy>(p1: in_place_t, __args: Ptr<V<T>>) -> Self { Self { __value: __args.cast() } }
}

#[cfg(feature = "fuzzers")]
rt::forward!(__alt<0, i32> as NewInPlaceT: new(p1: in_place_t) -> Self = Self::from_0);
#[cfg(feature = "unittests")]
rt::forward!(__alt<0, monostate> as NewInPlaceT: new(p1: in_place_t) -> Self = Self::from_0);
#[cfg(feature = "unittests")]
rt::forward!(AltElementOfImplCorpusTypeVariant as ConstructElementOfImplCorpusType<Ptr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>>: construct(&self, p1: in_place_t, __args: Ptr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(AltElementOfImplCorpusTypeVariant as ConstructElementOfImplCorpusType<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>: construct(&self, p1: in_place_t, __args: Ptr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>) = Self::construct_element_of_impl_corpus_type);

#[cfg(feature = "unittests")]
impl<const INDEX: usize> Construct<TupleVariant, Ptr<TupleVariant>> for __alt<INDEX, TupleVariant> {
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<TupleVariant>) {
        __alt::<INDEX, TupleVariant>::construct(self, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<const INDEX: usize> Construct<TupleVariant, TupleVariant> for __alt<INDEX, TupleVariant> {
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<TupleVariant>) {
        __alt::<INDEX, TupleVariant>::construct_list(self, p1, __args)
    }
}

impl<T: Copy, const INDEX: usize> Construct<list<T, allocator<T>>, Ptr<list<T, allocator<T>>>>
    for __alt<INDEX, list<T, allocator<T>>>
where
    __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<list<T, allocator<T>>>) {
        __alt::<INDEX, list<T, allocator<T>>>::construct(self, p1, __args)
    }
}

impl<T: Copy, const INDEX: usize> Construct<list<T, allocator<T>>, list<T, allocator<T>>>
    for __alt<INDEX, list<T, allocator<T>>>
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<list<T, allocator<T>>>) {
        __alt::<INDEX, list<T, allocator<T>>>::construct_tuple(self, p1, __args)
    }
}

impl<T: Copy, const INDEX: usize> Construct<TupleList<list<T, allocator<T>>>, Ptr<TupleList<list<T, allocator<T>>>>>
    for __alt<INDEX, TupleList<list<T, allocator<T>>>>
where
    __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<TupleList<list<T, allocator<T>>>>) {
        __alt::<INDEX, TupleList<list<T, allocator<T>>>>::construct(self, p1, __args)
    }
}

impl<T: Copy, const INDEX: usize> Construct<TupleList<list<T, allocator<T>>>, TupleList<list<T, allocator<T>>>>
    for __alt<INDEX, TupleList<list<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<TupleList<list<T, allocator<T>>>>) {
        __alt::<INDEX, TupleList<list<T, allocator<T>>>>::construct_list(self, p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__alt<2, f64> as NewInPlaceT: new(p1: in_place_t) -> Self = Self::from_2);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2<const DESTRUCTIBLE_TRAIT: i32, const INDEX: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTriviallyAvailable_2<T, const INDEX: usize, _Types0> {
    pub __tail: T,
    pub _of: PhantomData<_Types0>,
}

impl<T: Copy, const INDEX: usize, _Types0: Copy> UnionTriviallyAvailable_2<T, INDEX, _Types0> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__tail as *mut i8) }

    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<INDEX, _Types0>> {
        Ptr::new(&raw const self.__tail as *mut __alt<INDEX, _Types0>)
    }
}

pub type UnionI8 = UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, ElementOfImplCorpusType, 2>, 0, i8>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0<T, _Types1, _Types0> {
    pub __tail: UnionTriviallyAvailable_2<T, 1, _Types1>,
    pub _of: PhantomData<(_Types1, _Types0)>,
}

impl<T: Copy, _Types1: Copy, _Types0: Copy> __union_0<T, _Types1, _Types0> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__tail as *mut i8) }

    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<0, _Types0>> { Ptr::new(&raw const self.__tail as *mut __alt<0, _Types0>) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTriviallyAvailable<const INDEX: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub __head: __alt<INDEX, _Types0>,
    pub _of: PhantomData<_Types1>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionTriviallyAvailable<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__head as *mut i8) }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<UnionTriviallyAvailable_3<N, _Types1, M>> {
        Ptr::new(&raw const self.__head as *mut UnionTriviallyAvailable_3<N, _Types1, M>)
    }
}

pub type UnionElementOfImplCorpusTypeI32 = UnionTriviallyAvailable<0, ElementOfImplCorpusType, i32, 1, 2>;

pub type UnionElementOfImplCorpusTypeU32 = UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>;

#[cfg(feature = "unittests")]
pub type UnionExitCodeT = UnionTriviallyAvailable<0, ExitCodeT, SignalT, 1, 2>;

pub type UnionI32TriviallyAvailable = UnionTriviallyAvailable<0, i32, pair<Register, ValueKind>, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionMonostateTriviallyAvailable {
    pub __dummy: i8,
}

impl UnionMonostateTriviallyAvailable {
    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<0, monostate>> {
        Ptr::new(&raw const self.__dummy as *mut __alt<0, monostate>)
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<UnionCompareOperationHint> {
        Ptr::new(&raw const self.__dummy as *mut UnionCompareOperationHint)
    }
}

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeTuple0 = UnionTriviallyAvailable_2<
    UnionTriviallyAvailable_3<1, tuple::TupleElementOfImplCorpusTypeVariant, 2>,
    0,
    tuple_1_3,
>;

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeVariant =
    UnionTriviallyAvailable<0, TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_3>, 1, 2>;

pub type UnionBool = UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, Err<TemporalError>, 2>, 0, Ok<bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionOk<_Types0> {
    pub bytes: [u64; 4],
    pub _of: PhantomData<_Types0>,
}

impl<_Types0: Copy> UnionOk<_Types0> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.bytes as *mut i8) }

    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<0, _Types0>> { Ptr::new(&raw const self.bytes as *mut __alt<0, _Types0>) }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<UnionTriviallyAvailable_3<1, Err<TemporalError>, 2>> {
        Ptr::new(&raw const self.bytes as *mut UnionTriviallyAvailable_3<1, Err<TemporalError>, 2>)
    }
}

pub type UnionI8Ok = UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, Err<TemporalError>, 2>, 0, Ok<i8>>;

pub type UnionTimeZone =
    UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, Err<TemporalError>, 2>, 0, Ok<TimeZone>>;

pub type UnionWasmModuleObject = UnionTriviallyAvailable<0, Local<WasmModuleObject>, Local<Value>, 1, 2>;

pub type UnionPageIterator = UnionTriviallyAvailable<0, ConstPageIterator, ConstLargePageIterator, 1, 2>;

pub type UnionZone = UnionTriviallyAvailable<0, Ptr<Zone>, Ptr<AccountingAllocator>, 1, 2>;

pub type UnionOptionMatchWildcardChangeOpAssumption = __union_0<
    UnionTriviallyAvailable_3<2, Ptr<ChangeOpAssumption>, 3>,
    ChangeOpAssumption,
    OptionMatchWildcard<ChangeOpAssumption>,
>;

pub type UnionOptionMatchWildcardChangeOpKind =
    __union_0<UnionTriviallyAvailable_3<2, Ptr<ChangeOpKind>, 3>, ChangeOpKind, OptionMatchWildcard<ChangeOpKind>>;

pub type UnionOptionMatchWildcardRegisterRepresentation = __union_0<
    UnionTriviallyAvailable_3<2, Ptr<RegisterRepresentation>, 3>,
    RegisterRepresentation,
    OptionMatchWildcard<RegisterRepresentation>,
>;

pub type UnionOptionMatchWildcardWordBinopOpKind = __union_0<
    UnionTriviallyAvailable_3<2, Ptr<WordBinopOpKind>, 3>,
    WordBinopOpKind,
    OptionMatchWildcard<WordBinopOpKind>,
>;

pub type UnionOptionMatchWildcardWordRepresentation = __union_0<
    UnionTriviallyAvailable_3<2, Ptr<WordRepresentation>, 3>,
    WordRepresentation,
    OptionMatchWildcard<WordRepresentation>,
>;

pub type UnionValueMatchWildcard =
    __union_0<UnionTriviallyAvailable_3<2, Ptr<OpIndex>, 3>, OpIndex, ValueMatchWildcardWord>;

pub type UnionFlag = UnionTriviallyAvailable<0, Flag, Flag, 1, 2>;

pub type UnionGenericKind = UnionTriviallyAvailable<0, GenericKind, u32, 1, 2>;

#[cfg(feature = "testing")]
pub type UnionWasmValuePrintSymbol = UnionTriviallyAvailable<0, WasmValue, PrintSymbol, 1, 2>;

pub type UnionWasmValueMessageTemplate = UnionTriviallyAvailable<0, WasmValue, MessageTemplate, 1, 2>;

#[cfg(feature = "unittests")]
pub type UnionNumType = UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, RefType, 2>, 0, NumType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTriviallyAvailable_3<const INDEX: usize, _Types0, const N: usize> {
    pub __head: __alt<INDEX, _Types0>,
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionTriviallyAvailable_3<INDEX, _Types0, N> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__head as *mut i8) }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<__union_0_2<{ trait_::TRIVIALLY_AVAILABLE }, N>> {
        Ptr::new(&raw const self.__head as *mut __union_0_2<{ trait_::TRIVIALLY_AVAILABLE }, N>)
    }
}

pub trait NewInPlaceIndexTPrintSymbol<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self;
}

pub type UnionRegister = UnionTriviallyAvailable_3<1, pair<Register, ValueKind>, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionCompareOperationHint {
    pub __dummy: i8,
}

impl UnionCompareOperationHint {
    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<1, CompareOperationHint>> {
        Ptr::new(&raw const self.__dummy as *mut __alt<1, CompareOperationHint>)
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<UnionBinaryOperationHint> {
        Ptr::new(&raw const self.__dummy as *mut UnionBinaryOperationHint)
    }
}

pub type UnionTimedHistogramUpdate = UnionTriviallyAvailable<1, TimedHistogramUpdate, StatsCounterUpdate, 2, 3>;

pub type UnionChangeOpAssumption =
    UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<2, Ptr<ChangeOpAssumption>, 3>, 1, ChangeOpAssumption>;

pub type UnionChangeOpKind =
    UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<2, Ptr<ChangeOpKind>, 3>, 1, ChangeOpKind>;

pub type UnionOpIndex = UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<2, Ptr<OpIndex>, 3>, 1, OpIndex>;

pub type UnionRegisterRepresentation =
    UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<2, Ptr<RegisterRepresentation>, 3>, 1, RegisterRepresentation>;

pub type UnionWordBinopOpKind =
    UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<2, Ptr<WordBinopOpKind>, 3>, 1, WordBinopOpKind>;

pub type UnionWordRepresentation =
    UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<2, Ptr<WordRepresentation>, 3>, 1, WordRepresentation>;

pub type UnionElementOfImplCorpusTypeTuple2 =
    UnionTriviallyAvailable_3<2, tuple_13<ElementOfImplCorpusType, u8, bool>, 3>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionBinaryOperationHint {
    pub __dummy: i8,
}

impl UnionBinaryOperationHint {
    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<2, BinaryOperationHint>> {
        Ptr::new(&raw const self.__dummy as *mut __alt<2, BinaryOperationHint>)
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<__union_0_2<{ trait_::TRIVIALLY_AVAILABLE }, 3>> {
        Ptr::new(&raw const self.__dummy as *mut __union_0_2<{ trait_::TRIVIALLY_AVAILABLE }, 3>)
    }
}

pub type UnionOpIndexPtrF32 = UnionTriviallyAvailable<2, Ptr<OpIndex>, f32, 3, 4>;

pub type UnionOpIndexPtrU32 = UnionTriviallyAvailable<2, Ptr<OpIndex>, u32, 3, 4>;

pub type UnionOpIndexPtrUsize = UnionTriviallyAvailable<2, Ptr<OpIndex>, usize, 3, 4>;

impl<U: Copy, V: Copy, T: Copy, const INDEX: usize, _Types0: Copy> NewWithInPlaceIndexTAndArgs<1, U, V>
    for UnionTriviallyAvailable_2<T, INDEX, _Types0>
where
    T: NewInPlaceIndexTPrintSymbol<U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: U) -> Self {
        UnionTriviallyAvailable_2::<T, INDEX, _Types0>::new::<U, V>(p1, __args)
    }
}

impl<_Types0: Copy, T: Copy, const N: usize, _Types1: Copy, const M: usize, const INDEX: usize>
    NewWithIsolate<in_place_index_t<0>, _Types0, T>
    for UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<N, _Types1, M>, INDEX, _Types0>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        UnionTriviallyAvailable_2::<UnionTriviallyAvailable_3<N, _Types1, M>, INDEX, _Types0>::new_2(p1, __args)
    }
}

impl<_Types1: Copy, T: Copy, _Types2: Copy, _Types0: Copy> NewWithInPlaceIndexTAndArgs<1, _Types1, T>
    for __union_0<UnionTriviallyAvailable_3<2, _Types2, 3>, _Types1, _Types0>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        __union_0::<UnionTriviallyAvailable_3<2, _Types2, 3>, _Types1, _Types0>::new_copy_2(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType> as NewWithInPlaceIndexTAndArgs<2, Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>, tuple_13<ElementOfImplCorpusType, u8, bool>>: new(p1: in_place_index_t<2>, __args: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>) -> Self = Self::new_copy_element_of_impl_corpus_type);

impl<_Types0: Copy, _Types2: Copy, _Types1: Copy> NewWithIsolate<in_place_index_t<0>, _Types0, _Types0>
    for __union_0<UnionTriviallyAvailable_3<2, _Types2, 3>, _Types1, _Types0>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        __union_0::<UnionTriviallyAvailable_3<2, _Types2, 3>, _Types1, _Types0>::new(p1, __args)
    }
}

impl<_Types1: Copy, T: Copy, const INDEX: usize, _Types0: Copy, const N: usize, const M: usize>
    NewWithInPlaceIndexTAndArgs<1, _Types1, T> for UnionTriviallyAvailable<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        UnionTriviallyAvailable::<INDEX, _Types0, _Types1, N, M>::new(p1, __args)
    }
}

impl<_Types0: Copy, T: Copy, _Types1: Copy> NewWithIsolate<in_place_index_t<0>, _Types0, T>
    for UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        UnionTriviallyAvailable::<0, _Types0, _Types1, 1, 2>::new_3(p1, __args)
    }
}

rt::forward!(UnionMonostateTriviallyAvailable as NewWithInPlaceIndexTAndArgs<1, CompareOperationHint, Ptr<CompareOperationHint>>: new(p1: in_place_index_t<1>, __args: CompareOperationHint) -> Self = Self::new_1);
rt::forward!(UnionMonostateTriviallyAvailable as NewWithInPlaceIndexTAndArgs<2, BinaryOperationHint, Ptr<BinaryOperationHint>>: new(p1: in_place_index_t<2>, __args: BinaryOperationHint) -> Self = Self::new_2);
rt::forward!(UnionMonostateTriviallyAvailable as NewWithIsolate<in_place_index_t<0>, monostate, monostate>: new(p1: in_place_index_t<0>, __args: monostate) -> Self = Self::new_monostate);

impl<T: Copy> NewWithInPlaceIndexTAndArgs<1, Ptr<Err<TemporalError>>, Err<TemporalError>> for UnionOk<Ok<T>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: Ptr<Err<TemporalError>>) -> Self {
        UnionOk::<Ok<T>>::new(p1, __args)
    }
}

impl<T: Copy> NewWithIsolate<in_place_index_t<0>, Ok<T>, Ok<T>> for UnionOk<Ok<T>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Ok<T>) -> Self { UnionOk::<Ok<T>>::new_ok(p1, __args) }
}

rt::forward!(UnionTriviallyAvailable_2<UnionTimedHistogramUpdate, 0, HistogramUpdate> as NewWithInPlaceIndexTAndArgs<2, Ptr<StatsCounterUpdate>, StatsCounterUpdate>: new(p1: in_place_index_t<2>, __args: Ptr<StatsCounterUpdate>) -> Self = Self::new_stats_counter_update);

impl<T: Copy> NewWithInPlaceIndexTAndArgs<2, Ptr<T>, Ptr<Ptr<T>>>
    for __union_0<UnionTriviallyAvailable_3<2, Ptr<T>, 3>, T, OptionMatchWildcard<T>>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: Ptr<T>) -> Self {
        __union_0::<UnionTriviallyAvailable_3<2, Ptr<T>, 3>, T, OptionMatchWildcard<T>>::new_copy::<T>(p1, __args)
    }
}

impl<T: Copy, U: Copy> NewWithInPlaceIndexTAndArgs<2, Ptr<V<T>>, Ptr<Ptr<V<T>>>>
    for __union_0<UnionTriviallyAvailable<2, Ptr<OpIndex>, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: Ptr<V<T>>) -> Self {
        __union_0::<UnionTriviallyAvailable<2, Ptr<OpIndex>, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>::new_copy::<V<T>>(
            p1, __args,
        )
    }
}

rt::forward!(UnionValueMatchWildcard as NewWithInPlaceIndexTAndArgs<2, Ptr<V<Word>>, Ptr<Ptr<V<Word>>>>: new(p1: in_place_index_t<2>, __args: Ptr<V<Word>>) -> Self = Self::new_copy_word);
rt::forward!(__union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>> as NewWithInPlaceIndexTAndArgs<3, u32, Ptr<u32>>: new(p1: in_place_index_t<3>, __args: u32) -> Self = Self::new_copy_u32);

impl<_Types0: Copy, T: Copy, const INDEX: usize, const N: usize> NewInPlaceIndexTPrintSymbol<_Types0, T>
    for UnionTriviallyAvailable_3<INDEX, _Types0, N>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        UnionTriviallyAvailable_3::<INDEX, _Types0, N>::new_3(p1, __args)
    }
}

impl<T: Copy, _Types1: Copy> NewInPlaceIndexTPrintSymbol<Ptr<V<T>>, Ptr<Ptr<V<T>>>>
    for UnionTriviallyAvailable<2, Ptr<OpIndex>, _Types1, 3, 4>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Ptr<V<T>>) -> Self {
        UnionTriviallyAvailable::<2, Ptr<OpIndex>, _Types1, 3, 4>::new_v_ptr_ref::<T>(p1, __args)
    }
}

impl<T: Copy, const INDEX: usize, _Types0: Copy> UnionTriviallyAvailable_2<T, INDEX, _Types0> {
    #[inline]
    pub unsafe fn new<U: Copy, V: Copy>(p1: in_place_index_t<1>, __args: U) -> Self
    where
        T: NewInPlaceIndexTPrintSymbol<U, V>,
    {
        Self { __tail: <T as NewInPlaceIndexTPrintSymbol<U, V>>::new(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }
}

impl<const N: usize, _Types1: Copy, const M: usize, const INDEX: usize, _Types0: Copy>
    UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<N, _Types1, M>, INDEX, _Types0>
{
    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let this = Self { __tail: rt::room::<UnionTriviallyAvailable_3<N, _Types1, M>>(), _of: PhantomData };
        *this.__head().m() = __alt::new(IN_PLACE, __args);
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: in_place_index_t<1>, __args: Ptr<_Types1>) -> Self {
        Self { __tail: UnionTriviallyAvailable_3::new(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }
}

impl<_Types2: Copy, _Types1: Copy, _Types0: Copy>
    __union_0<UnionTriviallyAvailable_3<2, _Types2, 3>, _Types1, _Types0>
{
    #[inline]
    pub unsafe fn new_copy_2(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        Self { __tail: UnionTriviallyAvailable_2::new_2(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let this = Self {
            __tail: rt::room::<UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<2, _Types2, 3>, 1, _Types1>>(),
            _of: PhantomData,
        };
        *this.__head().m() = __alt::new(IN_PLACE, __args);
        this
    }
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionTriviallyAvailable<INDEX, _Types0, _Types1, N, M>
{
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        let this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: PhantomData };
        *this.__tail().m() = UnionTriviallyAvailable_3::new_3(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, __args: Ptr<_Types0>) -> Self {
        Self { __head: __alt::new_3(IN_PLACE, __args), _of: PhantomData }
    }
}

impl<_Types0: Copy, _Types1: Copy> UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2> {
    #[inline]
    pub unsafe fn new_3(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        Self { __head: __alt::new(IN_PLACE, __args), _of: PhantomData }
    }
}

impl UnionMonostateTriviallyAvailable {
    #[inline]
    pub unsafe fn new_1(p1: in_place_index_t<1>, __args: CompareOperationHint) -> Self {
        let this = Self { __dummy: 0 };
        *this.__tail().m() = UnionCompareOperationHint::new_compare_operation_hint(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<2>, __args: BinaryOperationHint) -> Self {
        let this = Self { __dummy: 0 };
        *this.__tail().m() = UnionCompareOperationHint::new(IN_PLACE_INDEX_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_monostate(p1: in_place_index_t<0>, __args: monostate) -> Self {
        let this = Self { __dummy: 0 };
        *this.__head().m() = __alt::new(IN_PLACE, __args);
        this
    }
}

impl<T: Copy> UnionOk<Ok<T>> {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<1>, __args: Ptr<Err<TemporalError>>) -> Self {
        let this = Self { bytes: [0; 4], _of: PhantomData };
        *this.__tail().m() = UnionTriviallyAvailable_3::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_ok(p1: in_place_index_t<0>, __args: Ok<T>) -> Self {
        let this = Self { bytes: [0; 4], _of: PhantomData };
        *this.__head().m() = __alt::new(IN_PLACE, __args);
        this
    }
}

impl<T: Copy, _Types0: Copy> UnionTriviallyAvailable_2<T, 0, _Types0> {
    #[inline]
    pub unsafe fn new_move_2(p1: in_place_index_t<0>, __args: Ptr<_Types0>) -> Self {
        let this = Self { __tail: rt::room::<T>(), _of: PhantomData };
        *this.__head().m() = __alt::new_3(IN_PLACE, __args);
        this
    }
}

impl UnionTriviallyAvailable_2<UnionTimedHistogramUpdate, 0, HistogramUpdate> {
    #[inline]
    pub unsafe fn new_timed_histogram_update(p1: in_place_index_t<1>, __args: Ptr<TimedHistogramUpdate>) -> Self {
        Self { __tail: UnionTimedHistogramUpdate::new_2(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_stats_counter_update(p1: in_place_index_t<2>, __args: Ptr<StatsCounterUpdate>) -> Self {
        Self { __tail: UnionTimedHistogramUpdate::new_stats_counter_update(IN_PLACE_INDEX_1, __args), _of: PhantomData }
    }
}

impl<T: Copy, _Types1: Copy, _Types0: Copy> __union_0<T, _Types1, _Types0> {
    #[inline]
    pub unsafe fn new_copy<U: Copy>(p1: in_place_index_t<2>, __args: Ptr<U>) -> Self
    where
        T: NewInPlaceIndexTPrintSymbol<Ptr<U>, Ptr<Ptr<U>>>,
    {
        Self {
            __tail: UnionTriviallyAvailable_2::<T, 1, _Types1>::new::<Ptr<U>, Ptr<Ptr<U>>>(IN_PLACE_INDEX_1, __args),
            _of: PhantomData,
        }
    }
}

impl UnionValueMatchWildcard {
    #[inline]
    pub unsafe fn new_copy_word(p1: in_place_index_t<2>, __args: Ptr<V<Word>>) -> Self {
        Self { __tail: UnionOpIndex::new_word(IN_PLACE_INDEX_1, __args), _of: PhantomData }
    }
}

impl __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>> {
    #[inline]
    pub unsafe fn new_copy_u32(p1: in_place_index_t<3>, __args: u32) -> Self {
        Self {
            __tail: UnionTriviallyAvailable_2::<UnionOpIndexPtrU32, 1, OpIndex>::new_u32(IN_PLACE_INDEX_2, __args),
            _of: PhantomData,
        }
    }
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionTriviallyAvailable_3<INDEX, _Types0, N> {
    #[inline]
    pub unsafe fn new_3(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        Self { __head: __alt::new(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: Ptr<_Types0>) -> Self {
        Self { __head: __alt::new_3(IN_PLACE, __args) }
    }
}

impl UnionCompareOperationHint {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<1>, __args: BinaryOperationHint) -> Self {
        let this = Self { __dummy: 0 };
        *this.__tail().m() = UnionBinaryOperationHint::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_compare_operation_hint(p1: in_place_index_t<0>, __args: CompareOperationHint) -> Self {
        let this = Self { __dummy: 0 };
        *this.__head().m() = __alt::new(IN_PLACE, __args);
        this
    }
}

impl UnionTimedHistogramUpdate {
    #[inline]
    pub unsafe fn new_stats_counter_update(p1: in_place_index_t<1>, __args: Ptr<StatsCounterUpdate>) -> Self {
        let this = Self { __head: rt::room!(__alt<1, TimedHistogramUpdate>), _of: PhantomData };
        *this.__tail().m() = UnionTriviallyAvailable_3::new(IN_PLACE_INDEX_0, __args);
        this
    }
}

impl UnionTriviallyAvailable_2<UnionOpIndexPtrU32, 1, OpIndex> {
    #[inline]
    pub unsafe fn new_u32(p1: in_place_index_t<2>, __args: u32) -> Self {
        Self { __tail: UnionOpIndexPtrU32::new(IN_PLACE_INDEX_1, __args), _of: PhantomData }
    }
}

impl UnionOpIndex {
    #[inline]
    pub unsafe fn new_word(p1: in_place_index_t<1>, __args: Ptr<V<Word>>) -> Self {
        Self {
            __tail: UnionTriviallyAvailable_3::<2, Ptr<OpIndex>, 3>::new_2(IN_PLACE_INDEX_0, __args),
            _of: PhantomData,
        }
    }
}

impl UnionBinaryOperationHint {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: BinaryOperationHint) -> Self {
        let this = Self { __dummy: 0 };
        *this.__head().m() = __alt::new(IN_PLACE, __args);
        this
    }
}

impl<_Types1: Copy> UnionTriviallyAvailable<2, Ptr<OpIndex>, _Types1, 3, 4> {
    #[inline]
    pub unsafe fn new_v_ptr_ref<T: Copy>(p1: in_place_index_t<0>, __args: Ptr<V<T>>) -> Self {
        Self { __head: __alt::new_v_ptr_ref(IN_PLACE, __args), _of: PhantomData }
    }
}

impl UnionTriviallyAvailable_3<2, Ptr<OpIndex>, 3> {
    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, __args: Ptr<V<Word>>) -> Self {
        Self { __head: __alt::new_v_ptr_ref(IN_PLACE, __args) }
    }
}

pub trait NewInPlaceT: Sized {
    unsafe fn new(p1: in_place_t) -> Self;
}

#[cfg(feature = "unittests")]
pub trait ConstructElementOfImplCorpusType<_Args0>: Sized {
    unsafe fn construct(
        &self,
        p1: in_place_t,
        __args: Ptr<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        >,
    );
}

pub trait Construct<_Tp, _Args0>: Sized {
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<_Tp>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable<T, const INDEX: usize, _Types0 = ElementOfImplCorpusType> {
    pub __tail: T,
    pub _of: PhantomData<_Types0>,
}

impl<T: Copy, const INDEX: usize, _Types0: Copy> UnionAvailable<T, INDEX, _Types0> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__tail as *mut i8) }

    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<INDEX, _Types0>> {
        Ptr::new(&raw const self.__tail as *mut __alt<INDEX, _Types0>)
    }
}

pub type UnionI32Available = UnionAvailable<UnionAvailable_3<1, string, 2>, 0, i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable_2<const N: usize, const INDEX: usize, _Types0, T = UnionAvailable_3<1, Err<TemporalError>, 2>>
{
    pub bytes: [u64; N],
    pub _of: PhantomData<(_Types0, T)>,
}

impl<const N: usize, const INDEX: usize, _Types0: Copy, T: Copy> UnionAvailable_2<N, INDEX, _Types0, T> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.bytes as *mut i8) }

    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<INDEX, _Types0>> {
        Ptr::new(&raw const self.bytes as *mut __alt<INDEX, _Types0>)
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<T> { Ptr::new(&raw const self.bytes as *mut T) }
}

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeList = UnionAvailable_2<
    9,
    0,
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    UnionTupleVariant,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union<const INDEX: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub __head: __alt<INDEX, _Types0>,
    pub _of: PhantomData<_Types1>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __union<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__head as *mut i8) }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<UnionAvailable_3<N, _Types1, M>> {
        Ptr::new(&raw const self.__head as *mut UnionAvailable_3<N, _Types1, M>)
    }
}

#[cfg(feature = "unittests")]
pub type UnionTupleList = __union<0, TupleVariant, TupleVariant, 1, 2>;

pub type UnionDuration = UnionAvailable_2<4, 0, Ok<unique_ptr<Duration, default_delete<Duration>>>>;

pub type UnionInstant = UnionAvailable_2<4, 0, Ok<unique_ptr<Instant, default_delete<Instant>>>>;

pub type UnionParsedDate = UnionAvailable_2<4, 0, Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>>>;

pub type UnionParsedDateTime = UnionAvailable_2<4, 0, Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>>;

pub type UnionParsedZonedDateTime =
    UnionAvailable_2<4, 0, Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>>;

pub type UnionPlainDate = UnionAvailable_2<4, 0, Ok<unique_ptr<PlainDate, default_delete<PlainDate>>>>;

pub type UnionPlainDateTime = UnionAvailable_2<4, 0, Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>>;

pub type UnionPlainMonthDay = UnionAvailable_2<4, 0, Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>>;

pub type UnionPlainTime = UnionAvailable_2<4, 0, Ok<unique_ptr<PlainTime, default_delete<PlainTime>>>>;

pub type UnionPlainYearMonth = UnionAvailable_2<4, 0, Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionProvider {
    pub __head: AltProvider,
}

impl UnionProvider {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__head as *mut i8) }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<UnionMonostateErr> { Ptr::new(&raw const self.__head as *mut UnionMonostateErr) }
}

pub type UnionZonedDateTime = UnionAvailable_2<4, 0, Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1<_Types0, _Types1, _Types2> {
    pub __head: __alt<1, _Types0>,
    pub _of: PhantomData<(_Types1, _Types2)>,
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> __union_1<_Types0, _Types1, _Types2> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__head as *mut i8) }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<__union<2, _Types1, _Types2, 3, 4>> {
        Ptr::new(&raw const self.__head as *mut __union<2, _Types1, _Types2, 3, 4>)
    }
}

#[cfg(feature = "unittests")]
pub trait NewInPlaceIndexTCopyableAnyCopy<_Args0>: Sized {
    unsafe fn new(
        p1: in_place_index_t<0>,
        __args: Ptr<CopyableAny>,
    ) -> __union_1<CopyableAny, CopyableAny, CopyableAny>;
}

#[cfg(feature = "unittests")]
pub type UnionI8VariantU8 = __union_1<
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    list<TupleI8, allocator<TupleI8>>,
    vector<u8, allocator<u8>>,
>;

#[cfg(feature = "unittests")]
pub type UnionI8VariantU16 = __union_1<
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    list<TupleI8, allocator<TupleI8>>,
    vector<u16, allocator<u16>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable_3<const INDEX: usize, _Types0, const N: usize> {
    pub __head: __alt<INDEX, _Types0>,
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionAvailable_3<INDEX, _Types0, N> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> Ptr<i8> { Ptr::new(&raw const self.__head as *mut i8) }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<__union_0_2<{ trait_::AVAILABLE }, N>> {
        Ptr::new(&raw const self.__head as *mut __union_0_2<{ trait_::AVAILABLE }, N>)
    }
}

pub trait NewInPlaceIndexT<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self;
}

#[cfg(feature = "unittests")]
pub type UnionCopyableAnyList = __union<
    1,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    2,
    3,
>;

#[cfg(feature = "unittests")]
pub type UnionTupleVariant = UnionAvailable<
    UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>,
    1,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type UnionRegexpDFAEdge =
    __union<1, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, vector<ASTNode, allocator<ASTNode>>, 2, 3>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionMonostateErr {
    pub __dummy: i8,
}

impl UnionMonostateErr {
    #[inline(always)]
    pub unsafe fn __head(&self) -> Ptr<__alt<1, Err<monostate>>> {
        Ptr::new(&raw const self.__dummy as *mut __alt<1, Err<monostate>>)
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> Ptr<__union_0_2<{ trait_::AVAILABLE }, 2>> {
        Ptr::new(&raw const self.__dummy as *mut __union_0_2<{ trait_::AVAILABLE }, 2>)
    }
}

#[cfg(feature = "unittests")]
pub type UnionStructType = UnionAvailable_2<4, 1, StructType, UnionAvailable_3<2, ArrayType, 3>>;

#[cfg(feature = "unittests")]
pub type UnionCopyableAny2 = __union<2, CopyableAny, CopyableAny, 3, 4>;

#[cfg(feature = "unittests")]
pub type UnionI8TupleU8 = __union<2, list<TupleI8, allocator<TupleI8>>, vector<u8, allocator<u8>>, 3, 4>;

#[cfg(feature = "unittests")]
pub type UnionI8TupleU16 = __union<2, list<TupleI8, allocator<TupleI8>>, vector<u16, allocator<u16>>, 3, 4>;

#[cfg(feature = "unittests")]
pub type UnionStringTuple = UnionAvailable_3<
    2,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    3,
>;

#[cfg(feature = "unittests")]
pub type UnionASTNode = UnionAvailable_3<2, vector<ASTNode, allocator<ASTNode>>, 3>;

#[cfg(feature = "unittests")]
pub type UnionStringBasicString = __union<3, string, vector<IRObject, allocator<IRObject>>, 4, 5>;

pub type UnionU8 = UnionAvailable_3<3, vector<u8, allocator<u8>>, 4>;

pub type UnionU16 = UnionAvailable_3<3, vector<u16, allocator<u16>>, 4>;

#[cfg(feature = "unittests")]
pub type UnionIRObject = UnionAvailable_3<4, vector<IRObject, allocator<IRObject>>, 5>;

#[cfg(feature = "unittests")]
rt::forward!(UnionCopyableAny0 as New: new(p1: __valueless_t) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<_Args0: Copy> NewWithInPlaceIndexTAndArgs<1, Ptr<CopyableAny>, _Args0> for UnionCopyableAny0
where
    __union_1<CopyableAny, CopyableAny, CopyableAny>: NewInPlaceIndexTCopyableAnyCopy<_Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: Ptr<CopyableAny>) -> Self {
        UnionCopyableAny0::new_in_place_index_t::<_Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<_Args0: Copy> NewWithInPlaceIndexTAndArgs<2, Ptr<CopyableAny>, _Args0> for UnionCopyableAny0
where
    UnionCopyableAny2: NewInPlaceIndexT<Ptr<CopyableAny>, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: Ptr<CopyableAny>) -> Self {
        UnionCopyableAny0::new_in_place_index_t_2::<_Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<_Args0: Copy> NewWithInPlaceIndexTAndArgs<3, Ptr<CopyableAny>, _Args0> for UnionCopyableAny0
where
    UnionAvailable_3<3, CopyableAny, 4>: NewInPlaceIndexT<Ptr<CopyableAny>, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: Ptr<CopyableAny>) -> Self {
        UnionCopyableAny0::new_in_place_index_t_3::<_Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionCopyableAny0 as NewWithIsolate<in_place_index_t<0>, Ptr<CopyableAny>, Ptr<CopyableAny>>: new(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self = Self::new_in_place_index_t_copyable_any);
#[cfg(feature = "unittests")]
rt::forward!(UnionCopyableAny0 as NewWithIsolate<in_place_index_t<0>, Ptr<CopyableAny>, CopyableAny>: new(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self = Self::new_in_place_index_t_copyable_any_move);

impl<T: Copy, _Types0: Copy> New for UnionAvailable<T, 0, _Types0> {
    #[inline(always)]
    unsafe fn new(p1: __valueless_t) -> Self { UnionAvailable::<T, 0, _Types0>::new(p1) }
}

#[cfg(feature = "unittests")]
impl<_Args0: Copy> memory::ConstructInPlaceIndexT<1, TupleList<list<CopyableAny, allocator<CopyableAny>>>, _Args0>
    for UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>
where
    AltCopyableAny: Construct<TupleList<list<CopyableAny, allocator<CopyableAny>>>, _Args0>,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        p1: in_place_index_t<1>,
        __args: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
    ) {
        UnionAvailable::<UnionCopyableAnyList, 0, CopyableAny>::construct::<_Args0>(self, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<_Args0: Copy>
    memory::ConstructInPlaceIndexT<
        2,
        TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
        _Args0,
    > for UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>
where
    AltString: Construct<
            TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
            _Args0,
        >,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        p1: in_place_index_t<2>,
        __args: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>,
    ) {
        UnionAvailable::<UnionCopyableAnyList, 0, CopyableAny>::construct_string::<_Args0>(self, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<_Args0: Copy, T: Copy> memory::ConstructInPlaceIndexT<1, list<TupleI8Variant, allocator<TupleI8Variant>>, _Args0>
    for UnionAvailable<
        __union_1<
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        0,
    >
where
    AltI8Variant: Construct<list<TupleI8Variant, allocator<TupleI8Variant>>, _Args0>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_index_t<1>, __args: Ptr<list<TupleI8Variant, allocator<TupleI8Variant>>>) {
        <UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >>::construct::<_Args0>(self, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<_Args0: Copy, T: Copy> memory::ConstructInPlaceIndexT<2, list<TupleI8, allocator<TupleI8>>, _Args0>
    for UnionAvailable<
        __union_1<
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        0,
    >
where
    AltI8Tuple: Construct<list<TupleI8, allocator<TupleI8>>, _Args0>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_index_t<2>, __args: Ptr<list<TupleI8, allocator<TupleI8>>>) {
        <UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >>::construct_i8::<_Args0>(self, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Args0: Copy> NewWithInPlaceIndexTAndArgs<3, Ptr<vector<T, allocator<T>>>, _Args0>
    for UnionAvailable<
        __union_1<
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        0,
    >
where
    UnionAvailable_3<3, vector<T, allocator<T>>, 4>: NewInPlaceIndexT<Ptr<vector<T, allocator<T>>>, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: Ptr<vector<T, allocator<T>>>) -> Self {
        <UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >>::new_in_place_index_t_3_2::<_Args0>(p1, __args)
    }
}

impl<_Types0: Copy, T: Copy, T_2: Copy, const INDEX: usize> NewWithIsolate<in_place_index_t<0>, _Types0, T>
    for UnionAvailable<T_2, INDEX, _Types0>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        UnionAvailable::<T_2, INDEX, _Types0>::new_in_place_index_t(p1, __args)
    }
}

impl<U: Copy, V: Copy, T: Copy, const INDEX: usize, _Types0: Copy> NewWithInPlaceIndexTAndArgs<1, Ptr<U>, V>
    for UnionAvailable<T, INDEX, _Types0>
where
    T: NewInPlaceIndexT<Ptr<U>, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: Ptr<U>) -> Self {
        UnionAvailable::<T, INDEX, _Types0>::new_in_place_index_t_3::<U, V>(p1, __args)
    }
}

impl<T: Copy, const INDEX: usize, _Types0: Copy> NewWithZone<in_place_index_t<0>, false, (), (), (), false>
    for UnionAvailable<T, INDEX, _Types0>
where
    __alt<INDEX, _Types0>: NewInPlaceT,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>) -> Self { UnionAvailable::<T, INDEX, _Types0>::from_in_place_index_t(p1) }
}

impl<
    U: Copy,
    _Args0: Copy,
    const N: usize,
    _Types1: Copy,
    T: Copy,
    const M: usize,
    const K: usize,
    const INDEX: usize,
    _Types0: Copy,
> NewWithInPlaceIndexTAndArgs<2, U, _Args0>
    for UnionAvailable<__union<N, _Types1, vector<T, allocator<T>>, M, K>, INDEX, _Types0>
where
    UnionAvailable_3<M, vector<T, allocator<T>>, K>: NewInPlaceIndexT<U, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: U) -> Self {
        UnionAvailable::<__union<N, _Types1, vector<T, allocator<T>>, M, K>, INDEX, _Types0>::new_in_place_index_t_2::<
            _Args0,
            U,
        >(p1, __args)
    }
}

impl<const N: usize, _Types1: Copy, T: Copy, const M: usize, const K: usize, const INDEX: usize, _Types0: Copy>
    NewWithInPlaceIndexT<2> for UnionAvailable<__union<N, _Types1, vector<T, allocator<T>>, M, K>, INDEX, _Types0>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>) -> Self {
        UnionAvailable::<__union<N, _Types1, vector<T, allocator<T>>, M, K>, INDEX, _Types0>::from_in_place_index_t_as(
            p1,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionMonostateAvailable as New: new(p1: __valueless_t) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<T: Copy> NewWithInPlaceIndexTAndArgs<1, usize, T> for UnionMonostateAvailable {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: usize) -> Self {
        UnionMonostateAvailable::new_in_place_index_t(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionMonostateAvailable as NewWithInPlaceIndexT<1>: new(p1: in_place_index_t<1>) -> Self = Self::from_in_place_index_t_as_1);

#[cfg(feature = "unittests")]
impl<T: Copy> NewWithInPlaceIndexTAndArgs<2, f64, T> for UnionMonostateAvailable {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: f64) -> Self {
        UnionMonostateAvailable::new_in_place_index_t_2(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionMonostateAvailable as NewWithInPlaceIndexT<2>: new(p1: in_place_index_t<2>) -> Self = Self::from_in_place_index_t_as_2);

#[cfg(feature = "unittests")]
impl<_Args0: Copy> NewWithInPlaceIndexTAndArgs<3, Ptr<string>, _Args0> for UnionMonostateAvailable
where
    UnionStringBasicString: NewInPlaceIndexT<Ptr<string>, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: Ptr<string>) -> Self {
        UnionMonostateAvailable::new_in_place_index_t_3::<_Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionMonostateAvailable as NewWithInPlaceIndexT<3>: new(p1: in_place_index_t<3>) -> Self = Self::from_in_place_index_t_as_3);

#[cfg(feature = "unittests")]
impl<_Args0: Copy> NewWithInPlaceIndexTAndArgs<4, Ptr<vector<IRObject, allocator<IRObject>>>, _Args0>
    for UnionMonostateAvailable
where
    UnionIRObject: NewInPlaceIndexT<Ptr<vector<IRObject, allocator<IRObject>>>, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<4>, __args: Ptr<vector<IRObject, allocator<IRObject>>>) -> Self {
        UnionMonostateAvailable::new_in_place_index_t_4::<_Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionMonostateAvailable as NewWithInPlaceIndexT<4>: new(p1: in_place_index_t<4>) -> Self = Self::from_in_place_index_t_as_4);
#[cfg(feature = "unittests")]
rt::forward!(UnionMonostateAvailable as NewWithZone<in_place_index_t<0>, false, (), (), (), false>: new(p1: in_place_index_t<0>) -> Self = Self::from_in_place_index_t);

#[cfg(feature = "unittests")]
impl<T: Copy> NewWithIsolate<in_place_index_t<0>, monostate, T> for UnionMonostateAvailable {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: monostate) -> Self {
        UnionMonostateAvailable::new_in_place_index_t_monostate(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionElementOfImplCorpusTypeList as New: new(p1: __valueless_t) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<_Args0: Copy> NewWithInPlaceIndexTAndArgs<2, Ptr<TupleElementOfImplCorpusTypeTuple>, _Args0>
    for UnionElementOfImplCorpusTypeList
where
    UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>:
        NewInPlaceIndexT<Ptr<TupleElementOfImplCorpusTypeTuple>, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: Ptr<TupleElementOfImplCorpusTypeTuple>) -> Self {
        UnionElementOfImplCorpusTypeList::new_in_place_index_t::<_Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionTupleList as New: new(p1: __valueless_t) -> Self = Self::new);

impl<_Types1: Copy, T: Copy, const INDEX: usize, _Types0: Copy, const N: usize, const M: usize>
    NewWithInPlaceIndexTAndArgs<1, Ptr<_Types1>, T>
    for UnionAvailable_2<4, INDEX, _Types0, UnionAvailable_3<N, _Types1, M>>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: Ptr<_Types1>) -> Self {
        UnionAvailable_2::<4, INDEX, _Types0, UnionAvailable_3<N, _Types1, M>>::new_in_place_index_t(p1, __args)
    }
}

impl<_Types0: Copy, T: Copy, const INDEX: usize, const N: usize, _Types1: Copy, const M: usize>
    NewWithIsolate<in_place_index_t<0>, Ptr<_Types0>, T>
    for UnionAvailable_2<4, INDEX, _Types0, UnionAvailable_3<N, _Types1, M>>
where
    _Types0: NewWithZone<Ptr<_Types0>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Ptr<_Types0>) -> Self {
        UnionAvailable_2::<4, INDEX, _Types0, UnionAvailable_3<N, _Types1, M>>::new_in_place_index_t_2(p1, __args)
    }
}

rt::forward!(UnionProvider as NewWithInPlaceIndexTAndArgs<1, Err<monostate>, Err<monostate>>: new(p1: in_place_index_t<1>, __args: Err<monostate>) -> Self = Self::new);
rt::forward!(UnionProvider as NewWithIsolate<in_place_index_t<0>, Ptr<Ok<unique_ptr<Provider, default_delete<Provider>>>>, Ok<unique_ptr<Provider, default_delete<Provider>>>>: new(p1: in_place_index_t<0>, __args: Ptr<Ok<unique_ptr<Provider, default_delete<Provider>>>>) -> Self = Self::new_provider);
#[cfg(feature = "unittests")]
rt::forward!(UnionFunctionType as New: new(p1: __valueless_t) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(UnionFunctionType as NewWithInPlaceIndexTAndArgs<1, Ptr<StructType>, Ptr<StructType>>: new(p1: in_place_index_t<1>, __args: Ptr<StructType>) -> Self = Self::new_in_place_index_t_2);
#[cfg(feature = "unittests")]
rt::forward!(UnionFunctionType as NewWithInPlaceIndexTAndArgs<1, Ptr<StructType>, StructType>: new(p1: in_place_index_t<1>, __args: Ptr<StructType>) -> Self = Self::new_in_place_index_t_move);

#[cfg(feature = "unittests")]
impl<T: Copy> NewWithInPlaceIndexTAndArgs<2, Ptr<ArrayType>, T> for UnionFunctionType {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: Ptr<ArrayType>) -> Self {
        UnionFunctionType::new_in_place_index_t(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionFunctionType as NewWithIsolate<in_place_index_t<0>, Ptr<FunctionType>, Ptr<FunctionType>>: new(p1: in_place_index_t<0>, __args: Ptr<FunctionType>) -> Self = Self::new_in_place_index_t_function_type);
#[cfg(feature = "unittests")]
rt::forward!(UnionFunctionType as NewWithIsolate<in_place_index_t<0>, Ptr<FunctionType>, FunctionType>: new(p1: in_place_index_t<0>, __args: Ptr<FunctionType>) -> Self = Self::new_in_place_index_t_function_type_move);
#[cfg(feature = "unittests")]
rt::forward!(__union_1<CopyableAny, CopyableAny, CopyableAny> as NewInPlaceIndexTCopyableAnyCopy<Ptr<CopyableAny>>: new(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self = Self::new_copyable_any);
#[cfg(feature = "unittests")]
rt::forward!(__union_1<CopyableAny, CopyableAny, CopyableAny> as NewInPlaceIndexTCopyableAnyCopy<CopyableAny>: new(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self = Self::new_copyable_any_move);
#[cfg(feature = "fuzzers")]
rt::forward!(UnionAvailable_3<1, string, 2> as NewInPlaceIndexT<Ptr<i8>, Ptr<i8>>: new(p1: in_place_index_t<0>, __args: Ptr<i8>) -> Self = Self::with_args_str);
rt::forward!(UnionAvailable_3<1, string, 2> as NewInPlaceIndexT<Ptr<string>, string>: new(p1: in_place_index_t<0>, __args: Ptr<string>) -> Self = Self::with_args_2::<Ptr<string>>);
#[cfg(feature = "unittests")]
rt::forward!(UnionASTNode as NewInPlaceIndexT<initializer_list<ASTNode>, Ptr<initializer_list<ASTNode>>>: new(p1: in_place_index_t<0>, __args: initializer_list<ASTNode>) -> Self = Self::with_args_2::<initializer_list<ASTNode>>);

impl<T: Copy, const N: usize, const M: usize> NewInPlaceIndexT<Ptr<vector<T, allocator<T>>>, vector<T, allocator<T>>>
    for UnionAvailable_3<N, vector<T, allocator<T>>, M>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Ptr<vector<T, allocator<T>>>) -> Self {
        UnionAvailable_3::<N, vector<T, allocator<T>>, M>::with_args_2::<Ptr<vector<T, allocator<T>>>>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionAvailable_3<3, CopyableAny, 4> as NewInPlaceIndexT<Ptr<CopyableAny>, CopyableAny>: new(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self = Self::with_args_2::<Ptr<CopyableAny>>);

#[cfg(feature = "unittests")]
impl
    NewInPlaceIndexT<
        Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
        Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    > for UnionRegexpDFAEdge
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>) -> Self {
        UnionRegexpDFAEdge::new_in_place_index_t_3(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionRegexpDFAEdge as NewInPlaceIndexT<Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>: new(p1: in_place_index_t<0>, __args: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>) -> Self = Self::new_in_place_index_t_2);
#[cfg(feature = "unittests")]
rt::forward!(UnionCopyableAny2 as NewInPlaceIndexT<Ptr<CopyableAny>, CopyableAny>: new(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self = Self::new_in_place_index_t_2);
#[cfg(feature = "unittests")]
rt::forward!(UnionStringBasicString as NewInPlaceIndexT<Ptr<string>, string>: new(p1: in_place_index_t<0>, __args: Ptr<string>) -> Self = Self::new_in_place_index_t_2);
rt::forward!(UnionAvailable_3<1, Err<TemporalError>, 2> as NewInPlaceIndexT<Ptr<Err<TemporalError>>, Err<TemporalError>>: new(p1: in_place_index_t<0>, __args: Ptr<Err<TemporalError>>) -> Self = Self::with_args);
#[cfg(feature = "unittests")]
rt::forward!(UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3> as NewInPlaceIndexT<Ptr<TupleElementOfImplCorpusTypeTuple>, Ptr<TupleElementOfImplCorpusTypeTuple>>: new(p1: in_place_index_t<0>, __args: Ptr<TupleElementOfImplCorpusTypeTuple>) -> Self = Self::with_args);
#[cfg(feature = "unittests")]
rt::forward!(UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3> as NewInPlaceIndexT<Ptr<TupleElementOfImplCorpusTypeTuple>, TupleElementOfImplCorpusTypeTuple>: new(p1: in_place_index_t<0>, __args: Ptr<TupleElementOfImplCorpusTypeTuple>) -> Self = Self::with_args);
#[cfg(feature = "unittests")]
rt::forward!(UnionAvailable_3<2, ArrayType, 3> as NewInPlaceIndexT<Ptr<ArrayType>, Ptr<ArrayType>>: new(p1: in_place_index_t<0>, __args: Ptr<ArrayType>) -> Self = Self::with_args);
#[cfg(feature = "unittests")]
rt::forward!(UnionAvailable_3<2, ArrayType, 3> as NewInPlaceIndexT<Ptr<ArrayType>, ArrayType>: new(p1: in_place_index_t<0>, __args: Ptr<ArrayType>) -> Self = Self::with_args);
#[cfg(feature = "unittests")]
rt::forward!(UnionCopyableAny2 as NewInPlaceIndexT<Ptr<CopyableAny>, Ptr<CopyableAny>>: new(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self = Self::new_in_place_index_t_2_2);

#[cfg(feature = "unittests")]
impl NewInPlaceIndexT<Ptr<vector<ASTNode, allocator<ASTNode>>>, Ptr<vector<ASTNode, allocator<ASTNode>>>>
    for UnionASTNode
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Ptr<vector<ASTNode, allocator<ASTNode>>>) -> Self {
        UnionASTNode::with_args_3(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionIRObject as NewInPlaceIndexT<Ptr<vector<IRObject, allocator<IRObject>>>, Ptr<vector<IRObject, allocator<IRObject>>>>: new(p1: in_place_index_t<0>, __args: Ptr<vector<IRObject, allocator<IRObject>>>) -> Self = Self::with_args_3);
#[cfg(feature = "unittests")]
rt::forward!(UnionAvailable_3<3, CopyableAny, 4> as NewInPlaceIndexT<Ptr<CopyableAny>, Ptr<CopyableAny>>: new(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self = Self::with_args_copyable_any);
#[cfg(feature = "unittests")]
rt::forward!(UnionStringBasicString as NewInPlaceIndexT<Ptr<string>, Ptr<string>>: new(p1: in_place_index_t<0>, __args: Ptr<string>) -> Self = Self::new_in_place_index_t_3);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> NewInPlaceIndexT<Ptr<vector<T, allocator<T>>>, Ptr<vector<T, allocator<T>>>>
    for UnionAvailable_3<3, vector<T, allocator<T>>, 4>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Ptr<vector<T, allocator<T>>>) -> Self {
        UnionAvailable_3::<3, vector<T, allocator<T>>, 4>::with_args_vector(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl UnionCopyableAny0 {
    #[inline]
    pub unsafe fn new_in_place_index_t<_Args0: Copy>(p1: in_place_index_t<1>, __args: Ptr<CopyableAny>) -> Self
    where
        __union_1<CopyableAny, CopyableAny, CopyableAny>: NewInPlaceIndexTCopyableAnyCopy<_Args0>,
    {
        let this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail().m() = <__union_1<CopyableAny, CopyableAny, CopyableAny> as NewInPlaceIndexTCopyableAnyCopy<
            _Args0,
        >>::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2<_Args0: Copy>(p1: in_place_index_t<2>, __args: Ptr<CopyableAny>) -> Self
    where
        UnionCopyableAny2: NewInPlaceIndexT<Ptr<CopyableAny>, _Args0>,
    {
        let this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail().m() = __union_1::new_1::<_Args0>(IN_PLACE_INDEX_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3<_Args0: Copy>(p1: in_place_index_t<3>, __args: Ptr<CopyableAny>) -> Self
    where
        UnionAvailable_3<3, CopyableAny, 4>: NewInPlaceIndexT<Ptr<CopyableAny>, _Args0>,
    {
        let this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail().m() =
            __union_1::<CopyableAny, CopyableAny, CopyableAny>::new::<_Args0>(IN_PLACE_INDEX_2, __args);
        this
    }
}

impl<T: Copy, _Types0: Copy> UnionAvailable<T, 0, _Types0> {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let this = Self { __tail: rt::room::<T>(), _of: PhantomData };
        *this.__dummy().m() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[cfg(feature = "unittests")]
impl UnionAvailable<UnionCopyableAnyList, 0, CopyableAny> {
    #[inline]
    pub unsafe fn construct<_Args0: Copy>(
        &self,
        p1: in_place_index_t<1>,
        __args: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
    ) where
        AltCopyableAny: Construct<TupleList<list<CopyableAny, allocator<CopyableAny>>>, _Args0>,
    {
        self.__tail.construct_2::<_Args0>(IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_string<_Args0: Copy>(
        &self,
        p1: in_place_index_t<2>,
        __args: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>,
    ) where
        AltString: Construct<
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
                _Args0,
            >,
    {
        self.__tail.construct::<_Args0>(IN_PLACE_INDEX_1, __args);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    UnionAvailable<
        __union_1<
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        0,
    >
{
    #[inline]
    pub unsafe fn construct<_Args0: Copy>(
        &self,
        p1: in_place_index_t<1>,
        __args: Ptr<list<TupleI8Variant, allocator<TupleI8Variant>>>,
    ) where
        AltI8Variant: Construct<list<TupleI8Variant, allocator<TupleI8Variant>>, _Args0>,
    {
        self.__tail.construct_i8::<_Args0>(IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_i8<_Args0: Copy>(
        &self,
        p1: in_place_index_t<2>,
        __args: Ptr<list<TupleI8, allocator<TupleI8>>>,
    ) where
        AltI8Tuple: Construct<list<TupleI8, allocator<TupleI8>>, _Args0>,
    {
        self.__tail.construct::<_Args0>(IN_PLACE_INDEX_1, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3_2<_Args0: Copy>(
        p1: in_place_index_t<3>,
        __args: Ptr<vector<T, allocator<T>>>,
    ) -> Self
    where
        UnionAvailable_3<3, vector<T, allocator<T>>, 4>: NewInPlaceIndexT<Ptr<vector<T, allocator<T>>>, _Args0>,
    {
        Self {
            __tail: __union_1::<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >::new::<_Args0>(IN_PLACE_INDEX_2, __args),
            _of: PhantomData,
        }
    }
}

impl<T: Copy, const INDEX: usize, _Types0: Copy> UnionAvailable<T, INDEX, _Types0> {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let this = Self { __tail: rt::room::<T>(), _of: PhantomData };
        *this.__head().m() = __alt::new(IN_PLACE, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3<U: Copy, V: Copy>(p1: in_place_index_t<1>, __args: Ptr<U>) -> Self
    where
        T: NewInPlaceIndexT<Ptr<U>, V>,
    {
        Self { __tail: <T as NewInPlaceIndexT<Ptr<U>, V>>::new(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<0>) -> Self
    where
        __alt<INDEX, _Types0>: NewInPlaceT,
    {
        let this = Self { __tail: rt::room::<T>(), _of: PhantomData };
        *this.__head().m() = <__alt<INDEX, _Types0> as NewInPlaceT>::new(IN_PLACE);
        this
    }
}

impl<const N: usize, _Types1: Copy, T: Copy, const M: usize, const K: usize, const INDEX: usize, _Types0: Copy>
    UnionAvailable<__union<N, _Types1, vector<T, allocator<T>>, M, K>, INDEX, _Types0>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_2<_Args0: Copy, U: Copy>(p1: in_place_index_t<2>, __args: U) -> Self
    where
        UnionAvailable_3<M, vector<T, allocator<T>>, K>: NewInPlaceIndexT<U, _Args0>,
    {
        Self {
            __tail: __union::<N, _Types1, vector<T, allocator<T>>, M, K>::new_in_place_index_t::<_Args0, U>(
                IN_PLACE_INDEX_1,
                __args,
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_as(p1: in_place_index_t<2>) -> Self {
        Self { __tail: __union::from_in_place_index_t_1(IN_PLACE_INDEX_1), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
impl UnionMonostateAvailable {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<1>, __args: usize) -> Self {
        Self { __tail: UnionUsize::with_args_usize(IN_PLACE_INDEX_0, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<2>, __args: f64) -> Self {
        Self { __tail: UnionUsize::with_args(IN_PLACE_INDEX_1, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3<_Args0: Copy>(p1: in_place_index_t<3>, __args: Ptr<string>) -> Self
    where
        UnionStringBasicString: NewInPlaceIndexT<Ptr<string>, _Args0>,
    {
        Self { __tail: UnionUsize::with_args_2::<_Args0>(IN_PLACE_INDEX_2, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_4<_Args0: Copy>(
        p1: in_place_index_t<4>,
        __args: Ptr<vector<IRObject, allocator<IRObject>>>,
    ) -> Self
    where
        UnionIRObject: NewInPlaceIndexT<Ptr<vector<IRObject, allocator<IRObject>>>, _Args0>,
    {
        Self { __tail: UnionUsize::with_args_3::<_Args0>(IN_PLACE_INDEX_3, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_monostate(p1: in_place_index_t<0>, __args: monostate) -> Self {
        let this = Self { __tail: rt::room!(UnionUsize) };
        *this.__head().m() = __alt::new(IN_PLACE, __args);
        this
    }
}

#[cfg(feature = "unittests")]
impl UnionElementOfImplCorpusTypeList {
    #[inline]
    pub unsafe fn construct<_Args0: Copy>(
        &self,
        p1: in_place_index_t<1>,
        __args: Ptr<
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
        >,
    ) where
        AltTuple: Construct<
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
                _Args0,
            >,
    {
        self.__tail().construct_variant::<_Args0>(IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t<_Args0: Copy>(
        p1: in_place_index_t<2>,
        __args: Ptr<TupleElementOfImplCorpusTypeTuple>,
    ) -> Self
    where
        UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>:
            NewInPlaceIndexT<Ptr<TupleElementOfImplCorpusTypeTuple>, _Args0>,
    {
        let this = Self { bytes: [0; 9], _of: PhantomData };
        *this.__tail().m() = UnionTupleVariant::new_in_place_index_t_3::<TupleElementOfImplCorpusTypeTuple, _Args0>(
            IN_PLACE_INDEX_1,
            __args,
        );
        this
    }

    #[inline]
    pub unsafe fn construct_element_of_impl_corpus_type<_Args0: Copy>(
        &self,
        p1: in_place_index_t<0>,
        __args: Ptr<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        >,
    ) where
        AltElementOfImplCorpusTypeVariant: ConstructElementOfImplCorpusType<_Args0>,
    {
        <AltElementOfImplCorpusTypeVariant as ConstructElementOfImplCorpusType<_Args0>>::construct(
            &self.__head(),
            IN_PLACE,
            __args,
        );
    }
}

impl<const N: usize, _Types0: Copy, T: Copy> UnionAvailable_2<N, 0, _Types0, T> {
    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __union<INDEX, _Types0, _Types1, N, M>
{
    #[inline]
    pub unsafe fn construct<_Args0: Copy>(&self, p1: in_place_index_t<1>, __args: Ptr<_Types1>)
    where
        __alt<N, _Types1>: Construct<_Types1, _Args0>,
    {
        self.__tail().construct::<_Args0>(IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_2<_Args0: Copy>(&self, p1: in_place_index_t<0>, __args: Ptr<_Types0>)
    where
        __alt<INDEX, _Types0>: Construct<_Types0, _Args0>,
    {
        <__alt<INDEX, _Types0> as Construct<_Types0, _Args0>>::construct(&self.__head, IN_PLACE, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t<_Args0: Copy, T: Copy>(p1: in_place_index_t<1>, __args: T) -> Self
    where
        UnionAvailable_3<N, _Types1, M>: NewInPlaceIndexT<T, _Args0>,
    {
        let this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: PhantomData };
        *this.__tail().m() =
            <UnionAvailable_3<N, _Types1, M> as NewInPlaceIndexT<T, _Args0>>::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<0>, __args: Ptr<_Types0>) -> Self
    where
        _Types0: NewWithZone<Ptr<_Types0>, false, (), (), (), false>,
    {
        Self { __head: __alt::<INDEX, _Types0>::new_2::<Ptr<_Types0>>(IN_PLACE, __args), _of: PhantomData }
    }
}

impl<const INDEX: usize, _Types0: Copy, const N: usize, _Types1: Copy, const M: usize>
    UnionAvailable_2<4, INDEX, _Types0, UnionAvailable_3<N, _Types1, M>>
{
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<1>, __args: Ptr<_Types1>) -> Self {
        let this = Self { bytes: [0; 4], _of: PhantomData };
        *this.__tail().m() = UnionAvailable_3::with_args(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<0>, __args: Ptr<_Types0>) -> Self
    where
        _Types0: NewWithZone<Ptr<_Types0>, false, (), (), (), false>,
    {
        let this = Self { bytes: [0; 4], _of: PhantomData };
        *this.__head().m() = __alt::<INDEX, _Types0>::new_2::<Ptr<_Types0>>(IN_PLACE, __args);
        this
    }
}

impl UnionProvider {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<1>, __args: Err<monostate>) -> Self {
        let this = Self { __head: rt::room!(AltProvider) };
        *this.__tail().m() = UnionMonostateErr::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_provider(
        p1: in_place_index_t<0>,
        __args: Ptr<Ok<unique_ptr<Provider, default_delete<Provider>>>>,
    ) -> Self {
        Self { __head: AltProvider::new_2(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[cfg(feature = "unittests")]
impl UnionFunctionType {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<2>, __args: Ptr<ArrayType>) -> Self {
        let this = Self { __head: rt::room!(__alt<0, FunctionType>) };
        *this.__tail().m() = UnionStructType::new_in_place_index_t(IN_PLACE_INDEX_1, __args);
        this
    }
}

#[cfg(feature = "unittests")]
impl __union_1<CopyableAny, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn new_1<_Args0: Copy>(p1: in_place_index_t<1>, __args: Ptr<CopyableAny>) -> Self
    where
        UnionCopyableAny2: NewInPlaceIndexT<Ptr<CopyableAny>, _Args0>,
    {
        let this = Self { __head: rt::room!(__alt<1, CopyableAny>), _of: PhantomData };
        *this.__tail().m() =
            <UnionCopyableAny2 as NewInPlaceIndexT<Ptr<CopyableAny>, _Args0>>::new(IN_PLACE_INDEX_0, __args);
        this
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> __union_1<_Types0, _Types1, _Types2> {
    #[inline]
    pub unsafe fn new<_Args0: Copy>(p1: in_place_index_t<2>, __args: Ptr<_Types2>) -> Self
    where
        UnionAvailable_3<3, _Types2, 4>: NewInPlaceIndexT<Ptr<_Types2>, _Args0>,
    {
        let this = Self { __head: rt::room::<__alt<1, _Types0>>(), _of: PhantomData };
        *this.__tail().m() = __union::<2, _Types1, _Types2, 3, 4>::new_in_place_index_t::<_Args0, Ptr<_Types2>>(
            IN_PLACE_INDEX_1,
            __args,
        );
        this
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __union_1<
        list<TupleI8Variant, allocator<TupleI8Variant>>,
        list<TupleI8, allocator<TupleI8>>,
        vector<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn construct<_Args0: Copy>(
        &self,
        p1: in_place_index_t<1>,
        __args: Ptr<list<TupleI8, allocator<TupleI8>>>,
    ) where
        AltI8Tuple: Construct<list<TupleI8, allocator<TupleI8>>, _Args0>,
    {
        self.__tail().construct_2::<_Args0>(IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_i8<_Args0: Copy>(
        &self,
        p1: in_place_index_t<0>,
        __args: Ptr<list<TupleI8Variant, allocator<TupleI8Variant>>>,
    ) where
        AltI8Variant: Construct<list<TupleI8Variant, allocator<TupleI8Variant>>, _Args0>,
    {
        <AltI8Variant as Construct<list<TupleI8Variant, allocator<TupleI8Variant>>, _Args0>>::construct(
            &self.__head,
            IN_PLACE,
            __args,
        );
    }
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionAvailable_3<INDEX, _Types0, N> {
    #[inline]
    pub unsafe fn with_args_2<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        _Types0: NewWithZone<T, false, (), (), (), false>,
    {
        Self { __head: __alt::<INDEX, _Types0>::new_2::<T>(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn construct<_Args0: Copy>(&self, p1: in_place_index_t<0>, __args: Ptr<_Types0>)
    where
        __alt<INDEX, _Types0>: Construct<_Types0, _Args0>,
    {
        <__alt<INDEX, _Types0> as Construct<_Types0, _Args0>>::construct(&self.__head, IN_PLACE, __args);
    }

    #[inline]
    pub unsafe fn with_args(p1: in_place_index_t<0>, __args: Ptr<_Types0>) -> Self {
        Self { __head: __alt::new_3(IN_PLACE, __args) }
    }
}

#[cfg(feature = "unittests")]
impl UnionTupleVariant {
    #[inline]
    pub unsafe fn construct_variant<_Args0: Copy>(
        &self,
        p1: in_place_index_t<0>,
        __args: Ptr<
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
        >,
    ) where
        AltTuple: Construct<
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
                _Args0,
            >,
    {
        <AltTuple as Construct<
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            _Args0,
        >>::construct(&self.__head(), IN_PLACE, __args);
    }
}

impl<const INDEX: usize, _Types0: Copy, T: Copy, const N: usize, const M: usize>
    __union<INDEX, _Types0, vector<T, allocator<T>>, N, M>
{
    #[inline]
    pub unsafe fn from_in_place_index_t_1(p1: in_place_index_t<1>) -> Self {
        let this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: PhantomData };
        *this.__tail().m() = UnionAvailable_3::new(IN_PLACE_INDEX_0);
        this
    }
}

#[cfg(feature = "unittests")]
impl UnionRegexpDFAEdge {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(
        p1: in_place_index_t<0>,
        __args: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    ) -> Self {
        Self { __head: AltRegexpDFAEdge::new_4(IN_PLACE, __args), _of: PhantomData }
    }
}

impl UnionMonostateErr {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: Err<monostate>) -> Self {
        let this = Self { __dummy: 0 };
        *this.__head().m() = __alt::new(IN_PLACE, __args);
        this
    }
}

#[cfg(feature = "unittests")]
impl UnionUsize {
    #[inline]
    pub unsafe fn with_args(p1: in_place_index_t<1>, __args: f64) -> Self {
        Self { __tail: UnionAvailable::new_in_place_index_t(IN_PLACE_INDEX_0, __args) }
    }

    #[inline]
    pub unsafe fn with_args_2<_Args0: Copy>(p1: in_place_index_t<2>, __args: Ptr<string>) -> Self
    where
        UnionStringBasicString: NewInPlaceIndexT<Ptr<string>, _Args0>,
    {
        Self {
            __tail: UnionAvailable::<UnionStringBasicString, 2, f64>::new_in_place_index_t_3::<string, _Args0>(
                IN_PLACE_INDEX_1,
                __args,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_args_3<_Args0: Copy>(
        p1: in_place_index_t<3>,
        __args: Ptr<vector<IRObject, allocator<IRObject>>>,
    ) -> Self
    where
        UnionIRObject: NewInPlaceIndexT<Ptr<vector<IRObject, allocator<IRObject>>>, _Args0>,
    {
        Self {
            __tail: UnionAvailable::<UnionStringBasicString, 2, f64>::new_in_place_index_t_2::<
                _Args0,
                Ptr<vector<IRObject, allocator<IRObject>>>,
            >(IN_PLACE_INDEX_2, __args),
        }
    }

    #[inline]
    pub unsafe fn with_args_usize(p1: in_place_index_t<0>, __args: usize) -> Self {
        let this = Self { __tail: rt::room!(UnionAvailable<UnionStringBasicString, 2, f64>) };
        *this.__head().m() = __alt::new(IN_PLACE, __args);
        this
    }
}

impl<const INDEX: usize, T: Copy, const N: usize> UnionAvailable_3<INDEX, vector<T, allocator<T>>, N> {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self { Self { __head: __alt::from_in_place_t(IN_PLACE) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn with_args_3(p1: in_place_index_t<0>, __args: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
    {
        Self { __head: __alt::<INDEX, vector<T, allocator<T>>>::new_5(IN_PLACE, __args) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> UnionAvailable_3<3, vector<T, allocator<T>>, 4> {
    #[inline]
    pub unsafe fn with_args_vector(p1: in_place_index_t<0>, __args: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { __head: __alt::new_4(IN_PLACE, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base<T> {
    pub __data: T,
    pub __index: u8,
}

impl<T: Copy, _Types0: Copy> __base<UnionAvailable<T, 0, _Types0>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__data.destroy(); }

    #[inline]
    pub unsafe fn construct<_Types1: Copy>(&self, p1: in_place_index_t<1>, __args: Ptr<_Types1>)
    where
        UnionAvailable<T, 0, _Types0>: memory::ConstructInPlaceIndexT<1, _Types1, _Types1>,
    {
        <UnionAvailable<T, 0, _Types0> as memory::ConstructInPlaceIndexT<1, _Types1, _Types1>>::construct(
            &self.__data,
            IN_PLACE_INDEX_1,
            __args,
        );
        self.m().__index = 1;
    }

    #[inline]
    pub unsafe fn construct_2<_Types2: Copy>(&self, p1: in_place_index_t<2>, __args: Ptr<_Types2>)
    where
        UnionAvailable<T, 0, _Types0>: memory::ConstructInPlaceIndexT<2, _Types2, _Types2>,
    {
        <UnionAvailable<T, 0, _Types0> as memory::ConstructInPlaceIndexT<2, _Types2, _Types2>>::construct(
            &self.__data,
            IN_PLACE_INDEX_2,
            __args,
        );
        self.m().__index = 2;
    }
}

impl<const N: usize, _Types0: Copy, T: Copy> __base<UnionAvailable_2<N, 0, _Types0, T>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__data.destroy(); }
}

pub type BaseTemporalErrorString = __base<UnionAvailable_2<4, 0, Ok<string>>>;

impl __base<UnionProvider> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__data.destroy(); }
}

pub type BaseTemporalErrorOwnedRelativeTo = __base<UnionAvailable_2<4, 0, Ok<OwnedRelativeTo>>>;

pub type BaseF32 = __base<__union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type BaseU32 = __base<__union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type BaseUsize = __base<__union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

#[cfg(feature = "unittests")]
rt::forward!(__base<UnionCopyableAny0> as Destroy: destroy(&self) = Self::destroy);

impl<T: Copy, _Types0: Copy> Destroy for __base<UnionAvailable<T, 0, _Types0>> {
    #[inline(always)]
    unsafe fn destroy(&self) { __base::<UnionAvailable<T, 0, _Types0>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(__base<UnionMonostateAvailable> as Destroy: destroy(&self) = Self::destroy);

impl<const N: usize, _Types0: Copy, T: Copy> Destroy for __base<UnionAvailable_2<N, 0, _Types0, T>> {
    #[inline(always)]
    unsafe fn destroy(&self) { __base::<UnionAvailable_2<N, 0, _Types0, T>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(__base<UnionTupleList> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(__base<UnionProvider> as Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__base<UnionFunctionType> as Destroy: destroy(&self) = Self::destroy);

impl<T: Copy> __base<T> {
    #[inline]
    pub unsafe fn new(__tag: __valueless_t) -> Self
    where
        T: New,
    {
        Self { __data: <T as New>::new(__tag), __index: 255 }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t<U: Copy, V: Copy>(p1: in_place_index_t<0>, __args: U) -> Self
    where
        T: NewWithIsolate<in_place_index_t<0>, U, V>,
    {
        Self { __data: <T as NewWithIsolate<in_place_index_t<0>, U, V>>::new(IN_PLACE_INDEX_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_1<U: Copy, V: Copy>(p1: in_place_index_t<1>, __args: U) -> Self
    where
        T: NewWithInPlaceIndexTAndArgs<1, U, V>,
    {
        Self { __data: <T as NewWithInPlaceIndexTAndArgs<1, U, V>>::new(IN_PLACE_INDEX_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_2_2<U: Copy, V: Copy>(p1: in_place_index_t<2>, __args: U) -> Self
    where
        T: NewWithInPlaceIndexTAndArgs<2, U, V>,
    {
        Self { __data: <T as NewWithInPlaceIndexTAndArgs<2, U, V>>::new(IN_PLACE_INDEX_2, __args), __index: 2 }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_3<U: Copy, V: Copy>(p1: in_place_index_t<3>, __args: U) -> Self
    where
        T: NewWithInPlaceIndexTAndArgs<3, U, V>,
    {
        Self { __data: <T as NewWithInPlaceIndexTAndArgs<3, U, V>>::new(IN_PLACE_INDEX_3, __args), __index: 3 }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_2(p1: in_place_index_t<0>) -> Self
    where
        T: NewWithZone<in_place_index_t<0>, false, (), (), (), false>,
    {
        Self {
            __data: <T as NewWithZone<in_place_index_t<0>, false, (), (), (), false>>::new(IN_PLACE_INDEX_0),
            __index: 0,
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(&self) -> bool { self.index() == VARIANT_NPOS }

    #[inline]
    pub unsafe fn valueless_by_exception_2(self) -> bool { self.index_2() == VARIANT_NPOS }

    #[inline]
    pub unsafe fn index(&self) -> usize { if self.__index == 255 { VARIANT_NPOS } else { self.__index as usize } }

    #[inline]
    pub unsafe fn index_2(self) -> usize { if self.__index == 255 { VARIANT_NPOS } else { self.__index as usize } }

    #[inline]
    pub unsafe fn __as_base_mut(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn __as_base_move(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn __as_base(&self) -> Ptr<Self> { self.p() }
}

impl<_Types1: Copy, _Types0: Copy>
    __base<UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, _Types1, 2>, 0, _Types0>>
{
    #[inline]
    pub unsafe fn from_in_place_index_t_move_1(p1: in_place_index_t<1>, __args: Ptr<_Types1>) -> Self {
        Self { __data: UnionTriviallyAvailable_2::new_move(IN_PLACE_INDEX_1, __args), __index: 1 }
    }
}

impl<_Types0: Copy, _Types1: Copy> __base<UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>> {
    #[inline]
    pub unsafe fn from_in_place_index_t_0(p1: in_place_index_t<0>, __args: Ptr<_Types0>) -> Self {
        Self { __data: UnionTriviallyAvailable::new_2(IN_PLACE_INDEX_0, __args), __index: 0 }
    }
}

impl<T: Copy, _Types0: Copy> __base<UnionTriviallyAvailable_2<T, 0, _Types0>> {
    #[inline]
    pub unsafe fn from_in_place_index_t_move_0(p1: in_place_index_t<0>, __args: Ptr<_Types0>) -> Self {
        Self { __data: UnionTriviallyAvailable_2::new_move_2(IN_PLACE_INDEX_0, __args), __index: 0 }
    }
}

impl __base<UnionTriviallyAvailable_2<UnionTimedHistogramUpdate, 0, HistogramUpdate>> {
    #[inline]
    pub unsafe fn from_in_place_index_t_histogram_update(
        p1: in_place_index_t<1>,
        __args: Ptr<TimedHistogramUpdate>,
    ) -> Self {
        Self {
            __data:
                UnionTriviallyAvailable_2::<UnionTimedHistogramUpdate, 0, HistogramUpdate>::new_timed_histogram_update(
                    IN_PLACE_INDEX_1,
                    __args,
                ),
            __index: 1,
        }
    }
}

pub trait New: Sized {
    unsafe fn new(p1: __valueless_t) -> Self;
}

impl<U: Copy, V: Copy, T: Copy> NewInPlaceIndexTCopyableAny<0, U, V> for __base<T>
where
    T: NewWithIsolate<in_place_index_t<0>, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: U) -> Self { __base::<T>::from_in_place_index_t::<U, V>(p1, __args) }
}

impl<U: Copy, V: Copy, T: Copy> NewInPlaceIndexTCopyableAny<1, U, V> for __base<T>
where
    T: NewWithInPlaceIndexTAndArgs<1, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: U) -> Self {
        __base::<T>::from_in_place_index_t_1::<U, V>(p1, __args)
    }
}

impl<U: Copy, V: Copy, T: Copy> NewInPlaceIndexTCopyableAny<2, U, V> for __base<T>
where
    T: NewWithInPlaceIndexTAndArgs<2, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: U) -> Self {
        __base::<T>::from_in_place_index_t_2_2::<U, V>(p1, __args)
    }
}

impl<U: Copy, V: Copy, T: Copy> NewInPlaceIndexTCopyableAny<3, U, V> for __base<T>
where
    T: NewWithInPlaceIndexTAndArgs<3, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: U) -> Self {
        __base::<T>::from_in_place_index_t_3::<U, V>(p1, __args)
    }
}

impl<_Types1: Copy, T: Copy, _Types0: Copy> ConstructInPlaceIndexT<1, _Types1> for __base<UnionAvailable<T, 0, _Types0>>
where
    UnionAvailable<T, 0, _Types0>: memory::ConstructInPlaceIndexT<1, _Types1, _Types1>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_index_t<1>, __args: Ptr<_Types1>) {
        __base::<UnionAvailable<T, 0, _Types0>>::construct::<_Types1>(self, p1, __args)
    }
}

impl<_Types2: Copy, T: Copy, _Types0: Copy> ConstructInPlaceIndexT<2, _Types2> for __base<UnionAvailable<T, 0, _Types0>>
where
    UnionAvailable<T, 0, _Types0>: memory::ConstructInPlaceIndexT<2, _Types2, _Types2>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_index_t<2>, __args: Ptr<_Types2>) {
        __base::<UnionAvailable<T, 0, _Types0>>::construct_2::<_Types2>(self, p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__base<UnionElementOfImplCorpusTypeList> as ConstructInPlaceIndexT<0, TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>: construct(&self, p1: in_place_index_t<0>, __args: Ptr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(__base<UnionElementOfImplCorpusTypeList> as ConstructInPlaceIndexT<1, TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>>: construct(&self, p1: in_place_index_t<1>, __args: Ptr<TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>>) = Self::construct_tuple_variant);
#[cfg(feature = "unittests")]
rt::forward!(__base<UnionTupleList> as ConstructInPlaceIndexT<0, TupleVariant>: construct(&self, p1: in_place_index_t<0>, __args: Ptr<TupleVariant>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(__base<UnionTupleList> as ConstructInPlaceIndexT<1, TupleVariant>: construct(&self, p1: in_place_index_t<1>, __args: Ptr<TupleVariant>) = Self::construct_tuple_list);

pub trait NewInPlaceIndexTCopyableAny<const N: usize, T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, __args: T) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_2<_Traits, T> {
    pub base: __base<T>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __dtor_2<_Traits, T>, base: __base<T>);

impl<_Traits: Copy, T: Copy> __dtor_2<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
    {
        Self { base: <__base<T> as NewInPlaceIndexTCopyableAny<N, U, V>>::new(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __destroy(&self) { self.m().__index = 255; }
}

pub type DtorElementOfImplCorpusType = __dtor_2<
    TraitsElementOfImplCorpusType,
    __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
>;

pub type DtorRegister = __dtor_2<__traits_2<i32, pair<Register, ValueKind>>, UnionI32TriviallyAvailable>;

pub type DtorBinaryOperationHint =
    __dtor_2<__traits_3<monostate, CompareOperationHint, BinaryOperationHint>, UnionMonostateTriviallyAvailable>;

impl<T: Copy, U: Copy> __dtor_2<__traits_2<T, U>, UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, U, 2>, 0, T>> {
    #[inline]
    pub unsafe fn new_move(p1: in_place_index_t<1>, p2: Ptr<U>) -> Self {
        Self { base: __base::from_in_place_index_t_move_1(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type DtorElementOfImplCorpusTypeVariant = __dtor_2<
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_3>>,
    UnionElementOfImplCorpusTypeVariant,
>;

impl<T: Copy, U: Copy> __dtor_2<__traits_2<T, U>, UnionTriviallyAvailable<0, T, U, 1, 2>> {
    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, p2: Ptr<T>) -> Self {
        Self { base: __base::from_in_place_index_t_0(p1, p2), _of: PhantomData }
    }
}

pub type DtorBool = __dtor_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

pub type DtorF64 = __dtor_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type DtorIsize = __dtor_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type DtorI8 = __dtor_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type DtorTimeZone = __dtor_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __dtor_2<_Traits, UnionTriviallyAvailable_2<T, 0, U>> {
    #[inline]
    pub unsafe fn new_move_2(p1: in_place_index_t<0>, p2: Ptr<U>) -> Self {
        Self { base: __base::from_in_place_index_t_move_0(p1, p2), _of: PhantomData }
    }
}

pub type DtorWasmModuleObject = __dtor_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type DtorStatsCounterUpdate = __dtor_2<
    __traits_3<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable_2<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

impl DtorStatsCounterUpdate {
    #[inline]
    pub unsafe fn new_trivially_available(p1: in_place_index_t<1>, p2: Ptr<TimedHistogramUpdate>) -> Self {
        Self { base: __base::<UnionTriviallyAvailable_2<UnionTimedHistogramUpdate, 0, HistogramUpdate>>::from_in_place_index_t_histogram_update(p1, p2), _of: PhantomData }
    }
}

pub type DtorChangeOpAssumption = __dtor_2<
    __traits_3<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, Ptr<ChangeOpAssumption>>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type DtorChangeOpKind = __dtor_2<
    __traits_3<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, Ptr<ChangeOpKind>>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type DtorRegisterRepresentation = __dtor_2<
    __traits_3<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, Ptr<RegisterRepresentation>>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type DtorWordBinopOpKind = __dtor_2<
    __traits_3<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, Ptr<WordBinopOpKind>>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type DtorWordRepresentation = __dtor_2<
    __traits_3<OptionMatchWildcard<WordRepresentation>, WordRepresentation, Ptr<WordRepresentation>>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type DtorOpIndexF32 =
    __dtor_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type DtorOpIndex = __dtor_2<__traits_3<ValueMatchWildcardWord, OpIndex, Ptr<OpIndex>>, UnionValueMatchWildcard>;

pub type DtorOpIndexU32 =
    __dtor_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type DtorOpIndexUsize =
    __dtor_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8_3<N, U, V> for __dtor_2<_Traits, T>
where
    __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self { __dtor_2::<_Traits, T>::new::<N, U, V>(p1, p2) }
}

pub trait VisitAlt<T, U, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt(__visitor: Ptr<_Visitor>, __vs: _Vs0);
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

pub trait ConstructInPlaceIndexT<const N: usize, T>: Sized {
    unsafe fn construct(&self, p1: in_place_index_t<N>, __args: Ptr<T>);
}

#[cfg(feature = "unittests")]
pub type DestroyClosureCopyableAny = DestroyClosure<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

pub type DestroyClosureOwnedRelativeTo = DestroyClosure<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>>;

pub type DestroyClosureString = DestroyClosure<__traits_2<Ok<string>, Err<TemporalError>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor<_Traits, T> {
    pub base: __base<T>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __dtor<_Traits, T>, base: __base<T>);

#[cfg(feature = "unittests")]
pub type DtorCopyableAny = __dtor<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0>;

impl<_Traits: Copy, T: Copy> __dtor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
    {
        Self { base: <__base<T> as NewInPlaceIndexTCopyableAny<N, U, V>>::new(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self
    where
        T: New,
    {
        Self { base: __base::<T>::new(p1), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(&self, p1: in_place_index_t<N>, p2: Ptr<U>)
    where
        __base<T>: ConstructInPlaceIndexT<N, U>,
    {
        <__base<T> as ConstructInPlaceIndexT<N, U>>::construct(self, p1, p2);
    }

    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<0>) -> Self
    where
        T: NewWithZone<in_place_index_t<0>, false, (), (), (), false>,
    {
        Self { base: __base::<T>::from_in_place_index_t_2(p1), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __destroy(&self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<Self>>,
    {
        if !self.valueless_by_exception() {
            <VisitationBase as VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<Self>>>::__visit_alt(
                Ptr::to(&mut DestroyClosure::<_Traits> { _empty: 0, _of: PhantomData }),
                self.p(),
            );
        }
        self.m().__index = 255;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<Self>>,
        __base<T>: Destroy,
    {
        self.__destroy();
        <__base<T> as Destroy>::destroy(self);
    }
}

#[cfg(feature = "unittests")]
pub type DtorStringTuple = __dtor<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type DtorASTNode = __dtor<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>;

pub type DtorStringBasicString = __dtor<__traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<string>>>;

pub type DtorOwnedRelativeTo =
    __dtor<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<OwnedRelativeTo>>>;

#[cfg(feature = "unittests")]
pub type DtorArrayType = __dtor<__traits_3<FunctionType, StructType, ArrayType>, UnionFunctionType>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8_3<N, U, V> for __dtor<_Traits, T>
where
    __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self {
        __dtor::<_Traits, T>::new_in_place_index_t::<N, U, V>(p1, p2)
    }
}

impl<_Traits: Copy, T: Copy> New_2<__valueless_t> for __dtor<_Traits, T>
where
    T: New,
{
    #[inline(always)]
    unsafe fn new(p1: __valueless_t) -> Self { __dtor::<_Traits, T>::new(p1) }
}

impl<_Traits: Copy, T: Copy> New_2<in_place_index_t<0>> for __dtor<_Traits, T>
where
    T: NewWithZone<in_place_index_t<0>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>) -> Self { __dtor::<_Traits, T>::from_in_place_index_t(p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DestroyClosure<_Traits> {
    pub _empty: u8,
    pub _of: PhantomData<_Traits>,
}

impl<_Traits: Copy> DestroyClosure<_Traits> {
    #[inline]
    pub unsafe fn call<const N: usize, T: Copy>(&self, __alt: Ptr<__alt<N, T>>)
    where
        __alt<N, T>: Destroy_2,
    {
        <__alt<N, T> as Destroy_2>::destroy(&__alt);
    }
}

pub trait NewInPlaceIndexTI8_3<const N: usize, T, U>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, p2: T) -> Self;
}

pub trait New_2<T>: Sized {
    unsafe fn new(p1: T) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor<_Traits, T> {
    pub base: T,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __ctor<_Traits, T>, base: T);

pub type CtorElementOfImplCorpusType =
    __ctor<__traits_2<i8, ElementOfImplCorpusType>, __dtor_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

impl<_Traits: Copy, T: Copy> __ctor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: NewInPlaceIndexTI8_3<N, U, V>,
    {
        Self { base: <T as NewInPlaceIndexTI8_3<N, U, V>>::new(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type CtorCopyableAny = __ctor<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, DtorCopyableAny>;

impl<_Traits: Copy, T: Copy> __ctor<_Traits, __dtor<_Traits, T>> {
    #[inline]
    pub unsafe fn new<U: Copy>(p1: U) -> Self
    where
        __dtor<_Traits, T>: New_2<U>,
    {
        Self { base: <__dtor<_Traits, T> as New_2<U>>::new(p1), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
        __base<T>: Destroy,
    {
        __dtor::<_Traits, T>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(&self, p1: in_place_index_t<N>, p2: Ptr<U>)
    where
        __base<T>: ConstructInPlaceIndexT<N, U>,
    {
        __dtor::<_Traits, T>::construct::<N, U>(self, p1, p2);
    }

    #[inline]
    pub unsafe fn __generic_construct_traits___copy_constructor(
        __lhs: Ptr<Self>,
        __rhs: Ptr<__copy_constructor<_Traits, T>>,
    ) where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAtCopyableAny<_Traits, T, GenericConstructClosure<_Traits, Ptr<__copy_constructor<_Traits, T>>, T>>,
    {
        __lhs.__destroy();
        if !__rhs.valueless_by_exception() {
            let rhs_index = __rhs.index();
            <VisitationBase as VisitAltAtCopyableAny<
                _Traits,
                T,
                GenericConstructClosure<_Traits, Ptr<__copy_constructor<_Traits, T>>, T>,
            >>::__visit_alt_at(
                rhs_index,
                Ptr::to(&mut GenericConstructClosure::<_Traits, Ptr<__copy_constructor<_Traits, T>>, T> {
                    __lhs,
                    _of: PhantomData,
                }),
                __rhs,
            );
            __lhs.m().__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct<_Rhs: Copy, U: Copy>(__lhs: Ptr<Self>, __rhs: Ptr<U>)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAt<_Traits, _Rhs, T, U, GenericConstructClosure<_Traits, _Rhs, T>>,
    {
        __lhs.__destroy();
        if !__rhs.cast::<__base<T>>().valueless_by_exception() {
            let rhs_index = __rhs.cast::<__base<T>>().index();
            <VisitationBase as VisitAltAt<_Traits, _Rhs, T, U, GenericConstructClosure<_Traits, _Rhs, T>>>::__visit_alt_at(rhs_index, Ptr::to(&mut GenericConstructClosure::<_Traits, _Rhs, T> { __lhs, _of: PhantomData }), __rhs);
            __lhs.m().__index = rhs_index as u8;
        }
    }
}

pub type CtorI32 = __ctor<
    __traits_2<ElementOfImplCorpusType, i32>,
    __dtor_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type CtorI8U8 = __ctor<TraitsI8U8, __dtor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>;

#[cfg(feature = "unittests")]
pub type CtorI8U16 = __ctor<TraitsI8U16, __dtor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>;

pub type CtorU32ElementOfImplCorpusType = __ctor<
    __traits_2<ElementOfImplCorpusType, u32>,
    __dtor_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type CtorSignalT = __ctor<__traits_2<ExitCodeT, SignalT>, __dtor_2<__traits_2<ExitCodeT, SignalT>, UnionExitCodeT>>;

pub type CtorRegister = __ctor<__traits_2<i32, pair<Register, ValueKind>>, DtorRegister>;

pub type CtorString = __ctor<__traits_2<i32, string>, __dtor<__traits_2<i32, string>, UnionI32Available>>;

pub type CtorCompareOperationHint =
    __ctor<__traits_3<monostate, CompareOperationHint, BinaryOperationHint>, DtorBinaryOperationHint>;

#[cfg(feature = "unittests")]
pub type CtorElementOfImplCorpusTypeVariant = __ctor<
    __traits_2<tuple_1_3, tuple::TupleElementOfImplCorpusTypeVariant>,
    __dtor_2<__traits_2<tuple_1_3, tuple::TupleElementOfImplCorpusTypeVariant>, UnionElementOfImplCorpusTypeTuple0>,
>;

impl<T: Copy, U: Copy>
    __ctor<
        __traits_2<T, U>,
        __dtor_2<__traits_2<T, U>, UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, U, 2>, 0, T>>,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_move(p1: in_place_index_t<1>, p2: Ptr<U>) -> Self {
        Self { base: __dtor_2::new_move(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type CtorTuple =
    __ctor<__traits_2<TupleVariant, TupleVariant>, __dtor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>;

#[cfg(feature = "unittests")]
pub type CtorElementOfImplCorpusTypeTuple =
    __ctor<__traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_3>>, DtorElementOfImplCorpusTypeVariant>;

impl<T: Copy, U: Copy> __ctor<__traits_2<T, U>, __dtor_2<__traits_2<T, U>, UnionTriviallyAvailable<0, T, U, 1, 2>>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<0>, p2: Ptr<T>) -> Self {
        Self { base: __dtor_2::new_2(p1, p2), _of: PhantomData }
    }
}

pub type CtorTemporalErrorBool = __ctor<__traits_2<Ok<bool>, Err<TemporalError>>, DtorBool>;

pub type CtorTemporalErrorF64 = __ctor<__traits_2<Ok<f64>, Err<TemporalError>>, DtorF64>;

pub type CtorTemporalErrorIsize = __ctor<__traits_2<Ok<isize>, Err<TemporalError>>, DtorIsize>;

pub type CtorTemporalErrorI8 = __ctor<__traits_2<Ok<i8>, Err<TemporalError>>, DtorI8>;

pub type CtorTemporalErrorString = __ctor<__traits_2<Ok<string>, Err<TemporalError>>, DtorStringBasicString>;

pub type CtorTemporalErrorOwnedRelativeTo =
    __ctor<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>, DtorOwnedRelativeTo>;

pub type CtorTemporalErrorTimeZone = __ctor<__traits_2<Ok<TimeZone>, Err<TemporalError>>, DtorTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __ctor<_Traits, __dtor_2<_Traits, UnionTriviallyAvailable_2<T, 0, U>>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_move_2(p1: in_place_index_t<0>, p2: Ptr<U>) -> Self {
        Self { base: __dtor_2::new_move_2(p1, p2), _of: PhantomData }
    }
}

pub type CtorValue = __ctor<__traits_2<Local<WasmModuleObject>, Local<Value>>, DtorWasmModuleObject>;

pub type CtorTimedHistogramUpdate =
    __ctor<__traits_3<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>, DtorStatsCounterUpdate>;

impl CtorTimedHistogramUpdate {
    #[inline]
    pub unsafe fn new_in_place_index_t_histogram_update(
        p1: in_place_index_t<1>,
        p2: Ptr<TimedHistogramUpdate>,
    ) -> Self {
        Self { base: DtorStatsCounterUpdate::new_trivially_available(p1, p2), _of: PhantomData }
    }
}

pub type CtorLargePageIterator = __ctor<
    __traits_2<ConstPageIterator, ConstLargePageIterator>,
    __dtor_2<__traits_2<ConstPageIterator, ConstLargePageIterator>, UnionPageIterator>,
>;

pub type CtorAccountingAllocator = __ctor<
    __traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>,
    __dtor_2<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
>;

pub type CtorChangeOpAssumption = __ctor<
    __traits_3<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, Ptr<ChangeOpAssumption>>,
    DtorChangeOpAssumption,
>;

pub type CtorChangeOpKind =
    __ctor<__traits_3<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, Ptr<ChangeOpKind>>, DtorChangeOpKind>;

pub type CtorRegisterRepresentation = __ctor<
    __traits_3<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, Ptr<RegisterRepresentation>>,
    DtorRegisterRepresentation,
>;

pub type CtorWordBinopOpKind = __ctor<
    __traits_3<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, Ptr<WordBinopOpKind>>,
    DtorWordBinopOpKind,
>;

pub type CtorWordRepresentation = __ctor<
    __traits_3<OptionMatchWildcard<WordRepresentation>, WordRepresentation, Ptr<WordRepresentation>>,
    DtorWordRepresentation,
>;

pub type CtorOpIndex = __ctor<__traits_3<ValueMatchWildcardWord, OpIndex, Ptr<OpIndex>>, DtorOpIndex>;

pub type CtorFlag = __ctor<__traits_2<Flag, Flag>, __dtor_2<__traits_2<Flag, Flag>, UnionFlag>>;

pub type CtorU32GenericKind =
    __ctor<__traits_2<GenericKind, u32>, __dtor_2<__traits_2<GenericKind, u32>, UnionGenericKind>>;

#[cfg(feature = "testing")]
pub type CtorPrintSymbol =
    __ctor<__traits_2<WasmValue, PrintSymbol>, __dtor_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>;

pub type CtorMessageTemplate = __ctor<
    __traits_2<WasmValue, MessageTemplate>,
    __dtor_2<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>,
>;

#[cfg(feature = "unittests")]
pub type CtorStructType = __ctor<__traits_3<FunctionType, StructType, ArrayType>, DtorArrayType>;

#[cfg(feature = "unittests")]
pub type CtorRefType = __ctor<__traits_2<NumType, RefType>, __dtor_2<__traits_2<NumType, RefType>, UnionNumType>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericConstructClosure<_Traits, _Rhs, T> {
    pub __lhs: Ptr<__ctor<_Traits, __dtor<_Traits, T>>>,
    pub _of: PhantomData<(_Traits, _Rhs)>,
}

impl<_Traits: Copy, _Rhs: Copy, T: Copy> GenericConstructClosure<_Traits, _Rhs, T> {
    #[inline]
    pub unsafe fn call_7<U: Copy, V: Copy>(&self, __rhs_alt: Ptr<__alt<0, U>>)
    where
        T: NewWithIsolate<in_place_index_t<0>, Ptr<U>, V>,
    {
        __construct_at_with_2_args_3::<_, _, _, V>(self.__lhs.__data.p(), IN_PLACE_INDEX_0, __rhs_alt.__value.p());
    }

    #[inline]
    pub unsafe fn call_5<U: Copy, V: Copy>(&self, __rhs_alt: Ptr<__alt<1, U>>)
    where
        T: NewWithInPlaceIndexTAndArgs<1, Ptr<U>, V>,
    {
        __construct_at_union::<_, V, _, _>(self.__lhs.__data.p(), IN_PLACE_INDEX_1, __rhs_alt.__value.p());
    }

    #[inline]
    pub unsafe fn call_2<U: Copy, V: Copy>(&self, __rhs_alt: Ptr<__alt<2, U>>)
    where
        T: NewWithInPlaceIndexTAndArgs<2, Ptr<U>, V>,
    {
        __construct_at_union::<_, V, _, _>(self.__lhs.__data.p(), IN_PLACE_INDEX_2, __rhs_alt.__value.p());
    }

    #[inline]
    pub unsafe fn call_3<U: Copy, V: Copy>(&self, __rhs_alt: Ptr<__alt<3, U>>)
    where
        T: NewWithInPlaceIndexTAndArgs<3, Ptr<U>, V>,
    {
        __construct_at_union::<_, V, _, _>(self.__lhs.__data.p(), IN_PLACE_INDEX_3, __rhs_alt.__value.p());
    }

    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(&self, __rhs_alt: Ptr<__alt<1, U>>)
    where
        Ptr<T>: ConstructAtCopyAssignable<in_place_index_t<1>, Ptr<U>, V, ()>,
    {
        __construct_at_with_2_args::<_, _, _, V, ()>(self.__lhs.__data.p(), IN_PLACE_INDEX_1, __rhs_alt.__value.p());
    }

    #[inline]
    pub unsafe fn call_4<U: Copy, V: Copy>(&self, __rhs_alt: __alt<0, U>)
    where
        T: NewWithIsolate<in_place_index_t<0>, U, V>,
    {
        __construct_at_with_2_args_3::<_, _, _, V>(self.__lhs.__data.p(), IN_PLACE_INDEX_0, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call_8<U: Copy, V: Copy>(&self, __rhs_alt: Ptr<__alt<0, U>>)
    where
        Ptr<T>: ConstructAtCopyAssignable<in_place_index_t<0>, Ptr<U>, V, ()>,
    {
        __construct_at_with_2_args::<_, _, _, V, ()>(self.__lhs.__data.p(), IN_PLACE_INDEX_0, __rhs_alt.__value.p());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Traits: Copy, _Rhs: Copy, T: Copy, U: Copy> GenericConstructClosure<_Traits, _Rhs, UnionAvailable<T, 0, U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_6<V: Copy, W: Copy>(&self, __rhs_alt: Ptr<__alt<2, V>>)
    where
        UnionAvailable<T, 0, U>: memory::ConstructInPlaceIndexT<2, V, W>,
    {
        __construct_at_with_2_args::<_, _, _, W, _>(self.__lhs.__data.p(), IN_PLACE_INDEX_2, __rhs_alt.__value.p());
    }
}

#[cfg(feature = "unittests")]
impl<_Rhs: Copy> GenericConstructClosure<TraitsF64, _Rhs, UnionMonostateAvailable> {
    #[inline]
    pub unsafe fn call_6<T: Copy>(&self, __rhs_alt: __alt<1, usize>) {
        __construct_at_union::<_, T, _, _>(self.__lhs.__data.p(), IN_PLACE_INDEX_1, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call_9<T: Copy>(&self, __rhs_alt: __alt<2, f64>) {
        __construct_at_union::<_, T, _, _>(self.__lhs.__data.p(), IN_PLACE_INDEX_2, __rhs_alt.__value);
    }

    #[inline]
    pub unsafe fn call_10<T: Copy>(&self, __rhs_alt: Ptr<AltIRObject>)
    where
        UnionIRObject: NewInPlaceIndexT<Ptr<vector<IRObject, allocator<IRObject>>>, T>,
    {
        __construct_at_union::<_, T, _, _>(self.__lhs.__data.p(), IN_PLACE_INDEX, __rhs_alt.__value.p());
    }
}

pub trait VisitAltAtCopyableAny<T, U, _Visitor>: Sized {
    unsafe fn __visit_alt_at(__index: usize, __visitor: Ptr<_Visitor>, __vs: Ptr<__copy_constructor<T, U>>);
}

pub trait VisitAltAt<T, _Vs0, U, V, _Visitor>: Sized {
    unsafe fn __visit_alt_at(__index: usize, __visitor: Ptr<_Visitor>, __vs: Ptr<V>);
}

#[cfg(feature = "unittests")]
pub type GenericConstructClosureString = GenericConstructClosure<
    TraitsF64,
    Ptr<__copy_constructor<TraitsF64, UnionMonostateAvailable>>,
    UnionMonostateAvailable,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureUsize =
    GenericConstructClosure<TraitsF64, __move_constructor<TraitsF64, UnionMonostateAvailable>, UnionMonostateAvailable>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureTupleVariant = GenericConstructClosure<
    TraitsElementOfImplCorpusTypeVariant,
    __move_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    UnionElementOfImplCorpusTypeList,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureElementOfImplCorpusTypeTuple = GenericConstructClosure<
    TraitsElementOfImplCorpusTypeVariant,
    Ptr<__copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>,
    UnionElementOfImplCorpusTypeList,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureU8 = GenericConstructClosure<
    TraitsI8U8,
    Ptr<__copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>,
    UnionAvailable<UnionI8VariantU8, 0>,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureI8U8 = GenericConstructClosure<
    TraitsI8U8,
    __move_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>,
    UnionAvailable<UnionI8VariantU8, 0>,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureRegexpDFAEdgeVector =
    GenericConstructClosure<TraitsASTNode, MoveConstructorASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureRegexpDFAEdge = GenericConstructClosure<
    TraitsASTNode,
    Ptr<CopyConstructorASTNode>,
    UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureU16 = GenericConstructClosure<
    TraitsI8U16,
    Ptr<__copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>,
    UnionAvailable<UnionI8VariantU16, 0>,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureI8U16 = GenericConstructClosure<
    TraitsI8U16,
    __move_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>,
    UnionAvailable<UnionI8VariantU16, 0>,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureCopyableAnyCopyConstructor = GenericConstructClosure<
    __traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    Ptr<CopyConstructorCopyableAny>,
    UnionCopyableAny0,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureCopyableAnyMoveConstructor = GenericConstructClosure<
    __traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    MoveConstructorCopyableAny,
    UnionCopyableAny0,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureCopyableAnyList = GenericConstructClosure<
    TraitsString,
    Ptr<CopyConstructorStringTuple>,
    UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureCopyableAnyTuple = GenericConstructClosure<
    TraitsString,
    MoveConstructorStringTuple,
    UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureStructType = GenericConstructClosure<
    __traits_3<FunctionType, StructType, ArrayType>,
    MoveConstructorArrayType,
    UnionFunctionType,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureFunctionType = GenericConstructClosure<
    __traits_3<FunctionType, StructType, ArrayType>,
    Ptr<CopyConstructorArrayType>,
    UnionFunctionType,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureElementOfImplCorpusType = GenericConstructClosure<
    __traits_2<TupleVariant, TupleVariant>,
    Ptr<__copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>,
    UnionTupleList,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureTupleList = GenericConstructClosure<
    __traits_2<TupleVariant, TupleVariant>,
    __move_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>,
    UnionTupleList,
>;

impl<U: Copy, T: Copy, _Traits: Copy, _Rhs: Copy, T_2: Copy, V: Copy> CallWithRhsAlt<Ptr<__alt<0, U>>, T, V>
    for GenericConstructClosure<_Traits, _Rhs, T_2>
where
    T_2: NewWithIsolate<in_place_index_t<0>, Ptr<U>, V>,
{
    #[inline(always)]
    unsafe fn call(&self, __rhs_alt: Ptr<__alt<0, U>>) {
        GenericConstructClosure::<_Traits, _Rhs, T_2>::call_7::<U, V>(self, __rhs_alt)
    }
}

impl<U: Copy, T: Copy, _Traits: Copy, _Rhs: Copy, T_2: Copy, V: Copy> CallWithRhsAlt<Ptr<__alt<2, U>>, T, V>
    for GenericConstructClosure<_Traits, _Rhs, T_2>
where
    T_2: NewWithInPlaceIndexTAndArgs<2, Ptr<U>, V>,
{
    #[inline(always)]
    unsafe fn call(&self, __rhs_alt: Ptr<__alt<2, U>>) {
        GenericConstructClosure::<_Traits, _Rhs, T_2>::call_2::<U, V>(self, __rhs_alt)
    }
}

impl<U: Copy, T: Copy, _Traits: Copy, _Rhs: Copy, T_2: Copy, V: Copy> CallWithRhsAlt<Ptr<__alt<3, U>>, T, V>
    for GenericConstructClosure<_Traits, _Rhs, T_2>
where
    T_2: NewWithInPlaceIndexTAndArgs<3, Ptr<U>, V>,
{
    #[inline(always)]
    unsafe fn call(&self, __rhs_alt: Ptr<__alt<3, U>>) {
        GenericConstructClosure::<_Traits, _Rhs, T_2>::call_3::<U, V>(self, __rhs_alt)
    }
}

impl<U: Copy, T: Copy, _Traits: Copy, _Rhs: Copy, T_2: Copy, V: Copy> CallWithRhsAlt<Ptr<__alt<1, U>>, T, V>
    for GenericConstructClosure<_Traits, _Rhs, T_2>
where
    Ptr<T_2>: ConstructAtCopyAssignable<in_place_index_t<1>, Ptr<U>, V, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, __rhs_alt: Ptr<__alt<1, U>>) {
        GenericConstructClosure::<_Traits, _Rhs, T_2>::call::<U, V>(self, __rhs_alt)
    }
}

impl<U: Copy, T: Copy, _Traits: Copy, _Rhs: Copy, T_2: Copy, V: Copy> CallWithRhsAlt<__alt<0, U>, T, V>
    for GenericConstructClosure<_Traits, _Rhs, T_2>
where
    T_2: NewWithIsolate<in_place_index_t<0>, U, V>,
{
    #[inline(always)]
    unsafe fn call(&self, __rhs_alt: __alt<0, U>) {
        GenericConstructClosure::<_Traits, _Rhs, T_2>::call_4::<U, V>(self, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy, T_2: Copy> CallWithRhsAlt<__alt<1, usize>, T, T_2>
    for GenericConstructClosure<TraitsF64, _Rhs, UnionMonostateAvailable>
{
    #[inline(always)]
    unsafe fn call(&self, __rhs_alt: __alt<1, usize>) {
        GenericConstructClosure::<TraitsF64, _Rhs, UnionMonostateAvailable>::call_6::<T_2>(self, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy, T_2: Copy> CallWithRhsAlt<__alt<2, f64>, T, T_2>
    for GenericConstructClosure<TraitsF64, _Rhs, UnionMonostateAvailable>
{
    #[inline(always)]
    unsafe fn call(&self, __rhs_alt: __alt<2, f64>) {
        GenericConstructClosure::<TraitsF64, _Rhs, UnionMonostateAvailable>::call_9::<T_2>(self, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy, T_2: Copy> CallWithRhsAlt<Ptr<AltIRObject>, T, T_2>
    for GenericConstructClosure<TraitsF64, _Rhs, UnionMonostateAvailable>
where
    UnionIRObject: NewInPlaceIndexT<Ptr<vector<IRObject, allocator<IRObject>>>, T_2>,
{
    #[inline(always)]
    unsafe fn call(&self, __rhs_alt: Ptr<AltIRObject>) {
        GenericConstructClosure::<TraitsF64, _Rhs, UnionMonostateAvailable>::call_10::<T_2>(self, __rhs_alt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_2<_Traits, T> {
    pub base: __ctor<_Traits, __dtor_2<_Traits, T>>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __move_constructor_2<_Traits, T>, base: __ctor<_Traits, __dtor_2<_Traits, T>>);

impl<_Traits: Copy, T: Copy> __move_constructor_2<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
    {
        Self { base: __ctor::new_in_place_index_t::<_, _, V>(p1, p2), _of: PhantomData }
    }
}

pub type MoveConstructorElementOfImplCorpusType = __move_constructor_2<
    TraitsElementOfImplCorpusType,
    __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
>;

pub type MoveConstructorRegister =
    __move_constructor_2<__traits_2<i32, pair<Register, ValueKind>>, UnionI32TriviallyAvailable>;

pub type MoveConstructorBinaryOperationHint = __move_constructor_2<
    __traits_3<monostate, CompareOperationHint, BinaryOperationHint>,
    UnionMonostateTriviallyAvailable,
>;

impl<T: Copy, U: Copy>
    __move_constructor_2<__traits_2<T, U>, UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, U, 2>, 0, T>>
{
    #[inline]
    pub unsafe fn new_move(p1: in_place_index_t<1>, p2: Ptr<U>) -> Self {
        Self { base: __ctor::new_in_place_index_t_move(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type MoveConstructorElementOfImplCorpusTypeVariant = __move_constructor_2<
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_3>>,
    UnionElementOfImplCorpusTypeVariant,
>;

impl<T: Copy, U: Copy> __move_constructor_2<__traits_2<T, U>, UnionTriviallyAvailable<0, T, U, 1, 2>> {
    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, p2: Ptr<T>) -> Self {
        Self { base: __ctor::new_in_place_index_t_2(p1, p2), _of: PhantomData }
    }
}

pub type MoveConstructorBool = __move_constructor_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

pub type MoveConstructorF64 = __move_constructor_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type MoveConstructorIsize = __move_constructor_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type MoveConstructorI8 = __move_constructor_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type MoveConstructorTimeZone = __move_constructor_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __move_constructor_2<_Traits, UnionTriviallyAvailable_2<T, 0, U>> {
    #[inline]
    pub unsafe fn new_move_2(p1: in_place_index_t<0>, p2: Ptr<U>) -> Self {
        Self { base: __ctor::new_in_place_index_t_move_2(p1, p2), _of: PhantomData }
    }
}

pub type MoveConstructorWasmModuleObject =
    __move_constructor_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type MoveConstructorStatsCounterUpdate = __move_constructor_2<
    __traits_3<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable_2<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

impl MoveConstructorStatsCounterUpdate {
    #[inline]
    pub unsafe fn new_trivially_available(p1: in_place_index_t<1>, p2: Ptr<TimedHistogramUpdate>) -> Self {
        Self { base: CtorTimedHistogramUpdate::new_in_place_index_t_histogram_update(p1, p2), _of: PhantomData }
    }
}

pub type MoveConstructorChangeOpAssumption = __move_constructor_2<
    __traits_3<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, Ptr<ChangeOpAssumption>>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type MoveConstructorChangeOpKind = __move_constructor_2<
    __traits_3<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, Ptr<ChangeOpKind>>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type MoveConstructorRegisterRepresentation = __move_constructor_2<
    __traits_3<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, Ptr<RegisterRepresentation>>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type MoveConstructorWordBinopOpKind = __move_constructor_2<
    __traits_3<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, Ptr<WordBinopOpKind>>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type MoveConstructorWordRepresentation = __move_constructor_2<
    __traits_3<OptionMatchWildcard<WordRepresentation>, WordRepresentation, Ptr<WordRepresentation>>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type MoveConstructorOpIndexF32 =
    __move_constructor_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type MoveConstructorOpIndex =
    __move_constructor_2<__traits_3<ValueMatchWildcardWord, OpIndex, Ptr<OpIndex>>, UnionValueMatchWildcard>;

pub type MoveConstructorOpIndexU32 =
    __move_constructor_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type MoveConstructorOpIndexUsize =
    __move_constructor_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor<_Traits, T> {
    pub base: __ctor<_Traits, __dtor<_Traits, T>>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __move_constructor<_Traits, T>, base: __ctor<_Traits, __dtor<_Traits, T>>);

#[cfg(feature = "unittests")]
pub type MoveConstructorCopyableAny =
    __move_constructor<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0>;

impl<_Traits: Copy, T: Copy> __move_constructor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
    {
        Self { base: __ctor::new_in_place_index_t::<_, _, V>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new<U: Copy>(p1: U) -> Self
    where
        __dtor<_Traits, T>: New_2<U>,
    {
        Self { base: __ctor::<_Traits, __dtor<_Traits, T>>::new::<U>(p1), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(&self, p1: in_place_index_t<N>, p2: Ptr<U>)
    where
        __base<T>: ConstructInPlaceIndexT<N, U>,
    {
        __ctor::<_Traits, __dtor<_Traits, T>>::construct::<N, U>(self, p1, p2);
    }

    #[inline]
    pub unsafe fn construct_move(&self, __that: Ptr<Self>)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAt<_Traits, Self, T, Self, GenericConstructClosure<_Traits, Self, T>>,
    {
        let made = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            core::mem::offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor::<_Traits, __dtor<_Traits, T>>::__generic_construct::<
            __move_constructor<_Traits, T>,
            __move_constructor<_Traits, T>,
        >(self.p().cast(), __that);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
        __base<T>: Destroy,
    {
        __ctor::<_Traits, __dtor<_Traits, T>>::destroy(self);
    }
}

#[cfg(feature = "unittests")]
pub type MoveConstructorStringTuple =
    __move_constructor<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type MoveConstructorASTNode = __move_constructor<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>;

pub type MoveConstructorStringBasicString =
    __move_constructor<__traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<string>>>;

pub type MoveConstructorOwnedRelativeTo = __move_constructor<
    __traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>,
    UnionAvailable_2<4, 0, Ok<OwnedRelativeTo>>,
>;

#[cfg(feature = "unittests")]
pub type MoveConstructorArrayType =
    __move_constructor<__traits_3<FunctionType, StructType, ArrayType>, UnionFunctionType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_2<_Traits, T> {
    pub base: __move_constructor_2<_Traits, T>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __copy_constructor_2<_Traits, T>, base: __move_constructor_2<_Traits, T>);

impl<_Traits: Copy, T: Copy> __copy_constructor_2<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
    {
        Self { base: __move_constructor_2::<_Traits, T>::new::<N, U, V>(p1, p2), _of: PhantomData }
    }
}

pub type CopyConstructorElementOfImplCorpusType = __copy_constructor_2<
    TraitsElementOfImplCorpusType,
    __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
>;

pub type CopyConstructorRegister =
    __copy_constructor_2<__traits_2<i32, pair<Register, ValueKind>>, UnionI32TriviallyAvailable>;

pub type CopyConstructorBinaryOperationHint = __copy_constructor_2<
    __traits_3<monostate, CompareOperationHint, BinaryOperationHint>,
    UnionMonostateTriviallyAvailable,
>;

impl<T: Copy, U: Copy>
    __copy_constructor_2<__traits_2<T, U>, UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, U, 2>, 0, T>>
{
    #[inline]
    pub unsafe fn new_move(p1: in_place_index_t<1>, p2: Ptr<U>) -> Self {
        Self { base: __move_constructor_2::new_move(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type CopyConstructorElementOfImplCorpusTypeVariant = __copy_constructor_2<
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_3>>,
    UnionElementOfImplCorpusTypeVariant,
>;

impl<T: Copy, U: Copy> __copy_constructor_2<__traits_2<T, U>, UnionTriviallyAvailable<0, T, U, 1, 2>> {
    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, p2: Ptr<T>) -> Self {
        Self { base: __move_constructor_2::new_2(p1, p2), _of: PhantomData }
    }
}

pub type CopyConstructorBool = __copy_constructor_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

pub type CopyConstructorF64 = __copy_constructor_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type CopyConstructorIsize = __copy_constructor_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type CopyConstructorI8 = __copy_constructor_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type CopyConstructorTimeZone = __copy_constructor_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __copy_constructor_2<_Traits, UnionTriviallyAvailable_2<T, 0, U>> {
    #[inline]
    pub unsafe fn new_move_2(p1: in_place_index_t<0>, p2: Ptr<U>) -> Self {
        Self { base: __move_constructor_2::new_move_2(p1, p2), _of: PhantomData }
    }
}

pub type CopyConstructorWasmModuleObject =
    __copy_constructor_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type CopyConstructorStatsCounterUpdate = __copy_constructor_2<
    __traits_3<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable_2<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

impl CopyConstructorStatsCounterUpdate {
    #[inline]
    pub unsafe fn new_trivially_available(p1: in_place_index_t<1>, p2: Ptr<TimedHistogramUpdate>) -> Self {
        Self { base: MoveConstructorStatsCounterUpdate::new_trivially_available(p1, p2), _of: PhantomData }
    }
}

pub type CopyConstructorChangeOpAssumption = __copy_constructor_2<
    __traits_3<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, Ptr<ChangeOpAssumption>>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type CopyConstructorChangeOpKind = __copy_constructor_2<
    __traits_3<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, Ptr<ChangeOpKind>>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type CopyConstructorRegisterRepresentation = __copy_constructor_2<
    __traits_3<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, Ptr<RegisterRepresentation>>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type CopyConstructorWordBinopOpKind = __copy_constructor_2<
    __traits_3<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, Ptr<WordBinopOpKind>>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type CopyConstructorWordRepresentation = __copy_constructor_2<
    __traits_3<OptionMatchWildcard<WordRepresentation>, WordRepresentation, Ptr<WordRepresentation>>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type CopyConstructorOpIndexF32 =
    __copy_constructor_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type CopyConstructorOpIndex =
    __copy_constructor_2<__traits_3<ValueMatchWildcardWord, OpIndex, Ptr<OpIndex>>, UnionValueMatchWildcard>;

pub type CopyConstructorOpIndexU32 =
    __copy_constructor_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type CopyConstructorOpIndexUsize =
    __copy_constructor_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8<N, U, V>
    for __copy_constructor_2<_Traits, T>
where
    __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self { __copy_constructor_2::<_Traits, T>::new::<N, U, V>(p1, p2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor<_Traits, T> {
    pub base: __move_constructor<_Traits, T>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __copy_constructor<_Traits, T>, base: __move_constructor<_Traits, T>);

#[cfg(feature = "unittests")]
pub type CopyConstructorCopyableAny =
    __copy_constructor<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0>;

impl<_Traits: Copy, T: Copy> __copy_constructor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
    {
        Self { base: __move_constructor::<_Traits, T>::new_in_place_index_t::<N, U, V>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new<U: Copy>(p1: U) -> Self
    where
        __dtor<_Traits, T>: New_2<U>,
    {
        Self { base: __move_constructor::<_Traits, T>::new::<U>(p1), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(&self, p1: in_place_index_t<N>, p2: Ptr<U>)
    where
        __base<T>: ConstructInPlaceIndexT<N, U>,
    {
        __move_constructor::<_Traits, T>::construct::<N, U>(self, p1, p2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, __that: Ptr<Self>)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAtCopyableAny<_Traits, T, GenericConstructClosure<_Traits, Ptr<Self>, T>>,
    {
        let made = Self::new(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            core::mem::offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor::<_Traits, __dtor<_Traits, T>>::__generic_construct_traits___copy_constructor(
            self.base.base.p(),
            __that,
        );
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAt<
                _Traits,
                __move_constructor<_Traits, T>,
                T,
                __move_constructor<_Traits, T>,
                GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>,
            >,
    {
        __move_constructor::<_Traits, T>::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
        __base<T>: Destroy,
    {
        __move_constructor::<_Traits, T>::destroy(self);
    }
}

#[cfg(feature = "unittests")]
pub type CopyConstructorStringTuple =
    __copy_constructor<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type CopyConstructorASTNode = __copy_constructor<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>;

pub type CopyConstructorStringBasicString =
    __copy_constructor<__traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_2<4, 0, Ok<string>>>;

#[cfg(feature = "unittests")]
pub type CopyConstructorArrayType =
    __copy_constructor<__traits_3<FunctionType, StructType, ArrayType>, UnionFunctionType>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8<N, U, V>
    for __copy_constructor<_Traits, T>
where
    __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self {
        __copy_constructor::<_Traits, T>::new_in_place_index_t::<N, U, V>(p1, p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyConstructorOkTraits<_Traits, T> {
    pub base: __move_constructor<_Traits, T>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] CopyConstructorOkTraits<_Traits, T>, base: __move_constructor<_Traits, T>);

impl<T: Copy, U: Copy, V: Copy> CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V> {
    #[inline]
    pub unsafe fn new<const N: usize, W: Copy, X: Copy>(p1: in_place_index_t<N>, p2: W) -> Self
    where
        __base<V>: NewInPlaceIndexTCopyableAny<N, W, X>,
    {
        Self {
            base: __move_constructor::<__traits_2<Ok<T>, Err<U>>, V>::new_in_place_index_t::<N, W, X>(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<
                __traits_2<Ok<T>, Err<U>>,
                V,
                DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
                Ptr<__dtor<__traits_2<Ok<T>, Err<U>>, V>>,
            >,
        __base<V>: Destroy,
    {
        __move_constructor::<__traits_2<Ok<T>, Err<U>>, V>::destroy(self);
    }
}

pub type CopyConstructorOwnedRelativeTo = CopyConstructorOkTraits<
    __traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>,
    UnionAvailable_2<4, 0, Ok<OwnedRelativeTo>>,
>;

impl<const N: usize, W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> NewInPlaceIndexTI8<N, W, X>
    for CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V>
where
    __base<V>: NewInPlaceIndexTCopyableAny<N, W, X>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: W) -> Self {
        CopyConstructorOkTraits::<__traits_2<Ok<T>, Err<U>>, V>::new::<N, W, X>(p1, p2)
    }
}

pub trait NewInPlaceIndexTI8<const N: usize, T, U>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, p2: T) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment<_Traits, T> {
    pub base: T,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __assignment<_Traits, T>, base: T);

pub type AssignmentElementOfImplCorpusType = __assignment<
    __traits_2<i8, ElementOfImplCorpusType>,
    __copy_constructor_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>,
>;

impl<_Traits: Copy, T: Copy> __assignment<_Traits, T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: NewInPlaceIndexTI8<N, U, V>,
    {
        Self { base: <T as NewInPlaceIndexTI8<N, U, V>>::new(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type AssignmentCopyableAny =
    __assignment<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyConstructorCopyableAny>;

impl<_Traits: Copy, T: Copy> __assignment<_Traits, __copy_constructor<_Traits, T>> {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAtCopyableAny<_Traits, T, GenericConstructClosure<_Traits, Ptr<__copy_constructor<_Traits, T>>, T>>,
    {
        __copy_constructor::<_Traits, T>::construct_copy(self, other.cast());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAt<
                _Traits,
                __move_constructor<_Traits, T>,
                T,
                __move_constructor<_Traits, T>,
                GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>,
            >,
    {
        __copy_constructor::<_Traits, T>::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
        __base<T>: Destroy,
    {
        __copy_constructor::<_Traits, T>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(&self, p1: in_place_index_t<N>, p2: Ptr<U>)
    where
        __base<T>: ConstructInPlaceIndexT<N, U>,
    {
        __copy_constructor::<_Traits, T>::construct::<N, U>(self, p1, p2);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        T: NewWithZone<in_place_index_t<0>, false, (), (), (), false>,
    {
        Self { base: __copy_constructor::new(p1), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __emplace_0_move<_Args0: Copy>(&self, __args: Ptr<_Args0>) -> Ptr<_Args0>
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
        T: NewWithIsolate<in_place_index_t<0>, Ptr<_Args0>, _Args0>,
        AccessUnion: GetAltUnion<T, 0, _Args0, Ptr<T>>,
    {
        self.__destroy();
        __construct_at_with_2_args_3::<_, _, _, _Args0>(self.__data.p(), IN_PLACE_INDEX_0, __args);
        self.m().__index = 0;
        AccessBase::__get_alt::<_, _, _Args0>(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __emplace<_Args0: Copy, U: Copy, V: Copy>(&self, __args: Ptr<U>) -> Ptr<U>
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
        T: NewWithInPlaceIndexTAndArgs<1, Ptr<U>, _Args0>,
        AccessUnion: GetAltUnion_2<T, 1, U, Ptr<T>, V>,
    {
        self.__destroy();
        __construct_at_union::<_, _Args0, _, _>(self.__data.p(), IN_PLACE_INDEX_1, __args);
        self.m().__index = 1;
        AccessBase::__get_alt_traits_1::<_, _, U, V>(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __emplace_2_2<_Args0: Copy, U: Copy>(&self, __args: Ptr<_Args0>) -> Ptr<_Args0>
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
        T: NewWithInPlaceIndexTAndArgs<2, Ptr<_Args0>, _Args0>,
        AccessUnion: GetAltUnion_3<T, 2, _Args0, Ptr<T>, U>,
    {
        self.__destroy();
        __construct_at_union::<_, _Args0, _, _>(self.__data.p(), IN_PLACE_INDEX_2, __args);
        self.m().__index = 2;
        AccessBase::__get_alt_traits_2::<_, _, _Args0, U>(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __emplace_1<_Args0: Copy, U: Copy>(&self, __args: Ptr<_Args0>) -> Ptr<_Args0>
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
        Ptr<T>: ConstructAtCopyAssignable<in_place_index_t<1>, Ptr<_Args0>, _Args0, ()>,
        AccessUnion: GetAltUnion_2<T, 1, _Args0, Ptr<T>, U>,
    {
        self.__destroy();
        __construct_at_with_2_args::<_, _, _, _Args0, ()>(self.__data.p(), IN_PLACE_INDEX_1, __args);
        self.m().__index = 1;
        AccessBase::__get_alt_traits_1::<_, _, _Args0, U>(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __emplace_2<U: Copy, V: Copy>(&self) -> Ptr<U>
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
        T: NewWithInPlaceIndexT<2>,
        AccessUnion: GetAltUnion_3<T, 2, U, Ptr<T>, V>,
    {
        self.__destroy();
        __construct_at_in_place_index_t(self.__data.p(), IN_PLACE_INDEX_2);
        self.m().__index = 2;
        AccessBase::__get_alt_traits_2::<_, _, U, V>(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __assign_alt<const IP: usize, _Tp: Copy, _Arg: Copy, U: Copy>(
        &self,
        __a: Ptr<__alt<IP, _Tp>>,
        __arg: Ptr<_Tp>,
    ) where
        Self: Emplace<_Tp, IP, _Arg, U>,
    {
        if self.index() == IP {
            __a.m().__value = *__arg;
        } else {
            <Self as Emplace<_Tp, IP, _Arg, U>>::__emplace(self, __arg);
        }
    }
}

pub type AssignmentI32 = __assignment<
    __traits_2<ElementOfImplCorpusType, i32>,
    __copy_constructor_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type AssignmentI8U8 = __assignment<TraitsI8U8, __copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>;

#[cfg(feature = "unittests")]
pub type AssignmentI8U16 =
    __assignment<TraitsI8U16, __copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>;

pub type AssignmentU32ElementOfImplCorpusType = __assignment<
    __traits_2<ElementOfImplCorpusType, u32>,
    __copy_constructor_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type AssignmentSignalT =
    __assignment<__traits_2<ExitCodeT, SignalT>, __copy_constructor_2<__traits_2<ExitCodeT, SignalT>, UnionExitCodeT>>;

pub type AssignmentRegister = __assignment<__traits_2<i32, pair<Register, ValueKind>>, CopyConstructorRegister>;

pub type AssignmentString =
    __assignment<__traits_2<i32, string>, __copy_constructor<__traits_2<i32, string>, UnionI32Available>>;

pub type AssignmentCompareOperationHint =
    __assignment<__traits_3<monostate, CompareOperationHint, BinaryOperationHint>, CopyConstructorBinaryOperationHint>;

#[cfg(feature = "unittests")]
pub type AssignmentElementOfImplCorpusTypeVariant = __assignment<
    __traits_2<tuple_1_3, tuple::TupleElementOfImplCorpusTypeVariant>,
    __copy_constructor_2<
        __traits_2<tuple_1_3, tuple::TupleElementOfImplCorpusTypeVariant>,
        UnionElementOfImplCorpusTypeTuple0,
    >,
>;

impl<T: Copy, U: Copy>
    __assignment<
        __traits_2<T, U>,
        __copy_constructor_2<__traits_2<T, U>, UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, U, 2>, 0, T>>,
    >
{
    #[inline]
    pub unsafe fn with__move(p1: in_place_index_t<1>, p2: Ptr<U>) -> Self {
        Self { base: __copy_constructor_2::new_move(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type AssignmentTuple = __assignment<
    __traits_2<TupleVariant, TupleVariant>,
    __copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>,
>;

#[cfg(feature = "unittests")]
pub type AssignmentElementOfImplCorpusTypeTuple = __assignment<
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_3>>,
    CopyConstructorElementOfImplCorpusTypeVariant,
>;

impl<T: Copy, U: Copy>
    __assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, UnionTriviallyAvailable<0, T, U, 1, 2>>>
{
    #[inline]
    pub unsafe fn with__2(p1: in_place_index_t<0>, p2: Ptr<T>) -> Self {
        Self { base: __copy_constructor_2::new_2(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __assign_alt<const IP: usize, _Tp: Copy, _Arg: Copy>(&self, __a: Ptr<__alt<IP, _Tp>>, __arg: Ptr<_Tp>)
    where
        Self: EmplaceI8<_Tp, IP, _Arg, ()>,
    {
        if self.index_2() == IP {
            __a.m().__value = *__arg;
        } else {
            <Self as EmplaceI8<_Tp, IP, _Arg, ()>>::__emplace(self, __arg);
        }
    }
}

pub type AssignmentTemporalErrorBool = __assignment<__traits_2<Ok<bool>, Err<TemporalError>>, CopyConstructorBool>;

pub type AssignmentTemporalErrorF64 = __assignment<__traits_2<Ok<f64>, Err<TemporalError>>, CopyConstructorF64>;

pub type AssignmentTemporalErrorIsize = __assignment<__traits_2<Ok<isize>, Err<TemporalError>>, CopyConstructorIsize>;

pub type AssignmentTemporalErrorI8 = __assignment<__traits_2<Ok<i8>, Err<TemporalError>>, CopyConstructorI8>;

pub type AssignmentTemporalErrorString =
    __assignment<__traits_2<Ok<string>, Err<TemporalError>>, CopyConstructorStringBasicString>;

impl<T: Copy, U: Copy, V: Copy>
    __assignment<__traits_2<Ok<T>, Err<U>>, CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V>>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<
                __traits_2<Ok<T>, Err<U>>,
                V,
                DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
                Ptr<__dtor<__traits_2<Ok<T>, Err<U>>, V>>,
            >,
        __base<V>: Destroy,
    {
        CopyConstructorOkTraits::<__traits_2<Ok<T>, Err<U>>, V>::destroy(self);
    }
}

pub type AssignmentTemporalErrorOwnedRelativeTo =
    __assignment<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>, CopyConstructorOwnedRelativeTo>;

pub type AssignmentTemporalErrorTimeZone =
    __assignment<__traits_2<Ok<TimeZone>, Err<TemporalError>>, CopyConstructorTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy>
    __assignment<_Traits, __copy_constructor_2<_Traits, UnionTriviallyAvailable_2<T, 0, U>>>
{
    #[inline]
    pub unsafe fn with__move_2(p1: in_place_index_t<0>, p2: Ptr<U>) -> Self {
        Self { base: __copy_constructor_2::new_move_2(p1, p2), _of: PhantomData }
    }
}

pub type AssignmentValue =
    __assignment<__traits_2<Local<WasmModuleObject>, Local<Value>>, CopyConstructorWasmModuleObject>;

pub type AssignmentTimedHistogramUpdate = __assignment<
    __traits_3<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    CopyConstructorStatsCounterUpdate,
>;

impl AssignmentTimedHistogramUpdate {
    #[inline]
    pub unsafe fn with_histogram_update(p1: in_place_index_t<1>, p2: Ptr<TimedHistogramUpdate>) -> Self {
        Self { base: CopyConstructorStatsCounterUpdate::new_trivially_available(p1, p2), _of: PhantomData }
    }
}

pub type AssignmentLargePageIterator = __assignment<
    __traits_2<ConstPageIterator, ConstLargePageIterator>,
    __copy_constructor_2<__traits_2<ConstPageIterator, ConstLargePageIterator>, UnionPageIterator>,
>;

pub type AssignmentAccountingAllocator = __assignment<
    __traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>,
    __copy_constructor_2<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
>;

pub type AssignmentChangeOpAssumption = __assignment<
    __traits_3<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, Ptr<ChangeOpAssumption>>,
    CopyConstructorChangeOpAssumption,
>;

pub type AssignmentChangeOpKind = __assignment<
    __traits_3<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, Ptr<ChangeOpKind>>,
    CopyConstructorChangeOpKind,
>;

pub type AssignmentRegisterRepresentation = __assignment<
    __traits_3<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, Ptr<RegisterRepresentation>>,
    CopyConstructorRegisterRepresentation,
>;

pub type AssignmentWordBinopOpKind = __assignment<
    __traits_3<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, Ptr<WordBinopOpKind>>,
    CopyConstructorWordBinopOpKind,
>;

pub type AssignmentWordRepresentation = __assignment<
    __traits_3<OptionMatchWildcard<WordRepresentation>, WordRepresentation, Ptr<WordRepresentation>>,
    CopyConstructorWordRepresentation,
>;

pub type AssignmentOpIndex =
    __assignment<__traits_3<ValueMatchWildcardWord, OpIndex, Ptr<OpIndex>>, CopyConstructorOpIndex>;

pub type AssignmentFlag = __assignment<__traits_2<Flag, Flag>, __copy_constructor_2<__traits_2<Flag, Flag>, UnionFlag>>;

pub type AssignmentU32GenericKind =
    __assignment<__traits_2<GenericKind, u32>, __copy_constructor_2<__traits_2<GenericKind, u32>, UnionGenericKind>>;

#[cfg(feature = "testing")]
pub type AssignmentPrintSymbol = __assignment<
    __traits_2<WasmValue, PrintSymbol>,
    __copy_constructor_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
>;

pub type AssignmentMessageTemplate = __assignment<
    __traits_2<WasmValue, MessageTemplate>,
    __copy_constructor_2<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>,
>;

#[cfg(feature = "unittests")]
pub type AssignmentStructType = __assignment<__traits_3<FunctionType, StructType, ArrayType>, CopyConstructorArrayType>;

#[cfg(feature = "unittests")]
pub type AssignmentRefType =
    __assignment<__traits_2<NumType, RefType>, __copy_constructor_2<__traits_2<NumType, RefType>, UnionNumType>>;

impl<_Traits: Copy, T: Copy> Destroy_4 for __assignment<_Traits, __copy_constructor<_Traits, T>>
where
    VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
    __base<T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __assignment::<_Traits, __copy_constructor<_Traits, T>>::destroy(self) }
}

impl<T: Copy, U: Copy, V: Copy> Destroy_4
    for __assignment<__traits_2<Ok<T>, Err<U>>, CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V>>
where
    VisitationBase: VisitAlt<
            __traits_2<Ok<T>, Err<U>>,
            V,
            DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
            Ptr<__dtor<__traits_2<Ok<T>, Err<U>>, V>>,
        >,
    __base<V>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        __assignment::<__traits_2<Ok<T>, Err<U>>, CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V>>::destroy(self)
    }
}

impl<T: Copy, U: Copy, V: Copy> __assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>> {
    #[inline]
    pub unsafe fn __emplace_0<_Args0: Copy>(&self, __args: Ptr<T>) -> Ptr<T>
    where
        V: NewWithIsolate<in_place_index_t<0>, T, _Args0>,
        AccessUnion: GetAltUnion<V, 0, T, Ptr<V>>,
    {
        self.__destroy();
        __construct_at_with_2_args_3::<_, _, _, _Args0>(self.__data.p(), IN_PLACE_INDEX_0, *__args);
        self.m().__index = 0;
        AccessBase::__get_alt_traits_0(self.p()).__value.p()
    }
}

impl<T: Copy, _Args0: Copy, U: Copy>
    __assignment<__traits_2<T, _Args0>, __copy_constructor_2<__traits_2<T, _Args0>, U>>
{
    #[inline]
    pub unsafe fn __emplace<V: Copy>(&self, __args: Ptr<_Args0>) -> Ptr<_Args0>
    where
        U: NewWithInPlaceIndexTAndArgs<1, _Args0, _Args0>,
        AccessUnion: GetAltUnion_2<U, 1, _Args0, Ptr<U>, V>,
    {
        self.__destroy();
        __construct_at_union::<_, _Args0, _, _>(self.__data.p(), IN_PLACE_INDEX_1, *__args);
        self.m().__index = 1;
        AccessBase::__get_alt_traits_1_2::<_, _, _, V>(self.p()).__value.p()
    }
}

impl<T: Copy, U: Copy, V: Copy, _Args0: Copy, W: Copy>
    __assignment<__traits<T, U, V, _Args0>, __copy_constructor<__traits<T, U, V, _Args0>, W>>
{
    #[inline]
    pub unsafe fn __emplace_3(&self, __args: Ptr<_Args0>) -> Ptr<_Args0>
    where
        VisitationBase: VisitAlt<
                __traits<T, U, V, _Args0>,
                W,
                DestroyClosure<__traits<T, U, V, _Args0>>,
                Ptr<__dtor<__traits<T, U, V, _Args0>, W>>,
            >,
        W: NewWithInPlaceIndexTAndArgs<3, Ptr<_Args0>, _Args0>,
        AccessUnion: GetAltUnion_4<W, _Args0, Ptr<W>, ()>,
    {
        self.__destroy();
        __construct_at_union::<_, _Args0, _, _>(self.__data.p(), IN_PLACE_INDEX_3, __args);
        self.m().__index = 3;
        AccessBase::__get_alt_traits_3::<_, _, _Args0, ()>(self.p()).__value.p()
    }
}

impl<_Traits: Copy, T: Copy, U: Copy> __assignment<_Traits, __copy_constructor<_Traits, UnionAvailable<T, 0, U>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __emplace_2_3<_Args0: Copy>(&self, __args: Ptr<_Args0>) -> Ptr<_Args0>
    where
        VisitationBase: VisitAlt<
                _Traits,
                UnionAvailable<T, 0, U>,
                DestroyClosure<_Traits>,
                Ptr<__dtor<_Traits, UnionAvailable<T, 0, U>>>,
            >,
        UnionAvailable<T, 0, U>: memory::ConstructInPlaceIndexT<2, _Args0, _Args0>,
        AccessUnion: GetAltUnion_2<T, 2, _Args0, Ptr<T>, ()>,
    {
        self.__destroy();
        __construct_at_with_2_args::<_, _, _, _Args0, _>(self.__data.p(), IN_PLACE_INDEX_2, __args);
        self.m().__index = 2;
        AccessBase::__get_alt_traits_2::<_, _, _Args0, Ptr<T>>(self.p()).__value.p()
    }

    #[inline]
    pub unsafe fn __emplace_0<_Args0: Copy>(&self, __args: Ptr<U>) -> Ptr<U>
    where
        VisitationBase: VisitAlt<
                _Traits,
                UnionAvailable<T, 0, U>,
                DestroyClosure<_Traits>,
                Ptr<__dtor<_Traits, UnionAvailable<T, 0, U>>>,
            >,
    {
        self.__destroy();
        __construct_at_with_2_args_3::<_, _, _, _Args0>(self.__data.p(), IN_PLACE_INDEX_0, *__args);
        self.m().__index = 0;
        AccessBase::__get_alt(self.p()).__value.p()
    }
}

#[cfg(feature = "unittests")]
impl __assignment<TraitsASTNode, CopyConstructorASTNode> {
    #[inline]
    pub unsafe fn __assign_alt_monostate<_Arg: Copy>(&self, __a: Ptr<__alt<0, monostate>>, __arg: Ptr<monostate>) {
        if self.index() != 0 {
            self.__emplace_0::<_Arg>(__arg);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy, W: Copy> __assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __generic_assign(
        &self,
        __that: Ptr<__move_assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>>,
    ) where
        VisitationBase: VisitAlt<__traits_3<T, U, V>, W, DestroyClosure<__traits_3<T, U, V>>, Ptr<__dtor<__traits_3<T, U, V>, W>>>
            + VisitAltAtGenericAssignClosure<
                T,
                U,
                V,
                W,
                GenericAssignClosure<
                    __traits_3<T, U, V>,
                    __move_assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>,
                    W,
                >,
                Ptr<Self>,
            >,
    {
        if self.valueless_by_exception() && __that.valueless_by_exception() {
            // do nothing.
        } else if __that.valueless_by_exception() {
            self.__destroy();
        } else {
            <VisitationBase as VisitAltAtGenericAssignClosure<
                T,
                U,
                V,
                W,
                GenericAssignClosure<
                    __traits_3<T, U, V>,
                    __move_assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>,
                    W,
                >,
                Ptr<Self>,
            >>::__visit_alt_at(
                __that.index(),
                Ptr::to(&mut GenericAssignClosure::<
                    __traits_3<T, U, V>,
                    __move_assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>,
                    W,
                > {
                    this_: self.p(),
                    _of: PhantomData,
                }),
                self.p(),
                __that,
            );
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericAssignClosure<_Traits, _That, T = UnionFunctionType> {
    pub this_: Ptr<__assignment<_Traits, __copy_constructor<_Traits, T>>>,
    pub _of: PhantomData<(_Traits, _That)>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, _That: Copy, W: Copy> GenericAssignClosure<__traits_3<T, U, V>, _That, W> {
    #[inline]
    pub unsafe fn call<const N: usize, X: Copy, Y: Copy>(
        &self,
        __this_alt: Ptr<__alt<N, X>>,
        __that_alt: Ptr<__alt<N, X>>,
    ) where
        __assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>: AssignAlt<N, X, X, Y>,
    {
        <__assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>> as AssignAlt<N, X, X, Y>>::__assign_alt(&self.this_, __this_alt, __that_alt.__value.p());
    }
}

impl<T: Copy, _Args0: Copy, U: Copy, V: Copy> EmplaceI8<T, 0, _Args0, ()>
    for __assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>
where
    V: NewWithIsolate<in_place_index_t<0>, T, _Args0>,
    AccessUnion: GetAltUnion<V, 0, T, Ptr<V>>,
{
    #[inline(always)]
    unsafe fn __emplace(&self, __args: Ptr<T>) -> Ptr<T> {
        __assignment::<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>::__emplace_0::<_Args0>(self, __args)
    }
}

impl<_Args0: Copy, T: Copy, U: Copy, V: Copy> EmplaceI8<_Args0, 1, _Args0, V>
    for __assignment<__traits_2<T, _Args0>, __copy_constructor_2<__traits_2<T, _Args0>, U>>
where
    U: NewWithInPlaceIndexTAndArgs<1, _Args0, _Args0>,
    AccessUnion: GetAltUnion_2<U, 1, _Args0, Ptr<U>, V>,
{
    #[inline(always)]
    unsafe fn __emplace(&self, __args: Ptr<_Args0>) -> Ptr<_Args0> {
        __assignment::<__traits_2<T, _Args0>, __copy_constructor_2<__traits_2<T, _Args0>, U>>::__emplace::<V>(
            self, __args,
        )
    }
}

impl<U: Copy, _Args0: Copy, _Traits: Copy, T: Copy, V: Copy> Emplace<U, 1, _Args0, V>
    for __assignment<_Traits, __copy_constructor<_Traits, T>>
where
    VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
    T: NewWithInPlaceIndexTAndArgs<1, Ptr<U>, _Args0>,
    AccessUnion: GetAltUnion_2<T, 1, U, Ptr<T>, V>,
{
    #[inline(always)]
    unsafe fn __emplace(&self, __args: Ptr<U>) -> Ptr<U> {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::__emplace::<_Args0, U, V>(self, __args)
    }
}

impl<_Args0: Copy, _Traits: Copy, T: Copy, U: Copy> Emplace<_Args0, 2, _Args0, U>
    for __assignment<_Traits, __copy_constructor<_Traits, T>>
where
    VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
    T: NewWithInPlaceIndexTAndArgs<2, Ptr<_Args0>, _Args0>,
    AccessUnion: GetAltUnion_3<T, 2, _Args0, Ptr<T>, U>,
{
    #[inline(always)]
    unsafe fn __emplace(&self, __args: Ptr<_Args0>) -> Ptr<_Args0> {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::__emplace_2_2::<_Args0, U>(self, __args)
    }
}

impl<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Emplace<_Args0, 3, _Args0, ()>
    for __assignment<__traits<T, U, V, _Args0>, __copy_constructor<__traits<T, U, V, _Args0>, W>>
where
    VisitationBase: VisitAlt<
            __traits<T, U, V, _Args0>,
            W,
            DestroyClosure<__traits<T, U, V, _Args0>>,
            Ptr<__dtor<__traits<T, U, V, _Args0>, W>>,
        >,
    W: NewWithInPlaceIndexTAndArgs<3, Ptr<_Args0>, _Args0>,
    AccessUnion: GetAltUnion_4<W, _Args0, Ptr<W>, ()>,
{
    #[inline(always)]
    unsafe fn __emplace(&self, __args: Ptr<_Args0>) -> Ptr<_Args0> {
        __assignment::<__traits<T, U, V, _Args0>, __copy_constructor<__traits<T, U, V, _Args0>, W>>::__emplace_3(
            self, __args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as Emplace<ElementOfImplCorpusType, 0, ElementOfImplCorpusType, ()>: __emplace(&self, __args: Ptr<ElementOfImplCorpusType>) -> Ptr<ElementOfImplCorpusType> = Self::__emplace);
#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as Emplace<ElementOfImplCorpusType, 1, ElementOfImplCorpusType, ()>: __emplace(&self, __args: Ptr<ElementOfImplCorpusType>) -> Ptr<ElementOfImplCorpusType> = Self::__emplace_element_of_impl_corpus_type);
#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as Emplace<tuple_13<ElementOfImplCorpusType, u8, bool>, 2, tuple_13<ElementOfImplCorpusType, u8, bool>, ()>: __emplace(&self, __args: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>) -> Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>> = Self::__emplace_element_of_impl_corpus_type_tuple);

impl<U: Copy, _Args0: Copy, _Traits: Copy, T: Copy> Emplace<U, 0, _Args0, ()>
    for __assignment<_Traits, __copy_constructor<_Traits, UnionAvailable<T, 0, U>>>
where
    VisitationBase: VisitAlt<
            _Traits,
            UnionAvailable<T, 0, U>,
            DestroyClosure<_Traits>,
            Ptr<__dtor<_Traits, UnionAvailable<T, 0, U>>>,
        >,
{
    #[inline(always)]
    unsafe fn __emplace(&self, __args: Ptr<U>) -> Ptr<U> {
        __assignment::<_Traits, __copy_constructor<_Traits, UnionAvailable<T, 0, U>>>::__emplace_0::<_Args0>(
            self, __args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AssignmentTuple as Emplace<TupleVariant, 0, TupleVariant, ()>: __emplace(&self, __args: Ptr<TupleVariant>) -> Ptr<TupleVariant> = Self::__emplace_tuple);

pub trait EmplaceI8<T, const IP: usize, _Args0, U>: Sized {
    unsafe fn __emplace(&self, __args: Ptr<T>) -> Ptr<T>;
}

pub trait Emplace<T, const IP: usize, _Args0, U>: Sized {
    unsafe fn __emplace(&self, __args: Ptr<T>) -> Ptr<T>;
}

#[cfg(feature = "fuzzers")]
rt::forward!(AssignmentString as AssignAlt<0, i32, i32, Ptr<i32>>: __assign_alt(&self, __a: Ptr<__alt<0, i32>>, __arg: Ptr<i32>) = Self::__assign_alt::<0, i32, Ptr<i32>, ()>);
#[cfg(feature = "unittests")]
rt::forward!(AssignmentStructType as AssignAlt<2, ArrayType, ArrayType, ArrayType>: __assign_alt(&self, __a: Ptr<__alt<2, ArrayType>>, __arg: Ptr<ArrayType>) = Self::__assign_alt::<2, ArrayType, ArrayType, Ptr<UnionAvailable_3<2, ArrayType, 3>>>);
#[cfg(feature = "fuzzers")]
rt::forward!(AssignmentString as AssignAlt<1, string, i8, Ptr<i8>>: __assign_alt(&self, __a: Ptr<__alt<1, string>>, __arg: Ptr<i8>) = Self::__assign_alt_string);

#[cfg(feature = "unittests")]
impl<_Arg: Copy> AssignAlt<0, monostate, monostate, _Arg> for __assignment<TraitsASTNode, CopyConstructorASTNode> {
    #[inline(always)]
    unsafe fn __assign_alt(&self, __a: Ptr<__alt<0, monostate>>, __arg: Ptr<monostate>) {
        __assignment::<TraitsASTNode, CopyConstructorASTNode>::__assign_alt_monostate::<_Arg>(self, __a, __arg)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsASTNode, CopyConstructorASTNode> as AssignAlt<1, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>: __assign_alt(&self, __a: Ptr<AltRegexpDFAEdge>, __arg: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>) = Self::__assign_alt_regexp_dfa_edge);
#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsASTNode, CopyConstructorASTNode> as AssignAlt<1, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>: __assign_alt(&self, __a: Ptr<AltRegexpDFAEdge>, __arg: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>) = Self::__assign_alt_regexp_dfa_edge_move);
#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsASTNode, CopyConstructorASTNode> as AssignAlt<2, vector<ASTNode, allocator<ASTNode>>, vector<ASTNode, allocator<ASTNode>>, Ptr<vector<ASTNode, allocator<ASTNode>>>>: __assign_alt(&self, __a: Ptr<AltASTNode>, __arg: Ptr<vector<ASTNode, allocator<ASTNode>>>) = Self::__assign_alt_ast_node);
#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsASTNode, CopyConstructorASTNode> as AssignAlt<2, vector<ASTNode, allocator<ASTNode>>, vector<ASTNode, allocator<ASTNode>>, vector<ASTNode, allocator<ASTNode>>>: __assign_alt(&self, __a: Ptr<AltASTNode>, __arg: Ptr<vector<ASTNode, allocator<ASTNode>>>) = Self::__assign_alt_ast_node_move);
#[cfg(feature = "unittests")]
rt::forward!(AssignmentStructType as AssignAlt<0, FunctionType, FunctionType, FunctionType>: __assign_alt(&self, __a: Ptr<__alt<0, FunctionType>>, __arg: Ptr<FunctionType>) = Self::__assign_alt_function_type);
#[cfg(feature = "unittests")]
rt::forward!(AssignmentStructType as AssignAlt<1, StructType, StructType, StructType>: __assign_alt(&self, __a: Ptr<__alt<1, StructType>>, __arg: Ptr<StructType>) = Self::__assign_alt_struct_type);

pub trait VisitAltAtGenericAssignClosure<T, U, V, W, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: Ptr<_Visitor>,
        __vs: _Vs0,
        __vs_2: Ptr<__move_assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>>,
    );
}

pub trait AssignAlt<const IP: usize, _Tp, T, _Arg>: Sized {
    unsafe fn __assign_alt(&self, __a: Ptr<__alt<IP, _Tp>>, __arg: Ptr<T>);
}

#[cfg(feature = "unittests")]
pub type GenericAssignClosureFunctionType =
    GenericAssignClosure<__traits_3<FunctionType, StructType, ArrayType>, MoveAssignmentArrayType>;

#[cfg(feature = "unittests")]
pub type GenericAssignClosureMonostateMoveAssignment = GenericAssignClosure<
    TraitsASTNode,
    __move_assignment<TraitsASTNode, CopyConstructorASTNode>,
    UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
>;

#[cfg(feature = "unittests")]
pub type GenericAssignClosureMonostateCopyAssignment = GenericAssignClosure<
    TraitsASTNode,
    Ptr<__copy_assignment<TraitsASTNode, CopyConstructorASTNode>>,
    UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_2<_Traits, T> {
    pub base: __assignment<_Traits, __copy_constructor_2<_Traits, T>>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __move_assignment_2<_Traits, T>, base: __assignment<_Traits, __copy_constructor_2<_Traits, T>>);

impl<_Traits: Copy, T: Copy> __move_assignment_2<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
    {
        Self { base: __assignment::with_::<_, _, V>(p1, p2), _of: PhantomData }
    }
}

pub type MoveAssignmentBinaryOperationHint = __move_assignment_2<
    __traits_3<monostate, CompareOperationHint, BinaryOperationHint>,
    UnionMonostateTriviallyAvailable,
>;

pub type MoveAssignmentBool = __move_assignment_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

impl<T: Copy, U: Copy>
    __move_assignment_2<__traits_2<T, U>, UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, U, 2>, 0, T>>
{
    #[inline]
    pub unsafe fn new_move(p1: in_place_index_t<1>, p2: Ptr<U>) -> Self {
        Self { base: __assignment::with__move(p1, p2), _of: PhantomData }
    }
}

pub type MoveAssignmentF64 = __move_assignment_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type MoveAssignmentIsize = __move_assignment_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type MoveAssignmentI8I8 = __move_assignment_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type MoveAssignmentTimeZone = __move_assignment_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __move_assignment_2<_Traits, UnionTriviallyAvailable_2<T, 0, U>> {
    #[inline]
    pub unsafe fn new_move_2(p1: in_place_index_t<0>, p2: Ptr<U>) -> Self {
        Self { base: __assignment::with__move_2(p1, p2), _of: PhantomData }
    }
}

pub type MoveAssignmentWasmModuleObject =
    __move_assignment_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type MoveAssignmentStatsCounterUpdate = __move_assignment_2<
    __traits_3<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable_2<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

impl MoveAssignmentStatsCounterUpdate {
    #[inline]
    pub unsafe fn new_trivially_available(p1: in_place_index_t<1>, p2: Ptr<TimedHistogramUpdate>) -> Self {
        Self { base: AssignmentTimedHistogramUpdate::with_histogram_update(p1, p2), _of: PhantomData }
    }
}

pub type MoveAssignmentChangeOpAssumption = __move_assignment_2<
    __traits_3<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, Ptr<ChangeOpAssumption>>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type MoveAssignmentChangeOpKind = __move_assignment_2<
    __traits_3<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, Ptr<ChangeOpKind>>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type MoveAssignmentRegisterRepresentation = __move_assignment_2<
    __traits_3<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, Ptr<RegisterRepresentation>>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type MoveAssignmentWordBinopOpKind = __move_assignment_2<
    __traits_3<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, Ptr<WordBinopOpKind>>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type MoveAssignmentWordRepresentation = __move_assignment_2<
    __traits_3<OptionMatchWildcard<WordRepresentation>, WordRepresentation, Ptr<WordRepresentation>>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type MoveAssignmentOpIndexF32 =
    __move_assignment_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type MoveAssignmentOpIndex =
    __move_assignment_2<__traits_3<ValueMatchWildcardWord, OpIndex, Ptr<OpIndex>>, UnionValueMatchWildcard>;

pub type MoveAssignmentOpIndexU32 =
    __move_assignment_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type MoveAssignmentOpIndexUsize =
    __move_assignment_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

impl<T: Copy> __move_assignment_2<__traits_2<WasmValue, T>, UnionTriviallyAvailable<0, WasmValue, T, 1, 2>> {
    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, p2: Ptr<WasmValue>) -> Self {
        Self { base: __assignment::with__2(p1, p2), _of: PhantomData }
    }
}

pub trait Destroy_4: Sized {
    unsafe fn destroy(&self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment<_Traits, T> {
    pub base: __assignment<_Traits, T>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __move_assignment<_Traits, T>, base: __assignment<_Traits, T>);

#[cfg(feature = "unittests")]
pub type MoveAssignmentCopyableAny =
    __move_assignment<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyConstructorCopyableAny>;

impl<_Traits: Copy, T: Copy> __move_assignment<_Traits, T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: NewInPlaceIndexTI8<N, U, V>,
    {
        Self { base: __assignment::<_Traits, T>::with_::<N, U, V>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __assignment<_Traits, T>: Destroy_4,
    {
        <__assignment<_Traits, T> as Destroy_4>::destroy(self);
    }
}

impl<_Traits: Copy, T: Copy> __move_assignment<_Traits, __copy_constructor<_Traits, T>> {
    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(&self, p1: in_place_index_t<N>, p2: Ptr<U>)
    where
        __base<T>: ConstructInPlaceIndexT<N, U>,
    {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::construct::<N, U>(self, p1, p2);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        T: NewWithZone<in_place_index_t<0>, false, (), (), (), false>,
    {
        Self { base: __assignment::<_Traits, __copy_constructor<_Traits, T>>::new(p1), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAt<
                _Traits,
                __move_constructor<_Traits, T>,
                T,
                __move_constructor<_Traits, T>,
                GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>,
            >,
    {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAtCopyableAny<_Traits, T, GenericConstructClosure<_Traits, Ptr<__copy_constructor<_Traits, T>>, T>>,
    {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_copy(self, other.cast());
    }
}

#[cfg(feature = "unittests")]
pub type MoveAssignmentI8TupleU8 =
    __move_assignment<TraitsI8U8, __copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentI8TupleU16 =
    __move_assignment<TraitsI8U16, __copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>;

pub type MoveAssignmentRegister =
    __move_assignment<__traits_2<i32, pair<Register, ValueKind>>, CopyConstructorRegister>;

pub type MoveAssignmentI8I32 =
    __move_assignment<__traits_2<i32, string>, __copy_constructor<__traits_2<i32, string>, UnionI32Available>>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentElementOfImplCorpusType = __move_assignment<
    __traits_2<tuple_1_3, tuple::TupleElementOfImplCorpusTypeVariant>,
    __copy_constructor_2<
        __traits_2<tuple_1_3, tuple::TupleElementOfImplCorpusTypeVariant>,
        UnionElementOfImplCorpusTypeTuple0,
    >,
>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentVariant = __move_assignment<
    __traits_2<TupleVariant, TupleVariant>,
    __copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>,
>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentElementOfImplCorpusTypeTuple = __move_assignment<
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_3>>,
    CopyConstructorElementOfImplCorpusTypeVariant,
>;

pub type MoveAssignmentString =
    __move_assignment<__traits_2<Ok<string>, Err<TemporalError>>, CopyConstructorStringBasicString>;

pub type MoveAssignmentOwnedRelativeTo =
    __move_assignment<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>, CopyConstructorOwnedRelativeTo>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentArrayType =
    __move_assignment<__traits_3<FunctionType, StructType, ArrayType>, CopyConstructorArrayType>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __move_assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(&self, __that: Ptr<Self>) -> Ptr<Self>
    where
        VisitationBase: VisitAlt<__traits_3<T, U, V>, W, DestroyClosure<__traits_3<T, U, V>>, Ptr<__dtor<__traits_3<T, U, V>, W>>>
            + VisitAltAtGenericAssignClosure<
                T,
                U,
                V,
                W,
                GenericAssignClosure<__traits_3<T, U, V>, Self, W>,
                Ptr<__assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>>,
            >,
    {
        self.__generic_assign(__that);
        self.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_2<_Traits, T> {
    pub base: __move_assignment_2<_Traits, T>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __copy_assignment_2<_Traits, T>, base: __move_assignment_2<_Traits, T>);

impl<_Traits: Copy, T: Copy> __copy_assignment_2<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
    {
        Self { base: __move_assignment_2::<_Traits, T>::new::<N, U, V>(p1, p2), _of: PhantomData }
    }
}

pub type CopyAssignmentBinaryOperationHint = __copy_assignment_2<
    __traits_3<monostate, CompareOperationHint, BinaryOperationHint>,
    UnionMonostateTriviallyAvailable,
>;

pub type CopyAssignmentBool = __copy_assignment_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

impl<T: Copy, U: Copy>
    __copy_assignment_2<__traits_2<T, U>, UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, U, 2>, 0, T>>
{
    #[inline]
    pub unsafe fn new_move(p1: in_place_index_t<1>, p2: Ptr<U>) -> Self {
        Self { base: __move_assignment_2::new_move(p1, p2), _of: PhantomData }
    }
}

pub type CopyAssignmentF64 = __copy_assignment_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type CopyAssignmentIsize = __copy_assignment_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type CopyAssignmentI8I8 = __copy_assignment_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type CopyAssignmentTimeZone = __copy_assignment_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __copy_assignment_2<_Traits, UnionTriviallyAvailable_2<T, 0, U>> {
    #[inline]
    pub unsafe fn new_move_2(p1: in_place_index_t<0>, p2: Ptr<U>) -> Self {
        Self { base: __move_assignment_2::new_move_2(p1, p2), _of: PhantomData }
    }
}

pub type CopyAssignmentWasmModuleObject =
    __copy_assignment_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type CopyAssignmentStatsCounterUpdate = __copy_assignment_2<
    __traits_3<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable_2<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

impl CopyAssignmentStatsCounterUpdate {
    #[inline]
    pub unsafe fn new_trivially_available(p1: in_place_index_t<1>, p2: Ptr<TimedHistogramUpdate>) -> Self {
        Self { base: MoveAssignmentStatsCounterUpdate::new_trivially_available(p1, p2), _of: PhantomData }
    }
}

pub type CopyAssignmentChangeOpAssumption = __copy_assignment_2<
    __traits_3<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, Ptr<ChangeOpAssumption>>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type CopyAssignmentChangeOpKind = __copy_assignment_2<
    __traits_3<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, Ptr<ChangeOpKind>>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type CopyAssignmentRegisterRepresentation = __copy_assignment_2<
    __traits_3<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, Ptr<RegisterRepresentation>>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type CopyAssignmentWordBinopOpKind = __copy_assignment_2<
    __traits_3<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, Ptr<WordBinopOpKind>>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type CopyAssignmentWordRepresentation = __copy_assignment_2<
    __traits_3<OptionMatchWildcard<WordRepresentation>, WordRepresentation, Ptr<WordRepresentation>>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type CopyAssignmentOpIndexF32 =
    __copy_assignment_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type CopyAssignmentOpIndex =
    __copy_assignment_2<__traits_3<ValueMatchWildcardWord, OpIndex, Ptr<OpIndex>>, UnionValueMatchWildcard>;

pub type CopyAssignmentOpIndexU32 =
    __copy_assignment_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type CopyAssignmentOpIndexUsize =
    __copy_assignment_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

impl<T: Copy> __copy_assignment_2<__traits_2<WasmValue, T>, UnionTriviallyAvailable<0, WasmValue, T, 1, 2>> {
    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, p2: Ptr<WasmValue>) -> Self {
        Self { base: __move_assignment_2::new_2(p1, p2), _of: PhantomData }
    }
}

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8_2<N, U, V>
    for __copy_assignment_2<_Traits, T>
where
    __base<T>: NewInPlaceIndexTCopyableAny<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self { __copy_assignment_2::<_Traits, T>::new::<N, U, V>(p1, p2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment<_Traits, T> {
    pub base: __move_assignment<_Traits, T>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] __copy_assignment<_Traits, T>, base: __move_assignment<_Traits, T>);

#[cfg(feature = "unittests")]
pub type CopyAssignmentCopyableAny =
    __copy_assignment<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyConstructorCopyableAny>;

impl<_Traits: Copy, T: Copy> __copy_assignment<_Traits, T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: NewInPlaceIndexTI8<N, U, V>,
    {
        Self { base: __move_assignment::<_Traits, T>::with_::<N, U, V>(p1, p2), _of: PhantomData }
    }
}

impl<_Traits: Copy, T: Copy> __copy_assignment<_Traits, __copy_constructor<_Traits, T>> {
    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(&self, p1: in_place_index_t<N>, p2: Ptr<U>)
    where
        __base<T>: ConstructInPlaceIndexT<N, U>,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::construct::<N, U>(self, p1, p2);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        T: NewWithZone<in_place_index_t<0>, false, (), (), (), false>,
    {
        Self { base: __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::new(p1), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAt<
                _Traits,
                __move_constructor<_Traits, T>,
                T,
                __move_constructor<_Traits, T>,
                GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>,
            >,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>
            + VisitAltAtCopyableAny<_Traits, T, GenericConstructClosure<_Traits, Ptr<__copy_constructor<_Traits, T>>, T>>,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_copy(self, other.cast());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, Ptr<__dtor<_Traits, T>>>,
        __base<T>: Destroy,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::destroy(self);
    }
}

#[cfg(feature = "unittests")]
pub type CopyAssignmentI8TupleU8 =
    __copy_assignment<TraitsI8U8, __copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentI8TupleU16 =
    __copy_assignment<TraitsI8U16, __copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>;

pub type CopyAssignmentRegister =
    __copy_assignment<__traits_2<i32, pair<Register, ValueKind>>, CopyConstructorRegister>;

pub type CopyAssignmentI8I32 =
    __copy_assignment<__traits_2<i32, string>, __copy_constructor<__traits_2<i32, string>, UnionI32Available>>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentElementOfImplCorpusType = __copy_assignment<
    __traits_2<tuple_1_3, tuple::TupleElementOfImplCorpusTypeVariant>,
    __copy_constructor_2<
        __traits_2<tuple_1_3, tuple::TupleElementOfImplCorpusTypeVariant>,
        UnionElementOfImplCorpusTypeTuple0,
    >,
>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentVariant = __copy_assignment<
    __traits_2<TupleVariant, TupleVariant>,
    __copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>,
>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentElementOfImplCorpusTypeTuple = __copy_assignment<
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_3>>,
    CopyConstructorElementOfImplCorpusTypeVariant,
>;

pub type CopyAssignmentString =
    __copy_assignment<__traits_2<Ok<string>, Err<TemporalError>>, CopyConstructorStringBasicString>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentArrayType =
    __copy_assignment<__traits_3<FunctionType, StructType, ArrayType>, CopyConstructorArrayType>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8_2<N, U, V>
    for __copy_assignment<_Traits, T>
where
    T: NewInPlaceIndexTI8<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self { __copy_assignment::<_Traits, T>::with_::<N, U, V>(p1, p2) }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __copy_assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        VisitationBase: VisitAlt<__traits_3<T, U, V>, W, DestroyClosure<__traits_3<T, U, V>>, Ptr<__dtor<__traits_3<T, U, V>, W>>>
            + VisitAltAtGenericAssignClosure<
                T,
                U,
                V,
                W,
                GenericAssignClosure<
                    __traits_3<T, U, V>,
                    __move_assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>,
                    W,
                >,
                Ptr<__assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>>,
            >,
    {
        __move_assignment::<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, W>>::assign_move(
            self,
            other.cast(),
        );
        self.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyAssignmentOkTraits<_Traits, T> {
    pub base: __move_assignment<_Traits, CopyConstructorOkTraits<_Traits, T>>,
    pub _of: PhantomData<_Traits>,
}

rt::derives!([_Traits: Copy, T: Copy] CopyAssignmentOkTraits<_Traits, T>, base: __move_assignment<_Traits, CopyConstructorOkTraits<_Traits, T>>);

impl<T: Copy, U: Copy, V: Copy> CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V> {
    #[inline]
    pub unsafe fn new<const N: usize, W: Copy, X: Copy>(p1: in_place_index_t<N>, p2: W) -> Self
    where
        __base<V>: NewInPlaceIndexTCopyableAny<N, W, X>,
    {
        Self { base: __move_assignment::with_::<_, _, X>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<
                __traits_2<Ok<T>, Err<U>>,
                V,
                DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
                Ptr<__dtor<__traits_2<Ok<T>, Err<U>>, V>>,
            >,
        __base<V>: Destroy,
    {
        __move_assignment::<__traits_2<Ok<T>, Err<U>>, CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V>>::destroy(
            self,
        );
    }
}

pub type CopyAssignmentOwnedRelativeTo = CopyAssignmentOkTraits<
    __traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>,
    UnionAvailable_2<4, 0, Ok<OwnedRelativeTo>>,
>;

impl<const N: usize, W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> NewInPlaceIndexTI8_2<N, W, X>
    for CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>
where
    __base<V>: NewInPlaceIndexTCopyableAny<N, W, X>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: W) -> Self {
        CopyAssignmentOkTraits::<__traits_2<Ok<T>, Err<U>>, V>::new::<N, W, X>(p1, p2)
    }
}

pub trait NewInPlaceIndexTI8_2<const N: usize, T, U>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, p2: T) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl<T> {
    pub base: T,
}

rt::derives!([T: Copy] __impl<T>, base: T);

pub type ImplElementOfImplCorpusType = __impl<__copy_assignment_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

impl<T: Copy> __impl<T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: NewInPlaceIndexTI8_2<N, U, V>,
    {
        Self { base: <T as NewInPlaceIndexTI8_2<N, U, V>>::new(p1, p2) }
    }
}

impl<T: Copy, U: Copy> __impl<__copy_assignment<T, __copy_constructor<T, U>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
        __base<U>: Destroy,
    {
        __copy_assignment::<T, __copy_constructor<T, U>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct<const N: usize, V: Copy>(&self, p1: in_place_index_t<N>, p2: Ptr<V>)
    where
        __base<U>: ConstructInPlaceIndexT<N, V>,
    {
        __copy_assignment::<T, __copy_constructor<T, U>>::construct::<N, V>(self, p1, p2);
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        U: NewWithZone<in_place_index_t<0>, false, (), (), (), false>,
    {
        Self { base: __copy_assignment::<T, __copy_constructor<T, U>>::new(p1) }
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        U: New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>
            + VisitAltAtCopyableAny<T, U, GenericConstructClosure<T, Ptr<__copy_constructor<T, U>>, U>>,
    {
        __copy_assignment::<T, __copy_constructor<T, U>>::construct_copy(self, other.cast());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        U: New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>
            + VisitAltAt<
                T,
                __move_constructor<T, U>,
                U,
                __move_constructor<T, U>,
                GenericConstructClosure<T, __move_constructor<T, U>, U>,
            >,
    {
        __copy_assignment::<T, __copy_constructor<T, U>>::construct_move(self, other.cast());
    }
}

pub type ImplI32 =
    __impl<__copy_assignment_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

pub type ImplU32ElementOfImplCorpusType =
    __impl<__copy_assignment_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type ImplSignalT = __impl<__copy_assignment_2<__traits_2<ExitCodeT, SignalT>, UnionExitCodeT>>;

#[cfg(feature = "unittests")]
pub type ImplUsize = __impl<__copy_assignment<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>>;

#[cfg(feature = "unittests")]
pub type ImplTuple = __impl<
    __copy_assignment<
        TraitsElementOfImplCorpusTypeVariant,
        __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    >,
>;

impl<_Types0: Copy, _Types1: Copy>
    __impl<
        __copy_assignment_2<
            __traits_2<_Types0, _Types1>,
            UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, _Types1, 2>, 0, _Types0>,
        >,
    >
{
    #[inline]
    pub unsafe fn with__move(p1: in_place_index_t<1>, p2: Ptr<_Types1>) -> Self {
        Self { base: __copy_assignment_2::new_move(p1, p2) }
    }
}

impl<T: Copy, U: Copy, V: Copy> __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<
                __traits_2<Ok<T>, Err<U>>,
                V,
                DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
                Ptr<__dtor<__traits_2<Ok<T>, Err<U>>, V>>,
            >,
        __base<V>: Destroy,
    {
        CopyAssignmentOkTraits::<__traits_2<Ok<T>, Err<U>>, V>::destroy(self);
    }
}

impl<T: Copy, U: Copy, _Types0: Copy> __impl<__copy_assignment_2<T, UnionTriviallyAvailable_2<U, 0, _Types0>>> {
    #[inline]
    pub unsafe fn with__move_2(p1: in_place_index_t<0>, p2: Ptr<_Types0>) -> Self {
        Self { base: __copy_assignment_2::new_move_2(p1, p2) }
    }
}

impl __impl<CopyAssignmentStatsCounterUpdate> {
    #[inline]
    pub unsafe fn with_timed_histogram_update(p1: in_place_index_t<1>, p2: Ptr<TimedHistogramUpdate>) -> Self {
        Self { base: CopyAssignmentStatsCounterUpdate::new_trivially_available(p1, p2) }
    }
}

pub type ImplLargePageIterator =
    __impl<__copy_assignment_2<__traits_2<ConstPageIterator, ConstLargePageIterator>, UnionPageIterator>>;

pub type ImplAccountingAllocator =
    __impl<__copy_assignment_2<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>>;

pub type ImplFlag = __impl<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>>;

pub type ImplU32GenericKind = __impl<__copy_assignment_2<__traits_2<GenericKind, u32>, UnionGenericKind>>;

#[cfg(feature = "testing")]
pub type ImplPrintSymbol = __impl<__copy_assignment_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>;

impl<_Types1: Copy>
    __impl<__copy_assignment_2<__traits_2<WasmValue, _Types1>, UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>>>
{
    #[inline]
    pub unsafe fn with__2(p1: in_place_index_t<0>, p2: Ptr<WasmValue>) -> Self {
        Self { base: __copy_assignment_2::new_2(p1, p2) }
    }
}

pub type ImplMessageTemplate =
    __impl<__copy_assignment_2<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>>;

#[cfg(feature = "unittests")]
pub type ImplRefType = __impl<__copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>>;

#[cfg(not(feature = "libv8.so"))]
impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    __impl<
        __copy_assignment<
            __traits_3<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
        >,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        VisitationBase: VisitAlt<
                __traits_3<_Types0, _Types1, _Types2>,
                T,
                DestroyClosure<__traits_3<_Types0, _Types1, _Types2>>,
                Ptr<__dtor<__traits_3<_Types0, _Types1, _Types2>, T>>,
            > + VisitAltAtGenericAssignClosure<
                _Types0,
                _Types1,
                _Types2,
                T,
                GenericAssignClosure<
                    __traits_3<_Types0, _Types1, _Types2>,
                    __move_assignment<
                        __traits_3<_Types0, _Types1, _Types2>,
                        __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
                    >,
                    T,
                >,
                Ptr<
                    __assignment<
                        __traits_3<_Types0, _Types1, _Types2>,
                        __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
                    >,
                >,
            >,
    {
        __copy_assignment::<
            __traits_3<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
        >::assign_move(self, other.cast());
        self.p()
    }
}

impl __impl<CopyAssignmentI8I32> {
    #[inline]
    pub unsafe fn __assign<const IP: usize, T: Copy, U: Copy, V: Copy>(&self, __arg: Ptr<T>)
    where
        AssignmentString: AssignAlt<IP, U, T, Ptr<T>>,
        AccessBase: GetAlt<CopyAssignmentI8I32, IP, U, Ptr<Self>, V>,
    {
        <AssignmentString as AssignAlt<IP, U, T, Ptr<T>>>::__assign_alt(
            self,
            <AccessBase as GetAlt<CopyAssignmentI8I32, IP, U, Ptr<Self>, V>>::__get_alt(self.p()),
            __arg,
        );
    }
}

impl<_Types0: Copy, _Types1: Copy>
    __impl<__copy_assignment_2<__traits_2<_Types0, _Types1>, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>>
{
    #[inline]
    pub unsafe fn __assign<const IP: usize, _Arg: Copy, T: Copy>(&self, __arg: Ptr<T>)
    where
        __assignment<
            __traits_2<_Types0, _Types1>,
            __copy_constructor_2<__traits_2<_Types0, _Types1>, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
        >: EmplaceI8<T, IP, _Arg, ()>,
        AccessBase: GetAlt<
                __copy_assignment_2<__traits_2<_Types0, _Types1>, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
                IP,
                T,
                Ptr<Self>,
                (),
            >,
    {
        self.__assign_alt::<IP, T, _Arg>(
            <AccessBase as GetAlt<
                __copy_assignment_2<__traits_2<_Types0, _Types1>, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
                IP,
                T,
                Ptr<Self>,
                (),
            >>::__get_alt(self.p()),
            __arg,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_3<T, U> {
    pub __impl: __impl<__copy_assignment_2<T, U>>,
    pub _of: PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant<T, U> {
    pub __impl: __impl<__copy_assignment<T, U>>,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type VariantCopyableAny =
    variant<__traits<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyConstructorCopyableAny>;

#[cfg(feature = "unittests")]
pub type VariantI8TupleU8 = variant<TraitsI8U8, __copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>;

#[cfg(feature = "unittests")]
pub type VariantI8TupleU16 =
    variant<TraitsI8U16, __copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>;

pub type VariantRegister = variant<__traits_2<i32, pair<Register, ValueKind>>, CopyConstructorRegister>;

pub type VariantI8I32 =
    variant<__traits_2<i32, string>, __copy_constructor<__traits_2<i32, string>, UnionI32Available>>;

pub type VariantBinaryOperationHint =
    variant_3<__traits_3<monostate, CompareOperationHint, BinaryOperationHint>, UnionMonostateTriviallyAvailable>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_2<const N: usize, T> {
    pub _empty: [u8; N],
    pub __impl: __impl<T>,
}

#[cfg(feature = "unittests")]
pub type VariantElementOfImplCorpusType = variant_2<
    8,
    __copy_assignment<
        TraitsElementOfImplCorpusTypeVariant,
        __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VariantVariant = variant<
    __traits_2<TupleVariant, TupleVariant>,
    __copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>,
>;

pub type VariantBool = variant_3<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

pub type VariantF64 = variant_3<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type VariantIsize = variant_3<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type VariantI8I8 = variant_3<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type VariantString = variant<__traits_2<Ok<string>, Err<TemporalError>>, CopyConstructorStringBasicString>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOk<_Types0, _Types1, T = UnionAvailable_2<4, 0, _Types0, UnionAvailable_3<1, _Types1, 2>>> {
    pub __impl: __impl<CopyAssignmentOkTraits<__traits_2<_Types0, _Types1>, T>>,
    pub _of: PhantomData<(_Types0, _Types1)>,
}

pub type VariantDuration = VariantOk<Ok<unique_ptr<Duration, default_delete<Duration>>>, Err<TemporalError>>;

pub type VariantInstant = VariantOk<Ok<unique_ptr<Instant, default_delete<Instant>>>, Err<TemporalError>>;

pub type VariantParsedDate = VariantOk<Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>>, Err<TemporalError>>;

pub type VariantParsedDateTime =
    VariantOk<Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>, Err<TemporalError>>;

pub type VariantParsedZonedDateTime =
    VariantOk<Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>, Err<TemporalError>>;

pub type VariantPlainDate = VariantOk<Ok<unique_ptr<PlainDate, default_delete<PlainDate>>>, Err<TemporalError>>;

pub type VariantPlainDateTime =
    VariantOk<Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>, Err<TemporalError>>;

pub type VariantPlainMonthDay =
    VariantOk<Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>, Err<TemporalError>>;

pub type VariantPlainTime = VariantOk<Ok<unique_ptr<PlainTime, default_delete<PlainTime>>>, Err<TemporalError>>;

pub type VariantPlainYearMonth =
    VariantOk<Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>, Err<TemporalError>>;

pub type VariantProvider = VariantOk<Ok<unique_ptr<Provider, default_delete<Provider>>>, Err<monostate>, UnionProvider>;

pub type VariantZonedDateTime =
    VariantOk<Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>, Err<TemporalError>>;

pub type VariantTimeZone = variant_3<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

pub type VariantWasmModuleObject = variant_3<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type VariantStatsCounterUpdate = variant_3<
    __traits_3<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable_2<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

pub type VariantChangeOpAssumption = variant_3<
    __traits_3<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, Ptr<ChangeOpAssumption>>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type VariantChangeOpKind = variant_3<
    __traits_3<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, Ptr<ChangeOpKind>>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type VariantRegisterRepresentation = variant_3<
    __traits_3<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, Ptr<RegisterRepresentation>>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type VariantWordBinopOpKind = variant_3<
    __traits_3<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, Ptr<WordBinopOpKind>>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type VariantWordRepresentation = variant_3<
    __traits_3<OptionMatchWildcard<WordRepresentation>, WordRepresentation, Ptr<WordRepresentation>>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type VariantOpIndexF32 =
    variant_3<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type VariantOpIndex = variant_3<__traits_3<ValueMatchWildcardWord, OpIndex, Ptr<OpIndex>>, UnionValueMatchWildcard>;

pub type VariantOpIndexU32 =
    variant_3<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type VariantOpIndexUsize =
    variant_3<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

#[cfg(feature = "unittests")]
pub type VariantNumType = variant_2<4, __copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>>;

impl<T: Copy, U: Copy> variant<T, __copy_constructor<T, U>> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        U: NewWithZone<in_place_index_t<0>, false, (), (), (), false>,
    {
        Self {
            __impl: __impl::<__copy_assignment<T, __copy_constructor<T, U>>>::new(IN_PLACE_INDEX_0),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        U: New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>
            + VisitAltAtCopyableAny<T, U, GenericConstructClosure<T, Ptr<__copy_constructor<T, U>>, U>>,
    {
        self.__impl.construct_copy(other.__impl.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        U: New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>
            + VisitAltAt<
                T,
                __move_constructor<T, U>,
                U,
                __move_constructor<T, U>,
                GenericConstructClosure<T, __move_constructor<T, U>, U>,
            >,
    {
        self.__impl.construct_move(other.__impl.p());
    }

    #[inline]
    pub unsafe fn from_arg<V: Copy, W: Copy>(__arg: V) -> Self
    where
        U: NewWithInPlaceIndexTAndArgs<2, V, W>,
    {
        Self { __impl: __impl::with_::<_, _, W>(IN_PLACE_INDEX_2, __arg), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct<_Types1: Copy>(&self, p1: in_place_index_t<1>, __args: Ptr<_Types1>)
    where
        __base<U>: ConstructInPlaceIndexT<1, _Types1>,
    {
        self.__impl.construct::<1, _Types1>(IN_PLACE_INDEX_1, __args);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
        __base<U>: Destroy,
    {
        self.__impl.destroy();
    }

    #[inline]
    pub unsafe fn emplace_with_args_1<_Types1: Copy, V: Copy>(&self, __args: Ptr<_Types1>) -> Ptr<_Types1>
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
        Ptr<U>: ConstructAtCopyAssignable<in_place_index_t<1>, Ptr<_Types1>, _Types1, ()>,
        AccessUnion: GetAltUnion_2<U, 1, _Types1, Ptr<U>, V>,
    {
        self.__impl.__emplace_1::<_Types1, V>(__args)
    }

    #[inline]
    pub unsafe fn valueless_by_exception(&self) -> bool { self.__impl.valueless_by_exception() }

    #[inline]
    pub unsafe fn index(&self) -> usize { self.__impl.index() }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    variant_2<
        8,
        __copy_assignment<
            __traits_3<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        T: New,
        VisitationBase: VisitAlt<
                __traits_3<_Types0, _Types1, _Types2>,
                T,
                DestroyClosure<__traits_3<_Types0, _Types1, _Types2>>,
                Ptr<__dtor<__traits_3<_Types0, _Types1, _Types2>, T>>,
            > + VisitAltAt<
                __traits_3<_Types0, _Types1, _Types2>,
                __move_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
                T,
                __move_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
                GenericConstructClosure<
                    __traits_3<_Types0, _Types1, _Types2>,
                    __move_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
                    T,
                >,
            >,
    {
        self.__impl.construct_move(other.__impl.p());
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<2>, __args: Ptr<_Types2>) -> Self
    where
        T: NewWithInPlaceIndexTAndArgs<2, Ptr<_Types2>, _Types2>,
    {
        Self { _empty: [0; 8], __impl: __impl::with_::<_, _, _Types2>(IN_PLACE_INDEX_2, __args) }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<
                __traits_3<_Types0, _Types1, _Types2>,
                T,
                DestroyClosure<__traits_3<_Types0, _Types1, _Types2>>,
                Ptr<__dtor<__traits_3<_Types0, _Types1, _Types2>, T>>,
            >,
        __base<T>: Destroy,
    {
        self.__impl.destroy();
    }

    #[inline]
    pub unsafe fn valueless_by_exception(&self) -> bool { self.__impl.valueless_by_exception() }

    #[inline]
    pub unsafe fn index(&self) -> usize { self.__impl.index() }
}

impl<T: Copy, U: Copy> variant_3<T, U> {
    #[inline]
    pub unsafe fn from_0<_Types0: Copy, V: Copy>(__arg: _Types0) -> Self
    where
        U: NewWithIsolate<in_place_index_t<0>, _Types0, V>,
    {
        Self { __impl: __impl::with_::<_, _, V>(IN_PLACE_INDEX_0, __arg), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new<V: Copy, W: Copy>(__arg: V) -> Self
    where
        U: NewWithInPlaceIndexTAndArgs<1, V, W>,
    {
        Self { __impl: __impl::with_::<_, _, W>(IN_PLACE_INDEX_1, __arg), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_2<V: Copy, W: Copy>(__arg: V) -> Self
    where
        U: NewWithInPlaceIndexTAndArgs<2, V, W>,
    {
        Self { __impl: __impl::with_::<_, _, W>(IN_PLACE_INDEX_2, __arg), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.__impl.valueless_by_exception_2() }

    #[inline]
    pub unsafe fn valueless_by_exception_2(&self) -> bool { self.__impl.valueless_by_exception() }

    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl.index_2() }

    #[inline]
    pub unsafe fn index_2(&self) -> usize { self.__impl.index() }
}

impl<T: Copy, U: Copy> variant<T, U> {
    #[inline]
    pub unsafe fn from_arg_0<V: Copy, W: Copy>(__arg: V) -> Self
    where
        U: NewInPlaceIndexTI8<0, V, W>,
    {
        Self { __impl: __impl::with_::<_, _, W>(IN_PLACE_INDEX_0, __arg), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_arg_1<V: Copy, W: Copy>(__arg: V) -> Self
    where
        U: NewInPlaceIndexTI8<1, V, W>,
    {
        Self { __impl: __impl::with_::<_, _, W>(IN_PLACE_INDEX_1, __arg), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_index_t<_Types0: Copy, V: Copy>(p1: in_place_index_t<0>, __args: V) -> Self
    where
        U: NewInPlaceIndexTI8<0, V, _Types0>,
    {
        Self { __impl: __impl::with_::<_, _, _Types0>(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_index_t_1<_Types0: Copy, V: Copy>(p1: in_place_index_t<1>, __args: V) -> Self
    where
        U: NewInPlaceIndexTI8<1, V, _Types0>,
    {
        Self { __impl: __impl::with_::<_, _, _Types0>(IN_PLACE_INDEX_1, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_index_t_2<_Types2: Copy>(p1: in_place_index_t<2>, __args: Ptr<_Types2>) -> Self
    where
        U: NewInPlaceIndexTI8<2, Ptr<_Types2>, _Types2>,
    {
        Self { __impl: __impl::with_::<_, _, _Types2>(IN_PLACE_INDEX_2, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn emplace_with_args<V: Copy, const N: usize>(&self, __args: Ptr<V>) -> Ptr<V>
    where
        __assignment<T, U>: Emplace<V, N, V, ()>,
    {
        <__assignment<T, U> as Emplace<V, N, V, ()>>::__emplace(&self.__impl, __args)
    }
}

#[cfg(feature = "unittests")]
impl variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> {
    #[inline]
    pub unsafe fn from_arg_3<_Arg: Copy>(__arg: Ptr<string>) -> Self
    where
        UnionStringBasicString: NewInPlaceIndexT<Ptr<string>, _Arg>,
    {
        Self { __impl: ImplUsize::with_::<_, _, _Arg>(IN_PLACE_INDEX_3, __arg), _of: PhantomData }
    }
}

impl<T: Copy>
    variant_3<
        __traits_2<Ok<T>, Err<TemporalError>>,
        UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, Err<TemporalError>, 2>, 0, Ok<T>>,
    >
{
    #[inline]
    pub unsafe fn from_temporal_error(__arg: Ptr<Err<TemporalError>>) -> Self {
        Self { __impl: __impl::with__move(IN_PLACE_INDEX_1, __arg), _of: PhantomData }
    }
}

impl<T: Copy, U: Copy, V: Copy> VariantOk<Ok<T>, Err<U>, V> {
    #[inline]
    pub unsafe fn new<W: Copy>(__arg: W) -> Self
    where
        V: NewWithInPlaceIndexTAndArgs<1, W, Err<U>>,
    {
        Self { __impl: __impl::with_::<_, _, Err<U>>(IN_PLACE_INDEX_1, __arg), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_ok(__arg: Ptr<Ok<T>>) -> Self
    where
        V: NewWithIsolate<in_place_index_t<0>, Ptr<Ok<T>>, Ok<T>>,
    {
        Self { __impl: __impl::with_::<_, _, Ok<T>>(IN_PLACE_INDEX_0, __arg), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<
                __traits_2<Ok<T>, Err<U>>,
                V,
                DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
                Ptr<__dtor<__traits_2<Ok<T>, Err<U>>, V>>,
            >,
        __base<V>: Destroy,
    {
        self.__impl.destroy();
    }

    #[inline]
    pub unsafe fn valueless_by_exception(&self) -> bool { self.__impl.valueless_by_exception() }

    #[inline]
    pub unsafe fn index(&self) -> usize { self.__impl.index() }
}

impl<T: Copy, U: Copy, _Types0: Copy> variant_3<T, UnionTriviallyAvailable_2<U, 0, _Types0>> {
    #[inline]
    pub unsafe fn from_0_move(__arg: Ptr<_Types0>) -> Self {
        Self { __impl: __impl::with__move_2(IN_PLACE_INDEX_0, __arg), _of: PhantomData }
    }
}

impl VariantStatsCounterUpdate {
    #[inline]
    pub unsafe fn from_timed_histogram_update(__arg: Ptr<TimedHistogramUpdate>) -> Self {
        Self {
            __impl: __impl::<CopyAssignmentStatsCounterUpdate>::with_timed_histogram_update(IN_PLACE_INDEX_1, __arg),
            _of: PhantomData,
        }
    }
}

impl VariantOpIndexU32 {
    #[inline]
    pub unsafe fn from_u32(__arg: u32) -> Self {
        Self { __impl: __impl::with_::<_, _, Ptr<u32>>(IN_PLACE_INDEX_3, __arg), _of: PhantomData }
    }
}

impl<_Types1: Copy> variant_3<__traits_2<WasmValue, _Types1>, UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>> {
    #[inline]
    pub unsafe fn from_wasm_value(__arg: Ptr<WasmValue>) -> Self {
        Self { __impl: __impl::with__2(IN_PLACE_INDEX_0, __arg), _of: PhantomData }
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> variant_3<__traits_2<_Types0, _Types1>, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<0>, __args: _Types0) -> Self
    where
        T: NewWithIsolate<in_place_index_t<0>, _Types0, _Types0>,
    {
        Self { __impl: __impl::with_::<_, _, _Types0>(IN_PLACE_INDEX_0, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: _Types1) -> Self
    where
        T: NewWithInPlaceIndexTAndArgs<1, _Types1, _Types1>,
    {
        Self { __impl: __impl::with_::<_, _, _Types1>(IN_PLACE_INDEX_1, __args), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn emplace<const IP: usize, _Args0: Copy, U: Copy>(&self, __args: Ptr<_Args0>) -> Ptr<_Args0>
    where
        __assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>:
            EmplaceI8<_Args0, IP, _Args0, U>,
    {
        <__assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>> as EmplaceI8<_Args0, IP, _Args0, U>>::__emplace(&self.__impl, __args)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    variant<
        __traits<_Types0, _Types1, _Types2, _Types3>,
        __copy_constructor<__traits<_Types0, _Types1, _Types2, _Types3>, T>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_index_t_3(p1: in_place_index_t<3>, __args: Ptr<_Types3>) -> Self
    where
        T: NewWithInPlaceIndexTAndArgs<3, Ptr<_Types3>, _Types3>,
    {
        Self { __impl: __impl::with_::<_, _, _Types3>(IN_PLACE_INDEX_3, __args), _of: PhantomData }
    }
}

impl<T: Copy, U: Copy, _Types0: Copy> variant<T, __copy_constructor<T, UnionAvailable<U, 0, _Types0>>> {
    #[inline]
    pub unsafe fn construct_2<_Types2: Copy>(&self, p1: in_place_index_t<2>, __args: Ptr<_Types2>)
    where
        UnionAvailable<U, 0, _Types0>: memory::ConstructInPlaceIndexT<2, _Types2, _Types2>,
    {
        self.__impl.construct(IN_PLACE_INDEX_2, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_with_args_2<_Types2: Copy>(&self, __args: Ptr<_Types2>) -> Ptr<_Types2>
    where
        VisitationBase: VisitAlt<T, UnionAvailable<U, 0, _Types0>, DestroyClosure<T>, Ptr<__dtor<T, UnionAvailable<U, 0, _Types0>>>>,
        UnionAvailable<U, 0, _Types0>: memory::ConstructInPlaceIndexT<2, _Types2, _Types2>,
        AccessUnion: GetAltUnion_2<U, 2, _Types2, Ptr<U>, ()>,
    {
        self.__impl.__emplace_2_3::<_Types2>(__args)
    }
}

impl<const N: usize, T: Copy> variant_2<N, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<_Types0: Copy, U: Copy>(p1: in_place_index_t<0>, __args: U) -> Self
    where
        T: NewInPlaceIndexTI8_2<0, U, _Types0>,
    {
        Self { _empty: [0; N], __impl: __impl::<T>::with_::<0, U, _Types0>(IN_PLACE_INDEX_0, __args) }
    }
}

impl<T: Copy, U: Copy> variant_2<8, __copy_assignment<T, U>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_1<_Types1: Copy, V: Copy>(p1: in_place_index_t<1>, __args: V) -> Self
    where
        U: NewInPlaceIndexTI8<1, V, _Types1>,
    {
        Self { _empty: [0; 8], __impl: __impl::with_::<_, _, _Types1>(IN_PLACE_INDEX_1, __args) }
    }
}

impl VariantI8I32 {
    #[inline]
    pub unsafe fn assign_arg<_Tp: Copy, const IP: usize, T: Copy, U: Copy>(&self, __arg: Ptr<T>) -> Ptr<Self>
    where
        AssignmentString: AssignAlt<IP, _Tp, T, Ptr<T>>,
        AccessBase: GetAlt<CopyAssignmentI8I32, IP, _Tp, Ptr<__impl<CopyAssignmentI8I32>>, U>,
    {
        self.__impl.__assign::<IP, T, _Tp, U>(__arg);
        self.p()
    }
}

impl<_Types0: Copy, _Types1: Copy>
    variant_3<__traits_2<_Types0, _Types1>, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>
{
    #[inline]
    pub unsafe fn assign<_Arg: Copy, _Tp: Copy, const IP: usize>(&self, __arg: Ptr<_Tp>) -> Ptr<Self>
    where
        __assignment<
            __traits_2<_Types0, _Types1>,
            __copy_constructor_2<__traits_2<_Types0, _Types1>, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
        >: EmplaceI8<_Tp, IP, _Arg, ()>,
        AccessBase: GetAlt<
                __copy_assignment_2<__traits_2<_Types0, _Types1>, UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>>,
                IP,
                _Tp,
                Ptr<
                    __impl<
                        __copy_assignment_2<
                            __traits_2<_Types0, _Types1>,
                            UnionTriviallyAvailable<0, _Types0, _Types1, 1, 2>,
                        >,
                    >,
                >,
                (),
            >,
    {
        self.__impl.__assign::<IP, _Arg, _Tp>(__arg);
        self.p()
    }
}

impl VariantRegister {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl.base.base.base.base.base.base.base.base.valueless_by_exception_2()
    }

    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl.base.base.base.base.base.base.base.base.index_2() }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy>
    variant_2<8, __copy_assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>>
{
    #[inline]
    pub unsafe fn valueless_by_exception(&self) -> bool { self.__impl.valueless_by_exception() }

    #[inline]
    pub unsafe fn index(&self) -> usize { self.__impl.index() }
}

impl<T: Copy, U: Copy> rt::Destroy for variant<T, __copy_constructor<T, U>>
where
    VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
    __base<U>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut variant<T, __copy_constructor<T, U>>) {
        variant::<T, __copy_constructor<T, U>>::destroy(&*this)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> rt::Destroy
    for variant_2<
        8,
        __copy_assignment<
            __traits_3<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
        >,
    >
where
    VisitationBase: VisitAlt<
            __traits_3<_Types0, _Types1, _Types2>,
            T,
            DestroyClosure<__traits_3<_Types0, _Types1, _Types2>>,
            Ptr<__dtor<__traits_3<_Types0, _Types1, _Types2>, T>>,
        >,
    __base<T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut variant_2<
            8,
            __copy_assignment<
                __traits_3<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
            >,
        >,
    ) {
        variant_2::<
            8,
            __copy_assignment<
                __traits_3<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
            >,
        >::destroy(&*this)
    }
}

impl<V: Copy, W: Copy, T: Copy, T_2: Copy, U: Copy> NewWithArg<V, W, T, 1> for variant_3<T_2, U>
where
    U: NewWithInPlaceIndexTAndArgs<1, V, W>,
{
    #[inline(always)]
    unsafe fn new(__arg: V) -> Self { variant_3::<T_2, U>::new::<V, W>(__arg) }
}

impl<V: Copy, W: Copy, T: Copy, T_2: Copy, U: Copy> NewWithArg<V, W, T, 0> for variant<T_2, U>
where
    U: NewInPlaceIndexTI8<0, V, W>,
{
    #[inline(always)]
    unsafe fn new(__arg: V) -> Self { variant::<T_2, U>::from_arg_0::<V, W>(__arg) }
}

impl<V: Copy, W: Copy, T: Copy, T_2: Copy, U: Copy> NewWithArg<V, W, T, 1> for variant<T_2, U>
where
    U: NewInPlaceIndexTI8<1, V, W>,
{
    #[inline(always)]
    unsafe fn new(__arg: V) -> Self { variant::<T_2, U>::from_arg_1::<V, W>(__arg) }
}

impl<W: Copy, U: Copy, T: Copy, V: Copy> NewWithArg<W, Err<U>, Err<U>, 1> for VariantOk<Ok<T>, Err<U>, V>
where
    V: NewWithInPlaceIndexTAndArgs<1, W, Err<U>>,
{
    #[inline(always)]
    unsafe fn new(__arg: W) -> Self { VariantOk::<Ok<T>, Err<U>, V>::new::<W>(__arg) }
}

impl<T: Copy, U: Copy, V: Copy> NewWithArg<Ptr<Ok<T>>, Ok<T>, Ok<T>, 0> for VariantOk<Ok<T>, Err<U>, V>
where
    V: NewWithIsolate<in_place_index_t<0>, Ptr<Ok<T>>, Ok<T>>,
{
    #[inline(always)]
    unsafe fn new(__arg: Ptr<Ok<T>>) -> Self { VariantOk::<Ok<T>, Err<U>, V>::from_ok(__arg) }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> NewWithInPlaceIndexTAndArgsI8<0, _Types0, _Types0>
    for variant_3<__traits_2<_Types0, _Types1>, T>
where
    T: NewWithIsolate<in_place_index_t<0>, _Types0, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        variant_3::<__traits_2<_Types0, _Types1>, T>::new_in_place_index_t(p1, __args)
    }
}

impl<_Types1: Copy, _Types0: Copy, T: Copy> NewWithInPlaceIndexTAndArgsI8<1, _Types1, _Types1>
    for variant_3<__traits_2<_Types0, _Types1>, T>
where
    T: NewWithInPlaceIndexTAndArgs<1, _Types1, _Types1>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        variant_3::<__traits_2<_Types0, _Types1>, T>::new_in_place_index_t_1(p1, __args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> NewWithInPlaceIndexTAndArgsI8<0, T, U>
    for variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>
where
    Y: NewWithIsolate<in_place_index_t<0>, T, U>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self {
        variant::<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>::with_in_place_index_t::<U, T>(
            p1, __args,
        )
    }
}

rt::forward!(variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as NewWithInPlaceIndexTAndArgsI8<0, ElementOfImplCorpusType, ElementOfImplCorpusType>: new(p1: in_place_index_t<0>, __args: ElementOfImplCorpusType) -> Self = Self::with_in_place_index_t::<ElementOfImplCorpusType, ElementOfImplCorpusType>);

impl<V: Copy, _Types0: Copy, T: Copy, U: Copy> NewWithInPlaceIndexTAndArgsI8<1, V, _Types0> for variant<T, U>
where
    U: NewInPlaceIndexTI8<1, V, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: V) -> Self {
        variant::<T, U>::with_in_place_index_t_1::<_Types0, V>(p1, __args)
    }
}

impl<_Types2: Copy, T: Copy, U: Copy> NewWithInPlaceIndexTAndArgsI8<2, Ptr<_Types2>, _Types2> for variant<T, U>
where
    U: NewInPlaceIndexTI8<2, Ptr<_Types2>, _Types2>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: Ptr<_Types2>) -> Self {
        variant::<T, U>::with_in_place_index_t_2::<_Types2>(p1, __args)
    }
}

impl<_Types3: Copy, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    NewWithInPlaceIndexTAndArgsI8<3, Ptr<_Types3>, _Types3>
    for variant<
        __traits<_Types0, _Types1, _Types2, _Types3>,
        __copy_constructor<__traits<_Types0, _Types1, _Types2, _Types3>, T>,
    >
where
    T: NewWithInPlaceIndexTAndArgs<3, Ptr<_Types3>, _Types3>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: Ptr<_Types3>) -> Self {
        variant::<
            __traits<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<__traits<_Types0, _Types1, _Types2, _Types3>, T>,
        >::with_in_place_index_t_3(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsString, CopyConstructorStringTuple> as NewWithInPlaceIndexTAndArgsI8<0, Ptr<CopyableAny>, CopyableAny>: new(p1: in_place_index_t<0>, __args: Ptr<CopyableAny>) -> Self = Self::with_in_place_index_t_0);

impl<_Types1: Copy, T: Copy, U: Copy> ConstructInPlaceIndexTCopyableAny<1, _Types1>
    for variant<T, __copy_constructor<T, U>>
where
    __base<U>: ConstructInPlaceIndexT<1, _Types1>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_index_t<1>, __args: Ptr<_Types1>) {
        variant::<T, __copy_constructor<T, U>>::construct::<_Types1>(self, p1, __args)
    }
}

impl<_Types2: Copy, T: Copy, U: Copy, _Types0: Copy> ConstructInPlaceIndexTCopyableAny<2, _Types2>
    for variant<T, __copy_constructor<T, UnionAvailable<U, 0, _Types0>>>
where
    UnionAvailable<U, 0, _Types0>: memory::ConstructInPlaceIndexT<2, _Types2, _Types2>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_index_t<2>, __args: Ptr<_Types2>) {
        variant::<T, __copy_constructor<T, UnionAvailable<U, 0, _Types0>>>::construct_2::<_Types2>(self, p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantVariant as ConstructInPlaceIndexTCopyableAny<0, TupleVariant>: construct(&self, p1: in_place_index_t<0>, __args: Ptr<TupleVariant>) = Self::construct_0);
#[cfg(feature = "unittests")]
rt::forward!(variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> as NewWithInPlaceIndexTAndArgsI8<0, Ptr<TupleElementOfImplCorpusTypeVariant>, TupleElementOfImplCorpusTypeVariant>: new(p1: in_place_index_t<0>, __args: Ptr<TupleElementOfImplCorpusTypeVariant>) -> Self = Self::new_in_place_index_t_element_of_impl_corpus_type_tuple);

impl<V: Copy, _Types1: Copy, T: Copy, U: Copy> NewWithInPlaceIndexTAndArgsI8<1, V, _Types1>
    for variant_2<8, __copy_assignment<T, U>>
where
    U: NewInPlaceIndexTI8<1, V, _Types1>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: V) -> Self {
        variant_2::<8, __copy_assignment<T, U>>::new_in_place_index_t_1::<_Types1, V>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> one_of_impl::Emplace<CopyableAny, N> for VariantCopyableAny
where
    AssignmentCopyableAny: Emplace<CopyableAny, N, CopyableAny, ()>,
{
    #[inline(always)]
    unsafe fn emplace(&self, __args: Ptr<CopyableAny>) -> Ptr<CopyableAny> {
        VariantCopyableAny::emplace_with_args::<CopyableAny, N>(self, __args)
    }
}

impl<const N: usize, T: Copy, U: Copy> one_of_impl::Emplace<ElementOfImplCorpusType, N> for variant<T, U>
where
    __assignment<T, U>: Emplace<ElementOfImplCorpusType, N, ElementOfImplCorpusType, ()>,
{
    #[inline(always)]
    unsafe fn emplace(&self, __args: Ptr<ElementOfImplCorpusType>) -> Ptr<ElementOfImplCorpusType> {
        variant::<T, U>::emplace_with_args::<ElementOfImplCorpusType, N>(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as one_of_impl::Emplace<tuple_13<ElementOfImplCorpusType, u8, bool>, 2>: emplace(&self, __args: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>) -> Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>> = Self::emplace_with_args::<tuple_13<ElementOfImplCorpusType, u8, bool>, 2>);

#[cfg(feature = "unittests")]
impl<T: Copy> one_of_impl::Emplace<vector<T, allocator<T>>, 3>
    for variant<
        __traits<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
        >,
    >
where
    VisitationBase: VisitAlt<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            Ptr<
                __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn emplace(&self, __args: Ptr<vector<T, allocator<T>>>) -> Ptr<vector<T, allocator<T>>> {
        variant::<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >::emplace_with_args::<vector<T, allocator<T>>, 3>(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantVariant as one_of_impl::Emplace<TupleVariant, 0>: emplace(&self, __args: Ptr<TupleVariant>) -> Ptr<TupleVariant> = Self::emplace_with_args::<TupleVariant, 0>);
#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsString, CopyConstructorStringTuple> as one_of_impl::Emplace<TupleList<list<CopyableAny, allocator<CopyableAny>>>, 1>: emplace(&self, __args: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>) -> Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>> = Self::emplace_with_args_1::<TupleList<list<CopyableAny, allocator<CopyableAny>>>, Ptr<UnionCopyableAnyList>>);

#[cfg(feature = "unittests")]
impl<T: Copy> one_of_impl::Emplace<list<TupleI8Variant, allocator<TupleI8Variant>>, 1>
    for variant<
        __traits<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
        >,
    >
where
    VisitationBase: VisitAlt<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            Ptr<
                __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn emplace(
        &self,
        __args: Ptr<list<TupleI8Variant, allocator<TupleI8Variant>>>,
    ) -> Ptr<list<TupleI8Variant, allocator<TupleI8Variant>>> {
        variant::<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >::emplace_with_args_1::<
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            Ptr<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
        >(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantVariant as one_of_impl::Emplace<TupleVariant, 1>: emplace(&self, __args: Ptr<TupleVariant>) -> Ptr<TupleVariant> = Self::emplace_with_args_1::<TupleVariant, ()>);
#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsString, CopyConstructorStringTuple> as one_of_impl::Emplace<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, 2>: emplace(&self, __args: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>) -> Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>> = Self::emplace_with_args_2::<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>);

#[cfg(feature = "unittests")]
impl<T: Copy> one_of_impl::Emplace<list<TupleI8, allocator<TupleI8>>, 2>
    for variant<
        __traits<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
        >,
    >
where
    VisitationBase: VisitAlt<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            Ptr<
                __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn emplace(&self, __args: Ptr<list<TupleI8, allocator<TupleI8>>>) -> Ptr<list<TupleI8, allocator<TupleI8>>> {
        variant::<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >::emplace_with_args_2::<list<TupleI8, allocator<TupleI8>>>(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> as EmplaceElementOfImplCorpusType<TupleElementOfImplCorpusTypeVariant, 0>: emplace(&self, __args: Ptr<TupleElementOfImplCorpusTypeVariant>) -> Ptr<TupleElementOfImplCorpusTypeVariant> = Self::emplace_0);
#[cfg(feature = "unittests")]
rt::forward!(variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> as EmplaceElementOfImplCorpusType<TupleTuple<tuple_1_3>, 1>: emplace(&self, __args: Ptr<TupleTuple<tuple_1_3>>) -> Ptr<TupleTuple<tuple_1_3>> = Self::emplace_1);
#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> as serialization::Emplace<f64, 2>: emplace(&self) -> Ptr<f64> = Self::emplace_f64);
#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> as serialization::Emplace<string, 3>: emplace(&self) -> Ptr<string> = Self::emplace_string);
#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> as serialization::Emplace<usize, 1>: emplace(&self) -> Ptr<usize> = Self::emplace_usize);

impl<T: Copy, U: Copy> ValuelessByException_2 for variant<T, __copy_constructor<T, U>> {
    #[inline(always)]
    unsafe fn valueless_by_exception(&self) -> bool {
        variant::<T, __copy_constructor<T, U>>::valueless_by_exception(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as ValuelessByException_2: valueless_by_exception(&self) -> bool = Self::valueless_by_exception);

impl<_Types0: Copy, _Types1: Copy, T: Copy> ValuelessByException
    for variant_2<
        8,
        __copy_assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>,
    >
{
    #[inline(always)]
    unsafe fn valueless_by_exception(&self) -> bool {
        variant_2::<
            8,
            __copy_assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>,
        >::valueless_by_exception(self)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> ValuelessByException
    for variant_2<
        8,
        __copy_assignment<
            __traits_3<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
        >,
    >
{
    #[inline(always)]
    unsafe fn valueless_by_exception(&self) -> bool {
        variant_2::<
            8,
            __copy_assignment<
                __traits_3<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
            >,
        >::valueless_by_exception(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantNumType as ValuelessByException: valueless_by_exception(&self) -> bool = Self::valueless_by_exception);

impl<T: Copy, U: Copy> Index for variant<T, __copy_constructor<T, U>> {
    #[inline(always)]
    unsafe fn index(&self) -> usize { variant::<T, __copy_constructor<T, U>>::index(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as Index: index(&self) -> usize = Self::index);

#[cfg(feature = "unittests")]
impl<_Types0: Copy, _Types1: Copy, T: Copy> serialization_helpers::Index
    for variant_2<
        8,
        __copy_assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>,
    >
{
    #[inline(always)]
    unsafe fn index(&self) -> usize {
        variant_2::<
            8,
            __copy_assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>,
        >::index(self)
    }
}

#[cfg(feature = "unittests")]
impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> serialization_helpers::Index
    for variant_2<
        8,
        __copy_assignment<
            __traits_3<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
        >,
    >
{
    #[inline(always)]
    unsafe fn index(&self) -> usize {
        variant_2::<
            8,
            __copy_assignment<
                __traits_3<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits_3<_Types0, _Types1, _Types2>, T>,
            >,
        >::index(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantNumType as serialization_helpers::Index: index(&self) -> usize = Self::index);

#[inline]
pub unsafe fn __holds_alternative<const IP: usize, T: Copy, U: Copy>(__v: variant_3<T, U>) -> bool { __v.index() == IP }

#[inline]
pub unsafe fn __holds_alternative_2<const IP: usize, T: Copy, U: Copy>(__v: Ptr<variant<T, U>>) -> bool
where
    variant<T, U>: Index,
{
    <variant<T, U> as Index>::index(&__v) == IP
}

#[inline]
pub unsafe fn __holds_alternative_i32<const IP: usize>(__v: VariantRegister) -> bool { __v.index() == IP }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __holds_alternative_4<const IP: usize, const N: usize, T: Copy>(__v: Ptr<variant_2<N, T>>) -> bool
where
    variant_2<N, T>: serialization_helpers::Index,
{
    <variant_2<N, T> as serialization_helpers::Index>::index(&__v) == IP
}

#[inline]
pub unsafe fn __holds_alternative_3<const IP: usize, T: Copy, U: Copy>(__v: Ptr<variant_3<T, U>>) -> bool {
    __v.index_2() == IP
}

#[inline]
pub unsafe fn __holds_alternative_ok<const IP: usize, T: Copy, U: Copy, V: Copy>(
    __v: Ptr<VariantOk<Ok<T>, Err<U>, V>>,
) -> bool {
    __v.index() == IP
}

impl<T: Copy, U: Copy, const IP: usize> HoldsAlternative<IP> for variant_3<T, U> {
    #[inline(always)]
    unsafe fn __holds_alternative(__v: Self) -> bool { __holds_alternative::<IP, T, U>(__v) }
}

impl<T: Copy, U: Copy, const IP: usize> HoldsAlternative<IP> for Ptr<variant<T, U>>
where
    variant<T, U>: Index,
{
    #[inline(always)]
    unsafe fn __holds_alternative(__v: Self) -> bool { __holds_alternative_2::<IP, T, U>(__v) }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy, const IP: usize> HoldsAlternative<IP> for Ptr<variant_2<N, T>>
where
    variant_2<N, T>: serialization_helpers::Index,
{
    #[inline(always)]
    unsafe fn __holds_alternative(__v: Self) -> bool { __holds_alternative_4::<IP, N, T>(__v) }
}

impl<T: Copy, U: Copy, const IP: usize> HoldsAlternative<IP> for Ptr<variant_3<T, U>> {
    #[inline(always)]
    unsafe fn __holds_alternative(__v: Self) -> bool { __holds_alternative_3::<IP, T, U>(__v) }
}

pub trait HoldsAlternative<const IP: usize>: Sized {
    unsafe fn __holds_alternative(__v: Self) -> bool;
}

#[inline]
pub unsafe fn holds_alternative<T: Copy, const N: usize>(__v: T) -> bool
where
    T: HoldsAlternative<N>,
{
    <T as HoldsAlternative<N>>::__holds_alternative(__v)
}

#[inline]
pub unsafe fn holds_alternative_ok<T: Copy, U: Copy, V: Copy, const N: usize>(
    __v: Ptr<VariantOk<Ok<T>, Err<U>, V>>,
) -> bool {
    __holds_alternative_ok::<N, _, _, _>(__v)
}

impl<T: Copy, U: Copy, const N: usize> diplomat_runtime::HoldsAlternative<N>
    for Ptr<variant<T, __copy_constructor<T, U>>>
{
    #[inline(always)]
    unsafe fn holds_alternative(__v: Self) -> bool {
        holds_alternative::<Ptr<variant<T, __copy_constructor<T, U>>>, N>(__v)
    }
}

impl<T: Copy, U: Copy, const N: usize> diplomat_runtime::HoldsAlternative<N> for variant_3<T, U> {
    #[inline(always)]
    unsafe fn holds_alternative(__v: Self) -> bool { holds_alternative::<variant_3<T, U>, N>(__v) }
}

impl<T: Copy, U: Copy, V: Copy, const N: usize> diplomat_runtime::HoldsAlternative<N>
    for Ptr<variant_3<__traits_2<T, U>, V>>
{
    #[inline(always)]
    unsafe fn holds_alternative(__v: Self) -> bool { holds_alternative::<Ptr<variant_3<__traits_2<T, U>, V>>, N>(__v) }
}

impl<T: Copy, U: Copy, V: Copy, const N: usize> diplomat_runtime::HoldsAlternative<N>
    for Ptr<VariantOk<Ok<T>, Err<U>, V>>
{
    #[inline(always)]
    unsafe fn holds_alternative(__v: Self) -> bool { holds_alternative_ok::<T, U, V, N>(__v) }
}

pub trait GetAltVariant<T, const IP: usize, U, _Vp, V, W>: Sized {
    unsafe fn __get_alt(__v: Ptr<T>) -> Ptr<__alt<IP, U>>;
}

pub trait ValuelessByException_2: Sized {
    unsafe fn valueless_by_exception(&self) -> bool;
}

pub trait ValuelessByException: Sized {
    unsafe fn valueless_by_exception(&self) -> bool;
}

#[inline]
pub unsafe fn __generic_get_3<const IP: usize, T: Copy, U: Copy, V: Copy, W: Copy>(__v: Ptr<variant_3<T, U>>) -> Ptr<V>
where
    AccessBase: GetAlt<__copy_assignment_2<T, U>, IP, V, Ptr<__impl<__copy_assignment_2<T, U>>>, W>,
{
    if !__holds_alternative::<IP, _, _>(*__v) {
        if __v.valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".p());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".p());
    }
    __variant::__get_alt_3::<IP, _, _, V, Ptr<__impl<__copy_assignment_2<T, U>>>, W>(__v).__value.p()
}

#[inline]
pub unsafe fn __generic_get_2<const IP: usize, _Vp: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __v: Ptr<variant<T, U>>,
) -> Ptr<V>
where
    variant<T, U>: Index + ValuelessByException_2,
    __variant: GetAltVariant<variant<T, U>, IP, V, _Vp, W, ()>,
{
    if !__holds_alternative_2::<IP, _, _>(__v) {
        if <variant<T, U> as ValuelessByException_2>::valueless_by_exception(&__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".p());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".p());
    }
    <__variant as GetAltVariant<variant<T, U>, IP, V, _Vp, W, ()>>::__get_alt(__v).__value.p()
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __generic_get_4<const IP: usize, const N: usize, T: Copy, U: Copy>(__v: Ptr<variant_2<N, T>>) -> Ptr<U>
where
    variant_2<N, T>: serialization_helpers::Index + ValuelessByException,
    __variant: GetAltVariant<variant_2<N, T>, IP, U, Ptr<variant_2<N, T>>, (), ()>,
{
    if !__holds_alternative_4::<IP, _, _>(__v) {
        if <variant_2<N, T> as ValuelessByException>::valueless_by_exception(&__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".p());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".p());
    }
    <__variant as GetAltVariant<variant_2<N, T>, IP, U, Ptr<variant_2<N, T>>, (), ()>>::__get_alt(__v).__value.p()
}

#[inline]
pub unsafe fn __generic_get<const IP: usize, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __v: Ptr<variant_3<T, U>>,
) -> Ptr<V>
where
    AccessBase: GetAlt<__copy_assignment_2<T, U>, IP, V, W, X>,
{
    if !__holds_alternative_3::<IP, _, _>(__v) {
        if __v.valueless_by_exception_2() {
            __throw_bad_variant_access(c"std::get: variant is valueless".p());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".p());
    }
    __variant::__get_alt_3::<IP, _, _, V, W, X>(__v).__value.p()
}

#[inline]
pub unsafe fn __generic_get_ok_variant<const IP: usize, T: Copy, U: Copy, V: Copy, W: Copy>(
    __v: Ptr<VariantOk<Ok<T>, Err<U>, V>>,
) -> Ptr<W>
where
    AccessBase: GetAltDuration<T, U, V, IP, W, __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>>,
{
    if !__holds_alternative_ok::<IP, _, _, _>(__v) {
        if __v.valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".p());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".p());
    }
    __variant::__get_alt_ok_variant::<IP, _, _, _, W>(__v).__value.p()
}

#[inline]
pub unsafe fn __generic_get_i32(__v: Ptr<VariantRegister>) -> Ptr<pair<Register, ValueKind>> {
    if !__holds_alternative_i32::<1>(*__v) {
        if __v.valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".p());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".p());
    }
    __variant::__get_alt::<1, _, _, _, ()>(__v).__value.p()
}

impl<V: Copy, const IP: usize, T: Copy, U: Copy, W: Copy> GenericGet<V, IP, Ptr<variant_3<T, U>>, W>
    for Ptr<variant_3<T, U>>
where
    AccessBase: GetAlt<__copy_assignment_2<T, U>, IP, V, Ptr<__impl<__copy_assignment_2<T, U>>>, W>,
{
    #[inline(always)]
    unsafe fn __generic_get(__v: Self) -> Ptr<V> { __generic_get_3::<IP, T, U, V, W>(__v) }
}

impl<V: Copy, const IP: usize, _Vp: Copy, T: Copy, U: Copy, W: Copy> GenericGet<V, IP, _Vp, W> for Ptr<variant<T, U>>
where
    variant<T, U>: Index + ValuelessByException_2,
    __variant: GetAltVariant<variant<T, U>, IP, V, _Vp, W, ()>,
{
    #[inline(always)]
    unsafe fn __generic_get(__v: Self) -> Ptr<V> { __generic_get_2::<IP, _Vp, T, U, V, W>(__v) }
}

#[cfg(feature = "unittests")]
impl<U: Copy, const IP: usize, const N: usize, T: Copy> GenericGet<U, IP, Ptr<variant_2<N, T>>, ()>
    for Ptr<variant_2<N, T>>
where
    variant_2<N, T>: serialization_helpers::Index + ValuelessByException,
    __variant: GetAltVariant<variant_2<N, T>, IP, U, Self, (), ()>,
{
    #[inline(always)]
    unsafe fn __generic_get(__v: Self) -> Ptr<U> { __generic_get_4::<IP, N, T, U>(__v) }
}

impl<W: Copy, const IP: usize, T: Copy, U: Copy, V: Copy> GenericGet<W, IP, VariantOk<Ok<T>, Err<U>, V>, ()>
    for Ptr<VariantOk<Ok<T>, Err<U>, V>>
where
    AccessBase: GetAltDuration<T, U, V, IP, W, __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>>,
{
    #[inline(always)]
    unsafe fn __generic_get(__v: Self) -> Ptr<W> { __generic_get_ok_variant::<IP, T, U, V, W>(__v) }
}

pub trait GenericGet<T, const IP: usize, _Vp, U>: Sized {
    unsafe fn __generic_get(__v: Self) -> Ptr<T>;
}

#[inline]
pub unsafe fn get_mut<const IP: usize, T: Copy, U: Copy, V: Copy>(__v: Ptr<T>) -> Ptr<U>
where
    Ptr<T>: GenericGet<U, IP, Ptr<T>, V>,
{
    <Ptr<T> as GenericGet<U, IP, Ptr<T>, V>>::__generic_get(__v)
}

#[inline]
pub unsafe fn get_mut_wasm_value<const IP: usize, _Types1: Copy, T: Copy>(
    __v: Ptr<variant_3<__traits_2<WasmValue, _Types1>, UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>>>,
) -> Ptr<T>
where
    AccessBase: GetAlt<
            __copy_assignment_2<__traits_2<WasmValue, _Types1>, UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>>,
            IP,
            T,
            Ptr<
                __impl<
                    __copy_assignment_2<
                        __traits_2<WasmValue, _Types1>,
                        UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>,
                    >,
                >,
            >,
            (),
        >,
{
    __generic_get::<
        IP,
        _,
        _,
        T,
        Ptr<
            __impl<
                __copy_assignment_2<
                    __traits_2<WasmValue, _Types1>,
                    UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>,
                >,
            >,
        >,
        (),
    >(__v)
}

#[inline]
pub unsafe fn get_mut_i32(__v: Ptr<VariantRegister>) -> Ptr<pair<Register, ValueKind>> { __generic_get_i32(__v) }

#[inline]
pub unsafe fn get_ok_temporal_error<const IP: usize, T: Copy, U: Copy, V: Copy, W: Copy>(
    __v: Ptr<variant_3<__traits_2<Ok<T>, Err<TemporalError>>, U>>,
) -> Ptr<V>
where
    AccessBase: GetAlt<
            __copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>,
            IP,
            V,
            __impl<__copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>>,
            W,
        >,
{
    __generic_get::<IP, _, _, V, __impl<__copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>>, W>(__v)
}

#[inline]
pub unsafe fn get_ok<const IP: usize, T: Copy, U: Copy>(__v: Ptr<T>) -> Ptr<U>
where
    Ptr<T>: GenericGet<U, IP, T, ()>,
{
    <Ptr<T> as GenericGet<U, IP, T, ()>>::__generic_get(__v)
}

impl<V: Copy, const IP: usize, T: Copy, U: Copy, W: Copy> Get<V, IP, Ok<T>, Err<TemporalError>, W>
    for Ptr<variant_3<__traits_2<Ok<T>, Err<TemporalError>>, U>>
where
    AccessBase: GetAlt<
            __copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>,
            IP,
            V,
            __impl<__copy_assignment_2<__traits_2<Ok<T>, Err<TemporalError>>, U>>,
            W,
        >,
{
    #[inline(always)]
    unsafe fn get(__v: Self) -> Ptr<V> { get_ok_temporal_error::<IP, T, U, V, W>(__v) }
}

impl<T: Copy, const N: usize> Get<T, N, Ok<string>, Err<TemporalError>, ()> for Ptr<VariantString>
where
    __variant: GetAltVariant<VariantString, N, T, VariantString, (), ()>,
{
    #[inline(always)]
    unsafe fn get(__v: Self) -> Ptr<T> { get_ok::<N, VariantString, T>(__v) }
}

impl<T: Copy, const N: usize, U: Copy, V: Copy, W: Copy> Get<T, N, Ok<U>, Err<V>, ()>
    for Ptr<VariantOk<Ok<U>, Err<V>, W>>
where
    AccessBase: GetAltDuration<U, V, W, N, T, __impl<CopyAssignmentOkTraits<__traits_2<Ok<U>, Err<V>>, W>>>,
{
    #[inline(always)]
    unsafe fn get(__v: Self) -> Ptr<T> { get_ok::<N, VariantOk<Ok<U>, Err<V>, W>, T>(__v) }
}

#[inline]
pub unsafe fn get<const IP: usize, T: Copy, U: Copy, V: Copy>(__v: Ptr<T>) -> Ptr<U>
where
    Ptr<T>: GenericGet<U, IP, Ptr<T>, V>,
{
    <Ptr<T> as GenericGet<U, IP, Ptr<T>, V>>::__generic_get(__v)
}

#[inline]
pub unsafe fn get_2(__v: Ptr<VariantStatsCounterUpdate>) -> Ptr<StatsCounterUpdate> {
    __generic_get::<2, _, _, StatsCounterUpdate, _, _>(__v)
}

#[inline]
pub unsafe fn get_mut_2<_Tp: Copy, T: Copy, const N: usize, U: Copy>(__v: Ptr<T>) -> Ptr<_Tp>
where
    Ptr<T>: GenericGet<_Tp, N, Ptr<T>, U>,
{
    get_mut::<N, _, _Tp, U>(__v)
}

#[inline]
pub unsafe fn get_mut_i32_2(__v: Ptr<VariantRegister>) -> Ptr<pair<Register, ValueKind>> { get_mut_i32(__v) }

#[inline]
pub unsafe fn get_mut_wasm_value_2<_Tp: Copy, _Types1: Copy, const N: usize>(
    __v: Ptr<variant_3<__traits_2<WasmValue, _Types1>, UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>>>,
) -> Ptr<_Tp>
where
    AccessBase: GetAlt<
            __copy_assignment_2<__traits_2<WasmValue, _Types1>, UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>>,
            N,
            _Tp,
            Ptr<
                __impl<
                    __copy_assignment_2<
                        __traits_2<WasmValue, _Types1>,
                        UnionTriviallyAvailable<0, WasmValue, _Types1, 1, 2>,
                    >,
                >,
            >,
            (),
        >,
{
    get_mut_wasm_value::<N, _, _Tp>(__v)
}

pub trait Get<T, const IP: usize, _Types0, _Types1, U>: Sized {
    unsafe fn get(__v: Self) -> Ptr<T>;
}

#[inline]
pub unsafe fn get_ok_2<_Tp: Copy, T: Copy, const N: usize, U: Copy, V: Copy, W: Copy>(__v: Ptr<T>) -> Ptr<_Tp>
where
    Ptr<T>: Get<_Tp, N, Ok<U>, Err<V>, W>,
{
    <Ptr<T> as Get<_Tp, N, Ok<U>, Err<V>, W>>::get(__v)
}

#[inline]
pub unsafe fn get_3<_Tp: Copy, T: Copy, const N: usize, U: Copy>(__v: Ptr<T>) -> Ptr<_Tp>
where
    Ptr<T>: GenericGet<_Tp, N, Ptr<T>, U>,
{
    get::<N, _, _Tp, U>(__v)
}

#[inline]
pub unsafe fn get_stats_counter_update(__v: Ptr<VariantStatsCounterUpdate>) -> Ptr<StatsCounterUpdate> { get_2(__v) }

#[inline]
pub unsafe fn __generic_get_if<const IP: usize, _Vp: Copy, T: Copy, U: Copy, V: Copy>(__v: Ptr<_Vp>) -> Ptr<T>
where
    Ptr<_Vp>: HoldsAlternative<IP>,
    __variant: GetAltVariant<_Vp, IP, T, Ptr<_Vp>, U, V>,
{
    if !__v.is_null() && <Ptr<_Vp> as HoldsAlternative<IP>>::__holds_alternative(__v) {
        <__variant as GetAltVariant<_Vp, IP, T, Ptr<_Vp>, U, V>>::__get_alt(__v).__value.p()
    } else {
        Ptr::null()
    }
}

#[inline]
pub unsafe fn __generic_get_if_0(__v: Ptr<VariantRegister>) -> Ptr<i32> {
    if !__v.is_null() && __holds_alternative_i32::<0>(*__v) {
        __variant::__get_alt::<0, _, _, _, _>(__v).__value.p()
    } else {
        Ptr::null()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1(__v: Ptr<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>) -> Ptr<u32> {
    if !__v.is_null() && __holds_alternative::<1, _, _>(*__v) {
        __variant::__get_alt_3::<1, _, _, u32, _, ()>(__v).__value.p()
    } else {
        Ptr::null()
    }
}

#[inline]
pub unsafe fn get_if_mut_0(__v: Ptr<VariantRegister>) -> Ptr<i32> { __generic_get_if_0(__v) }

#[inline]
pub unsafe fn get_if_mut<_Types1: Copy, T: Copy, U: Copy>(__v: Ptr<T>) -> Ptr<_Types1>
where
    Ptr<T>: HoldsAlternative<1>,
    __variant: GetAltVariant<T, 1, _Types1, Ptr<T>, U, ()>,
{
    __generic_get_if::<1, _, _Types1, U, ()>(__v)
}

rt::forward!(Ptr<VariantRegister> as GetIf<i32, 0, i32, pair<Register, ValueKind>, ()>: get_if(__v: Self) -> Ptr<i32> = get_if_mut_0);

impl<_Types1: Copy, T: Copy, T_2: Copy, U: Copy> GetIf<_Types1, 1, T, _Types1, U> for Ptr<T_2>
where
    Self: HoldsAlternative<1>,
    __variant: GetAltVariant<T_2, 1, _Types1, Self, U, ()>,
{
    #[inline(always)]
    unsafe fn get_if(__v: Self) -> Ptr<_Types1> { get_if_mut::<_Types1, T_2, U>(__v) }
}

#[inline]
pub unsafe fn get_if<const IP: usize, T: Copy, U: Copy, V: Copy, W: Copy>(__v: Ptr<T>) -> Ptr<U>
where
    Ptr<T>: HoldsAlternative<IP>,
    __variant: GetAltVariant<T, IP, U, Ptr<T>, V, W>,
{
    __generic_get_if::<IP, _, U, V, W>(__v)
}

pub trait GetIf<T, const IP: usize, _Types0, _Types1, U>: Sized {
    unsafe fn get_if(__v: Self) -> Ptr<T>;
}

#[inline]
pub unsafe fn get_if_mut_2<_Tp: Copy, _Types0: Copy, _Types1: Copy, T: Copy, const N: usize, U: Copy>(
    __v: Ptr<T>,
) -> Ptr<_Tp>
where
    Ptr<T>: GetIf<_Tp, N, _Types0, _Types1, U>,
{
    <Ptr<T> as GetIf<_Tp, N, _Types0, _Types1, U>>::get_if(__v)
}

#[inline]
pub unsafe fn get_if_2<_Tp: Copy, T: Copy, const N: usize, U: Copy, V: Copy>(__v: Ptr<T>) -> Ptr<_Tp>
where
    Ptr<T>: HoldsAlternative<N>,
    __variant: GetAltVariant<T, N, _Tp, Ptr<T>, U, V>,
{
    get_if::<N, _, _Tp, U, V>(__v)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __convert_to_bool<_Operator> {
    pub _empty: u8,
    pub _of: PhantomData<_Operator>,
}

impl __convert_to_bool<EqualToVoid> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(self, __t1: T, __t2: T) -> bool
    where
        EqualToVoid: gtest_matchers::Call<T, T, Ptr<U>, Ptr<U>>,
    {
        <EqualToVoid as gtest_matchers::Call<T, T, Ptr<U>, Ptr<U>>>::call(&EqualToVoid { _empty: 0 }, __t1, __t2)
    }
}

impl __convert_to_bool<not_equal_to> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(self, __t1: T, __t2: T) -> bool
    where
        not_equal_to: Call<T, Ptr<U>>,
    {
        <not_equal_to as Call<T, Ptr<U>>>::call(&not_equal_to { _empty: 0 }, __t1, __t2)
    }
}

pub trait Call<T, _T1>: Sized {
    unsafe fn call(&self, __t: T, __u: T) -> bool;
}

impl<T: Copy, U: Copy> CallWithT1<T, Ptr<U>> for __convert_to_bool<EqualToVoid>
where
    EqualToVoid: gtest_matchers::Call<T, T, Ptr<U>, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn call(&self, __t1: T, __t2: T) -> bool {
        __convert_to_bool::<EqualToVoid>::call::<T, U>(*self, __t1, __t2)
    }
}

impl<T: Copy, U: Copy> CallWithT1<T, Ptr<U>> for __convert_to_bool<not_equal_to>
where
    not_equal_to: Call<T, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn call(&self, __t1: T, __t2: T) -> bool {
        __convert_to_bool::<not_equal_to>::call::<T, U>(*self, __t1, __t2)
    }
}

#[inline]
pub unsafe fn eq_variant(__lhs: Ptr<VariantBinaryOperationHint>, __rhs: Ptr<VariantBinaryOperationHint>) -> bool {
    if __lhs.index() != __rhs.index() {
        return false;
    }
    if __lhs.valueless_by_exception() {
        return true;
    }
    VisitationVariant::__visit_value_at(
        __lhs.index(),
        Ptr::to(&mut __convert_to_bool::<EqualToVoid> { _empty: 0, _of: PhantomData }),
        __lhs,
        __rhs,
    )
}

pub trait InvokeHashValueClosure<T, U, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T) -> U;
}

pub trait InvokePrintClosure<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1);
}

pub trait Invoke<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1);
}

#[inline]
pub unsafe fn visit_monostate<_Visitor: Copy, T: Copy>(
    __visitor: Ptr<_Visitor>,
    __vs: Ptr<VariantBinaryOperationHint>,
) -> T
where
    Ptr<_Visitor>: InvokeHashValueClosure<monostate, T, Ptr<monostate>>
        + InvokeHashValueClosure<CompareOperationHint, T, Ptr<CompareOperationHint>>
        + InvokeHashValueClosure<BinaryOperationHint, T, Ptr<BinaryOperationHint>>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
            <Ptr<_Visitor> as InvokeHashValueClosure<monostate, T, Ptr<monostate>>>::__invoke(
                __visitor,
                __variant::__get_alt_3::<0, _, _, monostate, _, _>(__vs).__value,
            )
        }
        1 => {
            // New line required
            <Ptr<_Visitor> as InvokeHashValueClosure<CompareOperationHint, T, Ptr<CompareOperationHint>>>::__invoke(
                __visitor,
                __variant::__get_alt_3::<1, _, _, CompareOperationHint, _, ()>(__vs).__value,
            )
        }
        2 => {
            // New line required
            <Ptr<_Visitor> as InvokeHashValueClosure<BinaryOperationHint, T, Ptr<BinaryOperationHint>>>::__invoke(
                __visitor,
                __variant::__get_alt_3::<2, _, _, BinaryOperationHint, _, _>(__vs).__value,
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p())
        }
    }
}

#[inline]
pub unsafe fn visit_print_embedded_hint_parameter_closure(
    __visitor: Ptr<PrintEmbeddedHintParameterClosure>,
    __vs: Ptr<VariantBinaryOperationHint>,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
            __invoke_print_embedded_hint_parameter_closure(
                __visitor,
                __variant::__get_alt_3::<0, _, _, monostate, _, _>(__vs).__value,
            );
        }
        1 => {
            // New line required
            type_traits::__invoke_print_embedded_hint_parameter_closure(
                __visitor,
                __variant::__get_alt_3::<1, _, _, CompareOperationHint, _, ()>(__vs).__value,
            );
        }
        2 => {
            // New line required
            type_traits::__invoke_print_embedded_hint_parameter_closure(
                __visitor,
                __variant::__get_alt_3::<2, _, _, BinaryOperationHint, _, _>(__vs).__value,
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p());
        }
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn visit_print_closure<_Visitor: Copy>(__visitor: Ptr<_Visitor>, __vs: Ptr<ValType>)
where
    Ptr<_Visitor>: InvokePrintClosure<NumType, Ptr<NumType>> + InvokePrintClosure<RefType, Ptr<RefType>>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
            <Ptr<_Visitor> as InvokePrintClosure<NumType, Ptr<NumType>>>::__invoke(
                __visitor,
                __variant::__get_alt_val_type::<0, NumType, ()>(__vs).__value.p(),
            );
        }
        1 => {
            // New line required
            <Ptr<_Visitor> as InvokePrintClosure<RefType, Ptr<RefType>>>::__invoke(
                __visitor,
                __variant::__get_alt_val_type::<1, RefType, Ptr<UnionTriviallyAvailable_3<1, RefType, 2>>>(__vs)
                    .__value
                    .p(),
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p());
        }
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn visit<_Visitor: Copy>(__visitor: Ptr<_Visitor>, __vs: Ptr<variant_2<8, CopyAssignmentArrayType>>)
where
    Ptr<_Visitor>: Invoke<FunctionType, Ptr<FunctionType>>
        + Invoke<StructType, Ptr<StructType>>
        + Invoke<ArrayType, Ptr<ArrayType>>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
            <Ptr<_Visitor> as Invoke<FunctionType, Ptr<FunctionType>>>::__invoke(
                __visitor,
                __variant::__get_alt_2::<0, _, _, FunctionType, _>(__vs).__value.p(),
            );
        }
        1 => {
            // New line required
            <Ptr<_Visitor> as Invoke<StructType, Ptr<StructType>>>::__invoke(
                __visitor,
                __variant::__get_alt_2::<1, _, _, StructType, ()>(__vs).__value.p(),
            );
        }
        2 => {
            // New line required
            <Ptr<_Visitor> as Invoke<ArrayType, Ptr<ArrayType>>>::__invoke(
                __visitor,
                __variant::__get_alt_2::<2, _, _, ArrayType, Ptr<UnionAvailable_3<2, ArrayType, 3>>>(__vs).__value.p(),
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p());
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<BinaryOutputVisitor> as Visit: visit(__visitor: Self, __vs: Ptr<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>>) = visit_binary_output_visitor);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<OutputVisitor> as Visit: visit(__visitor: Self, __vs: Ptr<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>>) = visit_output_visitor);

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/variant.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
