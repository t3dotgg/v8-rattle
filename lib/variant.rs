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
use crate::include::v8_maybe::{AssignMove, NewWithZone};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::algorithm::CallWithOps;
use crate::lib::functional::{EqualToVoid, not_equal_to};
use crate::lib::fwd::VARIANT_NPOS;
use crate::lib::list::list;
use crate::lib::memory::{
    ConstructAt, ConstructWithInPlaceIndexT, ConstructWithInPlaceIndexTList, NewWithArg, NewWithInPlaceIndexT,
    NewWithInPlaceIndexTAndArgs, NewWithIsolate, __construct_at_in_place_index_t_union,
    __construct_at_in_place_index_t_union_2, __construct_at_in_place_index_t_union_3, __construct_at_ptr_ptr_3,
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
use crate::lib::tuple::tuple_13;
use crate::lib::type_traits::{
    CallWithAlt, CallWithArgsAndArgs, __invoke, __invoke_13, __invoke_17, __invoke_destroy_closure_2,
};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t, pair};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::js_operator::PrintEmbeddedHintParameterClosure;
use crate::src::compiler::turboshaft::index::{Float32, OpIndex, V, Word, Word32, Word64};
use crate::src::compiler::turboshaft::operation_matcher::{OptionMatchWildcard, ValueMatchWildcard, ValueMatchWildcardWord};
use crate::src::compiler::turboshaft::operations::{ChangeOpAssumption, ChangeOpKind, WordBinopOpKind};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::copies::lib::type_traits::__invoke_print_embedded_hint_parameter_closure;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::heap::spaces::{LargePageIterator, PageIterator};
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
use rt::offset_of;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "unittests")]
use crate::lib::tuple::TupleI8Variant;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleVariant,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::utility::IN_PLACE_INDEX;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{
    TraitsF64, UnionCopyableAny0, UnionFunctionType, UnionMonostateAvailable, UnionUsize, __generic_get_if_num_type,
    visit_binary_output_visitor, visit_output_visitor,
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::EmplaceElementOfImplCorpusType;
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
use crate::lib::memory::NewWithInPlaceIndexTAndArgsI8;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{TupleList, TupleListList, TupleTuple, tuple_1_4};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::CallWith2Ops_2;
#[cfg(feature = "libv8.so")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::NewWithInPlaceIndexTAndArgsI8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct monostate {
    pub _empty: u8,
}

#[inline]
pub unsafe fn eq(p1: monostate, p2: monostate) -> bool { true }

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
        unsafe fn(*mut DestroyClosure<__traits<FunctionType, StructType, ArrayType>>, *mut __base<UnionFunctionType>),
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
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_4<_Types0, _Types1, _Types2, _Types3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2, _Types3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits<_Types0, _Types1, _Types2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type TraitsString = __traits<
    CopyableAny,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

pub type TraitsElementOfImplCorpusType =
    __traits<ElementOfImplCorpusType, ElementOfImplCorpusType, tuple_13<ElementOfImplCorpusType, u8, bool>>;

#[cfg(feature = "unittests")]
pub type TraitsI8U8 = __traits_4<
    ElementOfImplCorpusType,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    list<TupleI8, allocator<TupleI8>>,
    vector<u8, allocator<u8>>,
>;

#[cfg(feature = "unittests")]
pub type TraitsI8U16 = __traits_4<
    ElementOfImplCorpusType,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    list<TupleI8, allocator<TupleI8>>,
    vector<u16, allocator<u16>>,
>;

#[cfg(feature = "unittests")]
pub type TraitsASTNode =
    __traits<monostate, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, vector<ASTNode, allocator<ASTNode>>>;

#[cfg(feature = "unittests")]
pub type TraitsElementOfImplCorpusTypeVariant = __traits<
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

pub type TraitsOpIndexF32 = __traits_4<ValueMatchWildcard<Float32>, OpIndex, *mut OpIndex, f32>;

pub type TraitsOpIndexU32 = __traits_4<ValueMatchWildcard<Word32>, OpIndex, *mut OpIndex, u32>;

pub type TraitsOpIndexUsize = __traits_4<ValueMatchWildcard<Word64>, OpIndex, *mut OpIndex, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessUnion {
    pub _empty: u8,
}

impl AccessUnion {
    #[inline]
    pub unsafe fn __get_alt_union_3<T: Copy, const N: usize, U: Copy>(
        __v: *const UnionAvailable<T, N, U>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, U> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_7<const N: usize, const M: usize, T: Copy, U: Copy>(
        __v: *const UnionAvailable_3<N, M, T, U>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<M, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_4<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const UnionAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_6<T: Copy, U: Copy, V: Copy>(
        __v: *const __union_1<T, U, V>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<1, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union<const N: usize, T: Copy, const M: usize>(
        __v: *const UnionAvailable_4<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_5<T: Copy, const N: usize, U: Copy>(
        __v: *const UnionTriviallyAvailable<T, N, U>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, U> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_8<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const __union<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_2<const N: usize, T: Copy, const M: usize>(
        __v: *const UnionTriviallyAvailable_2<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_8(__v: *mut UnionCopyableAny0, p2: in_place_index_t<0>) -> *mut __alt<0, CopyableAny> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_6<T: Copy, const N: usize, U: Copy>(
        __v: *mut UnionAvailable<T, N, U>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, U> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_2<const N: usize, const M: usize, T: Copy, U: Copy>(
        __v: *mut UnionAvailable_3<N, M, T, U>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<M, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_5<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut UnionAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_9(__v: *mut UnionProvider, p2: in_place_index_t<0>) -> *mut AltProvider {
        &raw mut (*__v).__head
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_10(__v: *mut UnionFunctionType, p2: in_place_index_t<0>) -> *mut __alt<0, FunctionType> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_7<T: Copy, U: Copy, V: Copy>(
        __v: *mut __union_1<T, U, V>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<1, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_3<const N: usize, T: Copy, const M: usize>(
        __v: *mut UnionAvailable_4<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_11(__v: *mut UnionUsize, p2: in_place_index_t<0>) -> *mut __alt<1, usize> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_4<T: Copy, const N: usize, U: Copy>(
        __v: *mut UnionTriviallyAvailable<T, N, U>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, U> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_ref<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut __union<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_union_move<T: Copy>(
        __v: *mut UnionOk<Ok<T>>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<0, Ok<T>> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt<const N: usize, T: Copy, const M: usize>(
        __v: *mut UnionTriviallyAvailable_2<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_1_union<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy>(
        __v: *const UnionAvailable<T, N, U>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, V>
    where
        Self: GetAltUnion<T, M, V, *const T>,
    {
        <Self as GetAltUnion<T, M, V, *const T>>::__get_alt(&raw const (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy>(
        __v: *const UnionAvailable<T, N, U>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<M, V>
    where
        Self: GetAltUnion_2<T, M, V, *const T>,
    {
        <Self as GetAltUnion_2<T, M, V, *const T>>::__get_alt(&raw const (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_union<T: Copy>(
        __v: *const UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >,
        p2: in_place_index_t<3>,
    ) -> *const __alt<3, vector<T, allocator<T>>> {
        Self::__get_alt_2_union_2::<
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >(&raw const (*__v).__tail, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_6<const N: usize, const M: usize, T: Copy, U: Copy, const K: usize, V: Copy>(
        __v: *const UnionAvailable_3<N, M, T, U>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<K, V>
    where
        Self: GetAltUnion<U, K, V, *const U>,
    {
        <Self as GetAltUnion<U, K, V, *const U>>::__get_alt((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_2<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const UnionAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__get_alt_union::<M, U, K>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_5<T: Copy, U: Copy, V: Copy>(
        __v: *const __union_1<T, U, V>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<2, U> {
        Self::__get_alt_union_4::<2, U, V, 3, 4>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_2<T: Copy, U: Copy, V: Copy>(
        __v: *const __union_1<T, U, V>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<3, V> {
        Self::__get_alt_1_union_2::<2, U, V, 3, 4>((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_4<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy>(
        __v: *const UnionTriviallyAvailable<T, N, U>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, V>
    where
        Self: GetAltUnion<T, M, V, *const T>,
    {
        <Self as GetAltUnion<T, M, V, *const T>>::__get_alt(&raw const (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_3<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *const __union<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__get_alt_union_2::<M, U, K>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1_5(__v: *mut UnionCopyableAny0, p2: in_place_index_t<1>) -> *mut __alt<1, CopyableAny> {
        Self::__get_alt_7::<CopyableAny, CopyableAny, CopyableAny>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_4(__v: *mut UnionCopyableAny0, p2: in_place_index_t<2>) -> *mut __alt<2, CopyableAny> {
        Self::__get_alt_1_4::<CopyableAny, CopyableAny, CopyableAny>((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_3(__v: *mut UnionCopyableAny0, p2: in_place_index_t<3>) -> *mut __alt<3, CopyableAny> {
        Self::__get_alt_2_3::<CopyableAny, CopyableAny, CopyableAny>((*__v).__tail(), IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_12<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy>(
        __v: *mut UnionAvailable<T, N, U>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, V>
    where
        Self: GetAltUnionMut<T, M, V, W>,
    {
        <Self as GetAltUnionMut<T, M, V, W>>::__get_alt(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_2<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy>(
        __v: *mut UnionAvailable<T, N, U>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<M, V>
    where
        Self: GetAltUnionMut_2<T, M, V, W, ()>,
    {
        <Self as GetAltUnionMut_2<T, M, V, W, ()>>::__get_alt(&raw mut (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_2<T: Copy>(
        __v: *mut UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<3, vector<T, allocator<T>>> {
        Self::__get_alt_2_3::<
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >(&raw mut (*__v).__tail, IN_PLACE_INDEX_2)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1_6(__v: *mut UnionMonostateAvailable, p2: in_place_index_t<1>) -> *mut __alt<1, usize> {
        Self::__get_alt_11(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_5(__v: *mut UnionMonostateAvailable, p2: in_place_index_t<2>) -> *mut __alt<2, f64> {
        Self::__get_alt_1_8(&raw mut (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_4<T: Copy>(
        __v: *mut UnionMonostateAvailable,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<3, string> {
        Self::__get_alt_2_8::<T>(&raw mut (*__v).__tail, IN_PLACE_INDEX_2)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_4_2<T: Copy>(
        __v: *mut UnionMonostateAvailable,
        p2: in_place_index_t<4>,
    ) -> *mut AltIRObject {
        Self::__get_alt_3_5::<T>(&raw mut (*__v).__tail, IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_1<const N: usize, const M: usize, T: Copy, U: Copy, const K: usize, V: Copy, W: Copy>(
        __v: *mut UnionAvailable_3<N, M, T, U>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<K, V>
    where
        Self: GetAltUnionMut<U, K, V, W>,
    {
        <Self as GetAltUnionMut<U, K, V, W>>::__get_alt((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_6<T: Copy>(
        __v: *mut UnionElementOfImplCorpusTypeList,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, TupleElementOfImplCorpusTypeTuple> {
        Self::__get_alt_12::<
            UnionAvailable_4<2, TupleElementOfImplCorpusTypeTuple, 3>,
            1,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            2,
            TupleElementOfImplCorpusTypeTuple,
            T,
        >((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut UnionAvailable_2<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__get_alt_3::<M, U, K>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1_7(__v: *mut UnionFunctionType, p2: in_place_index_t<1>) -> *mut __alt<1, StructType> {
        Self::__get_alt_2::<4, 1, StructType, UnionAvailable_4<2, ArrayType, 3>>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_7<T: Copy>(
        __v: *mut UnionFunctionType,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, ArrayType> {
        Self::__get_alt_1::<4, 1, StructType, UnionAvailable_4<2, ArrayType, 3>, 2, ArrayType, T>(
            (*__v).__tail(),
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_4<T: Copy, U: Copy, V: Copy>(
        __v: *mut __union_1<T, U, V>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<2, U> {
        Self::__get_alt_5::<2, U, V, 3, 4>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_3<T: Copy, U: Copy, V: Copy>(
        __v: *mut __union_1<T, U, V>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<3, V> {
        Self::__get_alt_1_3::<2, U, V, 3, 4>((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_1_8(__v: *mut UnionUsize, p2: in_place_index_t<1>) -> *mut __alt<2, f64> {
        Self::__get_alt_6::<UnionStringBasicString, 2, f64>(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_2_8<T: Copy>(__v: *mut UnionUsize, p2: in_place_index_t<2>) -> *mut __alt<3, string> {
        Self::__get_alt_12::<UnionStringBasicString, 2, f64, 3, string, T>(&raw mut (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_3_5<T: Copy>(__v: *mut UnionUsize, p2: in_place_index_t<3>) -> *mut AltIRObject {
        Self::__get_alt_2_2::<UnionStringBasicString, 2, f64, 4, vector<IRObject, allocator<IRObject>>, T>(
            &raw mut (*__v).__tail,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_2<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy>(
        __v: *mut UnionTriviallyAvailable<T, N, U>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, V>
    where
        Self: GetAltUnionMut<T, M, V, W>,
    {
        <Self as GetAltUnionMut<T, M, V, W>>::__get_alt(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_ref_2<T: Copy, U: Copy, V: Copy>(
        __v: *mut __union_0<T, U, V>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<1, U> {
        Self::__get_alt_4::<T, 1, U>(&raw mut (*__v).__tail, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __union_0<T, U, V>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, W>
    where
        Self: GetAltUnionMut<T, 2, W, *mut T>,
    {
        Self::__get_alt_1_2::<T, 1, U, 2, W, *mut T>(&raw mut (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_ref<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        __v: *mut __union<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__get_alt::<M, U, K>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_move<T: Copy>(
        __v: *mut UnionOk<Ok<T>>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<1, Err<TemporalError>> {
        Self::__get_alt::<1, Err<TemporalError>, 2>((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_3_union_ref<T: Copy, U: Copy>(
        __v: *mut __union_0<__union<2, *mut OpIndex, T, 3, 4>, OpIndex, ValueMatchWildcard<U>>,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<3, T> {
        Self::__get_alt_2_union_ref_2::<T>(&raw mut (*__v).__tail, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_ref_2<T: Copy>(
        __v: *mut UnionTriviallyAvailable<__union<2, *mut OpIndex, T, 3, 4>, 1, OpIndex>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<3, T> {
        Self::__get_alt_1_union_ref::<2, *mut OpIndex, T, 3, 4>(&raw mut (*__v).__tail, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_union_14(
        __v: *const UnionMonostateTriviallyAvailable,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, monostate> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_15(
        __v: *const UnionCompareOperationHint,
        p2: in_place_index_t<0>,
    ) -> *const __alt<1, CompareOperationHint> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_union_16(
        __v: *const UnionBinaryOperationHint,
        p2: in_place_index_t<0>,
    ) -> *const __alt<2, BinaryOperationHint> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_12(
        __v: *const UnionMonostateTriviallyAvailable,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, CompareOperationHint> {
        Self::__get_alt_union_15((*__v).__tail(), IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_9(
        __v: *const UnionMonostateTriviallyAvailable,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, BinaryOperationHint> {
        Self::__get_alt_1_union_13((*__v).__tail(), IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_2_union_10(
        __v: *const UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, StatsCounterUpdate> {
        Self::__get_alt_1_union_3::<1, TimedHistogramUpdate, StatsCounterUpdate, 2, 3>(
            &raw const (*__v).__tail,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_union_13(
        __v: *const UnionCompareOperationHint,
        p2: in_place_index_t<1>,
    ) -> *const __alt<2, BinaryOperationHint> {
        Self::__get_alt_union_16((*__v).__tail(), IN_PLACE_INDEX_0)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion<UnionCopyableAny0, 0, CopyableAny, *const UnionCopyableAny0>: __get_alt(__v: *const UnionCopyableAny0, p2: in_place_index_t<0>) -> *const __alt<0, CopyableAny> = Self::__get_alt_union_9);

impl<T: Copy, const N: usize, U: Copy> GetAltUnion<UnionAvailable<T, N, U>, N, U, *const UnionAvailable<T, N, U>>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable<T, N, U>, p2: in_place_index_t<0>) -> *const __alt<N, U> {
        AccessUnion::__get_alt_union_3::<T, N, U>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion<UnionMonostateAvailable, 0, monostate, *const UnionMonostateAvailable>: __get_alt(__v: *const UnionMonostateAvailable, p2: in_place_index_t<0>) -> *const __alt<0, monostate> = Self::__get_alt_union_10);

impl<const N: usize, const M: usize, T: Copy, U: Copy>
    GetAltUnion<UnionAvailable_3<N, M, T, U>, M, T, *const UnionAvailable_3<N, M, T, U>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable_3<N, M, T, U>, p2: in_place_index_t<0>) -> *const __alt<M, T> {
        AccessUnion::__get_alt_union_7::<N, M, T, U>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAltUnion<UnionAvailable_2<N, T, U, M, K>, N, T, *const UnionAvailable_2<N, T, U, M, K>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable_2<N, T, U, M, K>, p2: in_place_index_t<0>) -> *const __alt<N, T> {
        AccessUnion::__get_alt_union_4::<N, T, U, M, K>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion<UnionFunctionType, 0, FunctionType, *const UnionFunctionType>: __get_alt(__v: *const UnionFunctionType, p2: in_place_index_t<0>) -> *const __alt<0, FunctionType> = Self::__get_alt_union_11);

impl<T: Copy, U: Copy, V: Copy> GetAltUnion<__union_1<T, U, V>, 1, T, *const __union_1<T, U, V>> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __union_1<T, U, V>, p2: in_place_index_t<0>) -> *const __alt<1, T> {
        AccessUnion::__get_alt_union_6::<T, U, V>(__v, p2)
    }
}

impl<const N: usize, T: Copy, const M: usize>
    GetAltUnion<UnionAvailable_4<N, T, M>, N, T, *const UnionAvailable_4<N, T, M>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable_4<N, T, M>, p2: in_place_index_t<0>) -> *const __alt<N, T> {
        AccessUnion::__get_alt_union::<N, T, M>(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy>
    GetAltUnion<UnionTriviallyAvailable<T, N, U>, N, U, *const UnionTriviallyAvailable<T, N, U>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionTriviallyAvailable<T, N, U>, p2: in_place_index_t<0>) -> *const __alt<N, U> {
        AccessUnion::__get_alt_union_5::<T, N, U>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion<__union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>, 0, ElementOfImplCorpusType, *const __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>>: __get_alt(__v: *const __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>, p2: in_place_index_t<0>) -> *const __alt<0, ElementOfImplCorpusType> = Self::__get_alt_union_13);

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAltUnion<__union<N, T, U, M, K>, N, T, *const __union<N, T, U, M, K>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __union<N, T, U, M, K>, p2: in_place_index_t<0>) -> *const __alt<N, T> {
        AccessUnion::__get_alt_union_8::<N, T, U, M, K>(__v, p2)
    }
}

rt::forward!(AccessUnion as GetAltUnion<UnionMonostateTriviallyAvailable, 0, monostate, *const UnionMonostateTriviallyAvailable>: __get_alt(__v: *const UnionMonostateTriviallyAvailable, p2: in_place_index_t<0>) -> *const __alt<0, monostate> = Self::__get_alt_union_14);

impl<const N: usize, T: Copy, const M: usize>
    GetAltUnion<UnionTriviallyAvailable_2<N, T, M>, N, T, *const UnionTriviallyAvailable_2<N, T, M>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionTriviallyAvailable_2<N, T, M>, p2: in_place_index_t<0>) -> *const __alt<N, T> {
        AccessUnion::__get_alt_union_2::<N, T, M>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnionMut<UnionCopyableAny0, 0, CopyableAny, T> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionCopyableAny0, p2: in_place_index_t<0>) -> *mut __alt<0, CopyableAny> {
        AccessUnion::__get_alt_8(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, V: Copy> GetAltUnionMut<UnionAvailable<T, N, U>, N, U, V> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable<T, N, U>, p2: in_place_index_t<0>) -> *mut __alt<N, U> {
        AccessUnion::__get_alt_6::<T, N, U>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnionMut<UnionMonostateAvailable, 0, monostate, UnionMonostateAvailable>: __get_alt(__v: *mut UnionMonostateAvailable, p2: in_place_index_t<0>) -> *mut __alt<0, monostate> = Self::__get_alt_union_move_2);

impl<const N: usize, const M: usize, T: Copy, U: Copy, V: Copy> GetAltUnionMut<UnionAvailable_3<N, M, T, U>, M, T, V>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_3<N, M, T, U>, p2: in_place_index_t<0>) -> *mut __alt<M, T> {
        AccessUnion::__get_alt_2::<N, M, T, U>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAltUnionMut<UnionAvailable_2<N, T, U, M, K>, N, T, V> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_2<N, T, U, M, K>, p2: in_place_index_t<0>) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_5::<N, T, U, M, K>(__v, p2)
    }
}

impl<T: Copy> GetAltUnionMut<UnionProvider, 0, Ok<unique_ptr<Provider, default_delete<Provider>>>, T> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionProvider, p2: in_place_index_t<0>) -> *mut AltProvider {
        AccessUnion::__get_alt_9(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnionMut<UnionFunctionType, 0, FunctionType, T> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionFunctionType, p2: in_place_index_t<0>) -> *mut __alt<0, FunctionType> {
        AccessUnion::__get_alt_10(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> GetAltUnionMut<__union_1<T, U, V>, 1, T, W> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __union_1<T, U, V>, p2: in_place_index_t<0>) -> *mut __alt<1, T> {
        AccessUnion::__get_alt_7::<T, U, V>(__v, p2)
    }
}

impl<const N: usize, T: Copy, const M: usize, U: Copy> GetAltUnionMut<UnionAvailable_4<N, T, M>, N, T, U>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_4<N, T, M>, p2: in_place_index_t<0>) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_3::<N, T, M>(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, V: Copy> GetAltUnionMut<UnionTriviallyAvailable<T, N, U>, N, U, V>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionTriviallyAvailable<T, N, U>, p2: in_place_index_t<0>) -> *mut __alt<N, U> {
        AccessUnion::__get_alt_4::<T, N, U>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnionMut<__union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>, 0, ElementOfImplCorpusType, *mut __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>>: __get_alt(__v: *mut __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>, p2: in_place_index_t<0>) -> *mut __alt<0, ElementOfImplCorpusType> = Self::__get_alt_union_ref_2);

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAltUnionMut<__union<N, T, U, M, K>, N, T, *mut __union<N, T, U, M, K>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __union<N, T, U, M, K>, p2: in_place_index_t<0>) -> *mut __alt<N, T> {
        AccessUnion::__get_alt_union_ref::<N, T, U, M, K>(__v, p2)
    }
}

impl<T: Copy> GetAltUnionMut<UnionOk<Ok<T>>, 0, Ok<T>, UnionOk<Ok<T>>> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionOk<Ok<T>>, p2: in_place_index_t<0>) -> *mut __alt<0, Ok<T>> {
        AccessUnion::__get_alt_union_move::<T>(__v, p2)
    }
}

impl<const N: usize, T: Copy, const M: usize, U: Copy> GetAltUnionMut<UnionTriviallyAvailable_2<N, T, M>, N, T, U>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionTriviallyAvailable_2<N, T, M>, p2: in_place_index_t<0>) -> *mut __alt<N, T> {
        AccessUnion::__get_alt::<N, T, M>(__v, p2)
    }
}

pub trait GetAltUnion<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<0>) -> *const __alt<N, U>;
}

pub trait GetAltUnionMut<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<0>) -> *mut __alt<N, U>;
}

pub trait GetAltUnion_2<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<1>) -> *const __alt<N, U>;
}

pub trait GetAltUnionMut_2<T, const N: usize, U, _Vp, V>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<1>) -> *mut __alt<N, U>;
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_2<UnionCopyableAny0, 1, CopyableAny, *const UnionCopyableAny0>: __get_alt(__v: *const UnionCopyableAny0, p2: in_place_index_t<1>) -> *const __alt<1, CopyableAny> = Self::__get_alt_1_union_7);
#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_3<UnionCopyableAny0, 2, CopyableAny, *const UnionCopyableAny0>: __get_alt(__v: *const UnionCopyableAny0, p2: in_place_index_t<2>) -> *const __alt<2, CopyableAny> = Self::__get_alt_2_union_3);
#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_4<UnionCopyableAny0, CopyableAny, *const UnionCopyableAny0>: __get_alt(__v: *const UnionCopyableAny0, p2: in_place_index_t<3>) -> *const __alt<3, CopyableAny> = Self::__get_alt_3_union_2);

impl<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy>
    GetAltUnion_2<UnionAvailable<T, N, U>, M, V, *const UnionAvailable<T, N, U>> for AccessUnion
where
    Self: GetAltUnion<T, M, V, *const T>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable<T, N, U>, p2: in_place_index_t<1>) -> *const __alt<M, V> {
        AccessUnion::__get_alt_1_union::<T, N, U, M, V>(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy>
    GetAltUnion_3<UnionAvailable<T, N, U>, M, V, *const UnionAvailable<T, N, U>> for AccessUnion
where
    Self: GetAltUnion_2<T, M, V, *const T>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable<T, N, U>, p2: in_place_index_t<2>) -> *const __alt<M, V> {
        AccessUnion::__get_alt_2_union::<T, N, U, M, V>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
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
        *const UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >,
    > for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >,
        p2: in_place_index_t<3>,
    ) -> *const __alt<3, vector<T, allocator<T>>> {
        AccessUnion::__get_alt_3_union::<T>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_2<UnionMonostateAvailable, 1, usize, *const UnionMonostateAvailable>: __get_alt(__v: *const UnionMonostateAvailable, p2: in_place_index_t<1>) -> *const __alt<1, usize> = Self::__get_alt_1_union_8);
#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_3<UnionMonostateAvailable, 2, f64, *const UnionMonostateAvailable>: __get_alt(__v: *const UnionMonostateAvailable, p2: in_place_index_t<2>) -> *const __alt<2, f64> = Self::__get_alt_2_union_4);
#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_4<UnionMonostateAvailable, string, *const UnionMonostateAvailable>: __get_alt(__v: *const UnionMonostateAvailable, p2: in_place_index_t<3>) -> *const __alt<3, string> = Self::__get_alt_3_union_3);

impl<const N: usize, const M: usize, T: Copy, U: Copy, const K: usize, V: Copy>
    GetAltUnion_2<UnionAvailable_3<N, M, T, U>, K, V, *const UnionAvailable_3<N, M, T, U>> for AccessUnion
where
    Self: GetAltUnion<U, K, V, *const U>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable_3<N, M, T, U>, p2: in_place_index_t<1>) -> *const __alt<K, V> {
        AccessUnion::__get_alt_1_union_6::<N, M, T, U, K, V>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_3<UnionElementOfImplCorpusTypeList, 2, TupleElementOfImplCorpusTypeTuple, *const UnionElementOfImplCorpusTypeList>: __get_alt(__v: *const UnionElementOfImplCorpusTypeList, p2: in_place_index_t<2>) -> *const __alt<2, TupleElementOfImplCorpusTypeTuple> = Self::__get_alt_2_union_5);

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAltUnion_2<UnionAvailable_2<N, T, U, M, K>, M, U, *const UnionAvailable_2<N, T, U, M, K>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionAvailable_2<N, T, U, M, K>, p2: in_place_index_t<1>) -> *const __alt<M, U> {
        AccessUnion::__get_alt_1_union_2::<N, T, U, M, K>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_2<UnionFunctionType, 1, StructType, *const UnionFunctionType>: __get_alt(__v: *const UnionFunctionType, p2: in_place_index_t<1>) -> *const __alt<1, StructType> = Self::__get_alt_1_union_9);
#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_3<UnionFunctionType, 2, ArrayType, *const UnionFunctionType>: __get_alt(__v: *const UnionFunctionType, p2: in_place_index_t<2>) -> *const __alt<2, ArrayType> = Self::__get_alt_2_union_6);

impl<T: Copy, U: Copy, V: Copy> GetAltUnion_2<__union_1<T, U, V>, 2, U, *const __union_1<T, U, V>> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __union_1<T, U, V>, p2: in_place_index_t<1>) -> *const __alt<2, U> {
        AccessUnion::__get_alt_1_union_5::<T, U, V>(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy>
    GetAltUnion_2<UnionTriviallyAvailable<T, N, U>, M, V, *const UnionTriviallyAvailable<T, N, U>> for AccessUnion
where
    Self: GetAltUnion<T, M, V, *const T>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const UnionTriviallyAvailable<T, N, U>, p2: in_place_index_t<1>) -> *const __alt<M, V> {
        AccessUnion::__get_alt_1_union_4::<T, N, U, M, V>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_2<__union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>, 1, ElementOfImplCorpusType, *const __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>>: __get_alt(__v: *const __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>, p2: in_place_index_t<1>) -> *const __alt<1, usize> = Self::__get_alt_1_union_11);
#[cfg(feature = "unittests")]
rt::forward!(AccessUnion as GetAltUnion_3<__union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>, 2, tuple_13<ElementOfImplCorpusType, u8, bool>, *const __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>>: __get_alt(__v: *const __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>, p2: in_place_index_t<2>) -> *const AltElementOfImplCorpusType = Self::__get_alt_2_union_8);

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAltUnion_2<__union<N, T, U, M, K>, M, U, *const __union<N, T, U, M, K>> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __union<N, T, U, M, K>, p2: in_place_index_t<1>) -> *const __alt<M, U> {
        AccessUnion::__get_alt_1_union_3::<N, T, U, M, K>(__v, p2)
    }
}

rt::forward!(AccessUnion as GetAltUnion_2<UnionMonostateTriviallyAvailable, 1, CompareOperationHint, *const UnionMonostateTriviallyAvailable>: __get_alt(__v: *const UnionMonostateTriviallyAvailable, p2: in_place_index_t<1>) -> *const __alt<1, CompareOperationHint> = Self::__get_alt_1_union_12);
rt::forward!(AccessUnion as GetAltUnion_3<UnionMonostateTriviallyAvailable, 2, BinaryOperationHint, *const UnionMonostateTriviallyAvailable>: __get_alt(__v: *const UnionMonostateTriviallyAvailable, p2: in_place_index_t<2>) -> *const __alt<2, BinaryOperationHint> = Self::__get_alt_2_union_9);
rt::forward!(AccessUnion as GetAltUnion_3<UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>, 2, StatsCounterUpdate, *const UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>>: __get_alt(__v: *const UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>, p2: in_place_index_t<2>) -> *const __alt<2, StatsCounterUpdate> = Self::__get_alt_2_union_10);

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnionMut_2<UnionCopyableAny0, 1, CopyableAny, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionCopyableAny0, p2: in_place_index_t<1>) -> *mut __alt<1, CopyableAny> {
        AccessUnion::__get_alt_1_5(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnionMut_3<UnionCopyableAny0, 2, CopyableAny, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionCopyableAny0, p2: in_place_index_t<2>) -> *mut __alt<2, CopyableAny> {
        AccessUnion::__get_alt_2_4(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnionMut_4<UnionCopyableAny0, CopyableAny, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionCopyableAny0, p2: in_place_index_t<3>) -> *mut __alt<3, CopyableAny> {
        AccessUnion::__get_alt_3_3(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy, W_2: Copy>
    GetAltUnionMut_2<UnionAvailable<T, N, U>, M, V, W, W_2> for AccessUnion
where
    Self: GetAltUnionMut<T, M, V, W_2>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable<T, N, U>, p2: in_place_index_t<1>) -> *mut __alt<M, V> {
        AccessUnion::__get_alt_12::<T, N, U, M, V, W_2>(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy, W_2: Copy>
    GetAltUnionMut_3<UnionAvailable<T, N, U>, M, V, W, W_2> for AccessUnion
where
    Self: GetAltUnionMut_2<T, M, V, W_2, ()>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable<T, N, U>, p2: in_place_index_t<2>) -> *mut __alt<M, V> {
        AccessUnion::__get_alt_2_2::<T, N, U, M, V, W_2>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    GetAltUnionMut_4<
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
        __v: *mut UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<3, vector<T, allocator<T>>> {
        AccessUnion::__get_alt_3_2::<T>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnionMut_2<UnionMonostateAvailable, 1, usize, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionMonostateAvailable, p2: in_place_index_t<1>) -> *mut __alt<1, usize> {
        AccessUnion::__get_alt_1_6(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnionMut_3<UnionMonostateAvailable, 2, f64, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionMonostateAvailable, p2: in_place_index_t<2>) -> *mut __alt<2, f64> {
        AccessUnion::__get_alt_2_5(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy> GetAltUnionMut_4<UnionMonostateAvailable, string, T, T_2> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionMonostateAvailable, p2: in_place_index_t<3>) -> *mut __alt<3, string> {
        AccessUnion::__get_alt_3_4::<T_2>(__v, p2)
    }
}

impl<const N: usize, const M: usize, T: Copy, U: Copy, const K: usize, V: Copy, W: Copy, W_2: Copy>
    GetAltUnionMut_2<UnionAvailable_3<N, M, T, U>, K, V, W, W_2> for AccessUnion
where
    Self: GetAltUnionMut<U, K, V, W_2>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_3<N, M, T, U>, p2: in_place_index_t<1>) -> *mut __alt<K, V> {
        AccessUnion::__get_alt_1::<N, M, T, U, K, V, W_2>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy>
    GetAltUnionMut_3<UnionElementOfImplCorpusTypeList, 2, TupleElementOfImplCorpusTypeTuple, T, T_2> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut UnionElementOfImplCorpusTypeList,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, TupleElementOfImplCorpusTypeTuple> {
        AccessUnion::__get_alt_2_6::<T_2>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize, V: Copy>
    GetAltUnionMut_2<UnionAvailable_2<N, T, U, M, K>, M, U, V, ()> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionAvailable_2<N, T, U, M, K>, p2: in_place_index_t<1>) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_1_3::<N, T, U, M, K>(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> GetAltUnionMut_2<UnionFunctionType, 1, StructType, T, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionFunctionType, p2: in_place_index_t<1>) -> *mut __alt<1, StructType> {
        AccessUnion::__get_alt_1_7(__v, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy> GetAltUnionMut_3<UnionFunctionType, 2, ArrayType, T, T_2> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionFunctionType, p2: in_place_index_t<2>) -> *mut __alt<2, ArrayType> {
        AccessUnion::__get_alt_2_7::<T_2>(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> GetAltUnionMut_2<__union_1<T, U, V>, 2, U, W, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __union_1<T, U, V>, p2: in_place_index_t<1>) -> *mut __alt<2, U> {
        AccessUnion::__get_alt_1_4::<T, U, V>(__v, p2)
    }
}

impl<T: Copy, const N: usize, U: Copy, const M: usize, V: Copy, W: Copy, W_2: Copy>
    GetAltUnionMut_2<UnionTriviallyAvailable<T, N, U>, M, V, W, W_2> for AccessUnion
where
    Self: GetAltUnionMut<T, M, V, W_2>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionTriviallyAvailable<T, N, U>, p2: in_place_index_t<1>) -> *mut __alt<M, V> {
        AccessUnion::__get_alt_1_2::<T, N, U, M, V, W_2>(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy> GetAltUnionMut_2<__union_0<T, U, V>, 1, U, *mut __union_0<T, U, V>, ()>
    for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __union_0<T, U, V>, p2: in_place_index_t<1>) -> *mut __alt<1, U> {
        AccessUnion::__get_alt_1_union_ref_2::<T, U, V>(__v, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> GetAltUnionMut_3<__union_0<T, U, V>, 2, W, *mut __union_0<T, U, V>, ()>
    for AccessUnion
where
    Self: GetAltUnionMut<T, 2, W, *mut T>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __union_0<T, U, V>, p2: in_place_index_t<2>) -> *mut __alt<2, W> {
        AccessUnion::__get_alt_2_union_ref::<T, U, V, W>(__v, p2)
    }
}

impl<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>
    GetAltUnionMut_2<__union<N, T, U, M, K>, M, U, *mut __union<N, T, U, M, K>, ()> for AccessUnion
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __union<N, T, U, M, K>, p2: in_place_index_t<1>) -> *mut __alt<M, U> {
        AccessUnion::__get_alt_1_union_ref::<N, T, U, M, K>(__v, p2)
    }
}

impl<T: Copy> GetAltUnionMut_2<UnionOk<Ok<T>>, 1, Err<TemporalError>, UnionOk<Ok<T>>, ()> for AccessUnion {
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut UnionOk<Ok<T>>, p2: in_place_index_t<1>) -> *mut __alt<1, Err<TemporalError>> {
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
    pub unsafe fn __get_alt_base_0<T: Copy, U: Copy>(__v: *const __base<T>) -> *const __alt<0, U>
    where
        AccessUnion: GetAltUnion<T, 0, U, *const T>,
    {
        <AccessUnion as GetAltUnion<T, 0, U, *const T>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_0_3<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<__copy_assignment_2<T, U>>,
    ) -> *const __alt<0, V>
    where
        AccessUnion: GetAltUnion<U, 0, V, *const U>,
    {
        <AccessUnion as GetAltUnion<U, 0, V, *const U>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_0_2<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    ) -> *const __alt<0, V>
    where
        AccessUnion: GetAltUnion<U, 0, V, *const U>,
    {
        <AccessUnion as GetAltUnion<U, 0, V, *const U>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_0<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __impl<__copy_assignment<__traits<T, U, V>, W>>,
    ) -> *const __alt<0, T>
    where
        AccessUnion: GetAltUnion<X, 0, T, *const X>,
    {
        <AccessUnion as GetAltUnion<X, 0, T, *const X>>::__get_alt(
            &raw const (*(__v as *const __base<X>)).__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_0<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *const __alt<0, T>
    where
        AccessUnion: GetAltUnion<V, 0, T, *const V>,
    {
        <AccessUnion as GetAltUnion<V, 0, T, *const V>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits_0_2<T: Copy, U: Copy, V: Copy>(
        __v: *mut __assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAltUnionMut<V, 0, T, *mut V>,
    {
        <AccessUnion as GetAltUnionMut<V, 0, T, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits_0<T: Copy, U: Copy, V: Copy>(
        __v: *mut __assignment<T, __copy_constructor<T, U>>,
    ) -> *mut __alt<0, V>
    where
        AccessUnion: GetAltUnionMut<U, 0, V, *mut U>,
    {
        <AccessUnion as GetAltUnionMut<U, 0, V, *mut U>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0<T: Copy, U: Copy, V: Copy, W: Copy>(__v: *mut T) -> *mut __alt<0, U>
    where
        AccessUnion: GetAltUnionMut<V, 0, U, W>,
    {
        <AccessUnion as GetAltUnionMut<V, 0, U, W>>::__get_alt(
            &raw mut (*(__v as *mut __base<V>)).__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt<T: Copy, U: Copy, V: Copy>(__v: *mut __base<T>) -> *mut __alt<0, U>
    where
        AccessUnion: GetAltUnionMut<T, 0, U, V>,
    {
        <AccessUnion as GetAltUnionMut<T, 0, U, V>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_0)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_0<T: Copy, U: Copy, V: Copy>(
        __v: *mut __impl<__copy_assignment_2<__traits_2<T, U>, V>>,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAltUnionMut<V, 0, T, *mut V>,
    {
        <AccessUnion as GetAltUnionMut<V, 0, T, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_0_2<T: Copy, U: Copy, V: Copy>(
        __v: *mut __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    ) -> *mut __alt<0, V>
    where
        AccessUnion: GetAltUnionMut<U, 0, V, *mut U>,
    {
        <AccessUnion as GetAltUnionMut<U, 0, V, *mut U>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_0_3<T: Copy, U: Copy, V: Copy>(
        __v: *mut __impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAltUnionMut<V, 0, T, *mut V>,
    {
        <AccessUnion as GetAltUnionMut<V, 0, T, *mut V>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_base_1<T: Copy, U: Copy>(__v: *const __base<T>) -> *const __alt<1, U>
    where
        AccessUnion: GetAltUnion_2<T, 1, U, *const T>,
    {
        <AccessUnion as GetAltUnion_2<T, 1, U, *const T>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_1_3<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<__copy_assignment_2<T, U>>,
    ) -> *const __alt<1, V>
    where
        AccessUnion: GetAltUnion_2<U, 1, V, *const U>,
    {
        <AccessUnion as GetAltUnion_2<U, 1, V, *const U>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_1_2<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    ) -> *const __alt<1, V>
    where
        AccessUnion: GetAltUnion_2<U, 1, V, *const U>,
    {
        <AccessUnion as GetAltUnion_2<U, 1, V, *const U>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_1<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __impl<__copy_assignment<__traits<T, U, V>, W>>,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAltUnion_2<X, 1, U, *const X>,
    {
        <AccessUnion as GetAltUnion_2<X, 1, U, *const X>>::__get_alt(
            &raw const (*(__v as *const __base<X>)).__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_1<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *const __alt<1, U>
    where
        AccessUnion: GetAltUnion_2<V, 1, U, *const V>,
    {
        <AccessUnion as GetAltUnion_2<V, 1, U, *const V>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits_1_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAltUnionMut_2<V, 1, U, *mut V, W>,
    {
        <AccessUnion as GetAltUnionMut_2<V, 1, U, *mut V, W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits_1<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __assignment<T, __copy_constructor<T, U>>,
    ) -> *mut __alt<1, V>
    where
        AccessUnion: GetAltUnionMut_2<U, 1, V, *mut U, W>,
    {
        <AccessUnion as GetAltUnionMut_2<U, 1, V, *mut U, W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(__v: *mut T) -> *mut __alt<1, U>
    where
        AccessUnion: GetAltUnionMut_2<V, 1, U, W, X>,
    {
        <AccessUnion as GetAltUnionMut_2<V, 1, U, W, X>>::__get_alt(
            &raw mut (*(__v as *mut __base<V>)).__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1<T: Copy, U: Copy, V: Copy, W: Copy>(__v: *mut __base<T>) -> *mut __alt<1, U>
    where
        AccessUnion: GetAltUnionMut_2<T, 1, U, V, W>,
    {
        <AccessUnion as GetAltUnionMut_2<T, 1, U, V, W>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_1)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_1<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __impl<__copy_assignment_2<T, U>>,
    ) -> *mut __alt<1, V>
    where
        AccessUnion: GetAltUnionMut_2<U, 1, V, *mut U, W>,
    {
        <AccessUnion as GetAltUnionMut_2<U, 1, V, *mut U, W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_1_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    ) -> *mut __alt<1, V>
    where
        AccessUnion: GetAltUnionMut_2<U, 1, V, *mut U, W>,
    {
        <AccessUnion as GetAltUnionMut_2<U, 1, V, *mut U, W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_1_3<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAltUnionMut_2<V, 1, U, *mut V, W>,
    {
        <AccessUnion as GetAltUnionMut_2<V, 1, U, *mut V, W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_base_2<T: Copy, U: Copy>(__v: *const __base<T>) -> *const __alt<2, U>
    where
        AccessUnion: GetAltUnion_3<T, 2, U, *const T>,
    {
        <AccessUnion as GetAltUnion_3<T, 2, U, *const T>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_2_2<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    ) -> *const __alt<2, V>
    where
        AccessUnion: GetAltUnion_3<U, 2, V, *const U>,
    {
        <AccessUnion as GetAltUnion_3<U, 2, V, *const U>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        __v: *const __impl<__copy_assignment<__traits<T, U, V>, W>>,
    ) -> *const __alt<2, V>
    where
        AccessUnion: GetAltUnion_3<X, 2, V, *const X>,
    {
        <AccessUnion as GetAltUnion_3<X, 2, V, *const X>>::__get_alt(
            &raw const (*(__v as *const __base<X>)).__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_2_3<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __impl<__copy_assignment_2<__traits<T, U, V>, W>>,
    ) -> *const __alt<2, V>
    where
        AccessUnion: GetAltUnion_3<W, 2, V, *const W>,
    {
        <AccessUnion as GetAltUnion_3<W, 2, V, *const W>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __assignment<T, __copy_constructor<T, U>>,
    ) -> *mut __alt<2, V>
    where
        AccessUnion: GetAltUnionMut_3<U, 2, V, *mut U, W>,
    {
        <AccessUnion as GetAltUnionMut_3<U, 2, V, *mut U, W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_ref<T: Copy, U: Copy, V: Copy, W: Copy>(__v: *mut T) -> *mut __alt<2, U>
    where
        AccessUnion: GetAltUnionMut_3<V, 2, U, *mut V, W>,
    {
        <AccessUnion as GetAltUnionMut_3<V, 2, U, *mut V, W>>::__get_alt(
            &raw mut (*(__v as *mut __base<V>)).__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2<T: Copy, U: Copy, V: Copy, W: Copy>(__v: *mut __base<T>) -> *mut __alt<2, U>
    where
        AccessUnion: GetAltUnionMut_3<T, 2, U, V, W>,
    {
        <AccessUnion as GetAltUnionMut_3<T, 2, U, V, W>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_2)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_2_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    ) -> *mut __alt<2, V>
    where
        AccessUnion: GetAltUnionMut_3<U, 2, V, *mut U, W>,
    {
        <AccessUnion as GetAltUnionMut_3<U, 2, V, *mut U, W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __impl<__copy_assignment_2<T, __union_0<U, V, W>>>,
    ) -> *mut __alt<2, *mut V>
    where
        AccessUnion: GetAltUnionMut<U, 2, *mut V, *mut U>,
    {
        AccessUnion::__get_alt_2_union_ref::<U, V, W, *mut V>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_base_3<T: Copy, U: Copy>(__v: *const __base<T>) -> *const __alt<3, U>
    where
        AccessUnion: GetAltUnion_4<T, U, *const T>,
    {
        <AccessUnion as GetAltUnion_4<T, U, *const T>>::__get_alt(&raw const (*__v).__data, IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_3<T: Copy, U: Copy, V: Copy>(
        __v: *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    ) -> *const __alt<3, V>
    where
        AccessUnion: GetAltUnion_4<U, V, *const U>,
    {
        <AccessUnion as GetAltUnion_4<U, V, *const U>>::__get_alt(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_traits_3<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __assignment<T, __copy_constructor<T, U>>,
    ) -> *mut __alt<3, V>
    where
        AccessUnion: GetAltUnionMut_4<U, V, *mut U, W>,
    {
        <AccessUnion as GetAltUnionMut_4<U, V, *mut U, W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3<T: Copy, U: Copy, V: Copy, W: Copy>(__v: *mut __base<T>) -> *mut __alt<3, U>
    where
        AccessUnion: GetAltUnionMut_4<T, U, V, W>,
    {
        <AccessUnion as GetAltUnionMut_4<T, U, V, W>>::__get_alt(&raw mut (*__v).__data, IN_PLACE_INDEX_3)
    }

    #[inline]
    pub unsafe fn __get_alt_impl_ref_3<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    ) -> *mut __alt<3, V>
    where
        AccessUnion: GetAltUnionMut_4<U, V, *mut U, W>,
    {
        <AccessUnion as GetAltUnionMut_4<U, V, *mut U, W>>::__get_alt(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_value_match_wildcard<T: Copy, U: Copy>(
        __v: *mut __impl<
            __copy_assignment_2<
                __traits_4<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
                __union_0<__union<2, *mut OpIndex, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>,
            >,
        >,
    ) -> *mut __alt<3, U> {
        AccessUnion::__get_alt_3_union_ref::<U, T>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_4<T: Copy>(__v: *mut __base<UnionMonostateAvailable>) -> *mut AltIRObject {
        AccessUnion::__get_alt_4_2::<T>(&raw mut (*__v).__data, IN_PLACE_INDEX)
    }
}

pub trait GetAltUnion_3<T, const N: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<2>) -> *const __alt<N, U>;
}

pub trait GetAltUnion_4<T, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp, p2: in_place_index_t<3>) -> *const __alt<3, U>;
}

pub trait GetAltUnionMut_3<T, const N: usize, U, _Vp, V>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<2>) -> *mut __alt<N, U>;
}

pub trait GetAltUnionMut_4<T, U, _Vp, V>: Sized {
    unsafe fn __get_alt(__v: *mut T, p2: in_place_index_t<3>) -> *mut __alt<3, U>;
}

impl<T: Copy, U: Copy, V: Copy> GetAlt<__copy_assignment_2<T, U>, 0, V, *const __impl<__copy_assignment_2<T, U>>>
    for AccessBase
where
    AccessUnion: GetAltUnion<U, 0, V, *const U>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __impl<__copy_assignment_2<T, U>>) -> *const __alt<0, V> {
        AccessBase::__get_alt_impl_0_3::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        __copy_assignment<T, __copy_constructor<T, U>>,
        0,
        V,
        *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    > for AccessBase
where
    AccessUnion: GetAltUnion<U, 0, V, *const U>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>) -> *const __alt<0, V> {
        AccessBase::__get_alt_impl_0_2::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>,
        0,
        T,
        *const __impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    > for AccessBase
where
    AccessUnion: GetAltUnion<V, 0, T, *const V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *const __alt<0, T> {
        AccessBase::__get_alt_tuple_0::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, V_2: Copy, W: Copy> GetAltElementOfImplCorpusType<T, 0, U, V, V_2, W, ()> for AccessBase
where
    AccessUnion: GetAltUnionMut<V_2, 0, U, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut T) -> *mut __alt<0, U> { AccessBase::__get_alt_0::<T, U, V_2, W>(__v) }
}

impl<T: Copy, U: Copy, V: Copy> GetAlt<__copy_assignment_2<T, U>, 1, V, *const __impl<__copy_assignment_2<T, U>>>
    for AccessBase
where
    AccessUnion: GetAltUnion_2<U, 1, V, *const U>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __impl<__copy_assignment_2<T, U>>) -> *const __alt<1, V> {
        AccessBase::__get_alt_impl_1_3::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        __copy_assignment<T, __copy_constructor<T, U>>,
        1,
        V,
        *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    > for AccessBase
where
    AccessUnion: GetAltUnion_2<U, 1, V, *const U>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>) -> *const __alt<1, V> {
        AccessBase::__get_alt_impl_1_2::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>,
        1,
        U,
        *const __impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    > for AccessBase
where
    AccessUnion: GetAltUnion_2<V, 1, U, *const V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const __impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *const __alt<1, U> {
        AccessBase::__get_alt_tuple_1::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, V_2: Copy, W: Copy, X: Copy> GetAltElementOfImplCorpusType<T, 1, U, V, V_2, W, X>
    for AccessBase
where
    AccessUnion: GetAltUnionMut_2<V_2, 1, U, W, X>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut T) -> *mut __alt<1, U> { AccessBase::__get_alt_1_2::<T, U, V_2, W, X>(__v) }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        __copy_assignment<T, __copy_constructor<T, U>>,
        2,
        V,
        *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    > for AccessBase
where
    AccessUnion: GetAltUnion_3<U, 2, V, *const U>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>) -> *const __alt<2, V> {
        AccessBase::__get_alt_impl_2_2::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAlt<__copy_assignment_2<__traits<T, U, V>, W>, 2, V, *const __impl<__copy_assignment_2<__traits<T, U, V>, W>>>
    for AccessBase
where
    AccessUnion: GetAltUnion_3<W, 2, V, *const W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __impl<__copy_assignment_2<__traits<T, U, V>, W>>) -> *const __alt<2, V> {
        AccessBase::__get_alt_impl_2_3::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAltElementOfImplCorpusType<
        __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
        2,
        V,
        *mut __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
        W,
        (),
        (),
    > for AccessBase
where
    AccessUnion: GetAltUnionMut_3<U, 2, V, *mut U, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __impl<__copy_assignment<T, __copy_constructor<T, U>>>) -> *mut __alt<2, V> {
        AccessBase::__get_alt_impl_ref_2_2::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAltElementOfImplCorpusType<
        __impl<__copy_assignment_2<T, __union_0<U, V, W>>>,
        2,
        *mut V,
        *mut __impl<__copy_assignment_2<T, __union_0<U, V, W>>>,
        (),
        (),
        (),
    > for AccessBase
where
    AccessUnion: GetAltUnionMut<U, 2, *mut V, *mut U>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __impl<__copy_assignment_2<T, __union_0<U, V, W>>>) -> *mut __alt<2, *mut V> {
        AccessBase::__get_alt_impl_ref_2::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAlt<
        __copy_assignment<T, __copy_constructor<T, U>>,
        3,
        V,
        *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
    > for AccessBase
where
    AccessUnion: GetAltUnion_4<U, V, *const U>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>) -> *const __alt<3, V> {
        AccessBase::__get_alt_impl_3::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAltElementOfImplCorpusType<
        __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
        3,
        V,
        *mut __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
        W,
        (),
        (),
    > for AccessBase
where
    AccessUnion: GetAltUnionMut_4<U, V, *mut U, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut __impl<__copy_assignment<T, __copy_constructor<T, U>>>) -> *mut __alt<3, V> {
        AccessBase::__get_alt_impl_ref_3::<T, U, V, W>(__v)
    }
}

impl<T: Copy, U: Copy>
    GetAltElementOfImplCorpusType<
        __impl<
            __copy_assignment_2<
                __traits_4<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
                __union_0<__union<2, *mut OpIndex, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>,
            >,
        >,
        3,
        U,
        *mut __impl<
            __copy_assignment_2<
                __traits_4<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
                __union_0<__union<2, *mut OpIndex, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>,
            >,
        >,
        (),
        (),
        (),
    > for AccessBase
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut __impl<
            __copy_assignment_2<
                __traits_4<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
                __union_0<__union<2, *mut OpIndex, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>,
            >,
        >,
    ) -> *mut __alt<3, U> {
        AccessBase::__get_alt_value_match_wildcard::<T, U>(__v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AccessBase as GetAlt<__copy_assignment<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, 4, vector<IRObject, allocator<IRObject>>, *const ImplUsize>: __get_alt(__v: *const ImplUsize) -> *const AltIRObject = Self::__get_alt_monostate);
#[cfg(feature = "unittests")]
rt::forward!(AccessBase as GetAltElementOfImplCorpusType<ImplUsize, 4, vector<IRObject, allocator<IRObject>>, *mut ImplUsize, (), (), ()>: __get_alt(__v: *mut ImplUsize) -> *mut AltIRObject = Self::__get_alt_monostate_ref);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant {
    pub _empty: u8,
}

impl __variant {
    #[inline]
    pub unsafe fn __get_alt_variant_2<T: Copy, U: Copy, const IP: usize, V: Copy>(
        __v: *const variant_2<T, U>,
    ) -> *const __alt<IP, V>
    where
        AccessBase: GetAlt<__copy_assignment_2<T, U>, IP, V, *const __impl<__copy_assignment_2<T, U>>>,
    {
        <AccessBase as GetAlt<__copy_assignment_2<T, U>, IP, V, *const __impl<__copy_assignment_2<T, U>>>>::__get_alt(
            &raw const (*__v).__impl,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_variant<T: Copy, U: Copy, const IP: usize, V: Copy>(
        __v: *const variant<T, __copy_constructor<T, U>>,
    ) -> *const __alt<IP, V>
    where
        AccessBase: GetAlt<
                __copy_assignment<T, __copy_constructor<T, U>>,
                IP,
                V,
                *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
            >,
    {
        <AccessBase as GetAlt<
            __copy_assignment<T, __copy_constructor<T, U>>,
            IP,
            V,
            *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
        >>::__get_alt(&raw const (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_variant_3<const N: usize, T: Copy, const IP: usize, U: Copy>(
        __v: *const variant_3<N, T>,
    ) -> *const __alt<IP, U>
    where
        AccessBase: GetAlt<T, IP, U, *const __impl<T>>,
    {
        <AccessBase as GetAlt<T, IP, U, *const __impl<T>>>::__get_alt(&raw const (*__v).__impl)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt_val_type<const IP: usize, T: Copy>(__v: *const ValType) -> *const __alt<IP, T>
    where
        AccessBase: GetAlt<__copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>, IP, T, *const ImplRefType>,
    {
        <AccessBase as GetAlt<
            __copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>,
            IP,
            T,
            *const ImplRefType,
        >>::__get_alt(&raw const (*__v).base.__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_variant_ref_0<T: Copy, U: Copy, V: Copy>(
        __v: *mut variant_2<__traits_2<T, U>, V>,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAltUnionMut<V, 0, T, *mut V>,
    {
        AccessBase::__get_alt_impl_ref_0::<T, U, V>(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_variant_ref_0_2<T: Copy, U: Copy, V: Copy>(
        __v: *mut variant<T, __copy_constructor<T, U>>,
    ) -> *mut __alt<0, V>
    where
        AccessUnion: GetAltUnionMut<U, 0, V, *mut U>,
    {
        AccessBase::__get_alt_impl_ref_0_2::<T, U, V>(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_2<T: Copy, U: Copy, const IP: usize, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        __v: *mut variant<T, U>,
    ) -> *mut __alt<IP, V>
    where
        AccessBase: GetAltElementOfImplCorpusType<__impl<__copy_assignment<T, U>>, IP, V, W, X, Y, Z>,
    {
        <AccessBase as GetAltElementOfImplCorpusType<__impl<__copy_assignment<T, U>>, IP, V, W, X, Y, Z>>::__get_alt(
            &raw mut (*__v).__impl,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_0<T: Copy, U: Copy, V: Copy>(
        __v: *mut variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *mut __alt<0, T>
    where
        AccessUnion: GetAltUnionMut<V, 0, T, *mut V>,
    {
        AccessBase::__get_alt_impl_ref_0_3::<T, U, V>(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_variant_ref<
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
        __v: *mut variant_3<8, __copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>>,
    ) -> *mut __alt<IP, X>
    where
        AccessBase: GetAltElementOfImplCorpusType<
                __impl<__copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>>,
                IP,
                X,
                *mut __impl<__copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>>,
                Y,
                Z,
                T2,
            >,
    {
        <AccessBase as GetAltElementOfImplCorpusType<
            __impl<__copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>>,
            IP,
            X,
            *mut __impl<__copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>>,
            Y,
            Z,
            T2,
        >>::__get_alt(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt<T: Copy, U: Copy, const IP: usize, V: Copy, W: Copy, X: Copy, Y: Copy>(
        __v: *mut variant_2<T, U>,
    ) -> *mut __alt<IP, V>
    where
        AccessBase: GetAltElementOfImplCorpusType<__impl<__copy_assignment_2<T, U>>, IP, V, W, X, X, Y>,
    {
        <AccessBase as GetAltElementOfImplCorpusType<__impl<__copy_assignment_2<T, U>>, IP, V, W, X, X, Y>>::__get_alt(
            &raw mut (*__v).__impl,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_ok<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy, X: Copy>(
        __v: *mut VariantOk<Ok<T>, Err<U>, V>,
    ) -> *mut __alt<IP, W>
    where
        AccessBase: GetAltElementOfImplCorpusType<
                __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>,
                IP,
                W,
                __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>,
                V,
                V,
                X,
            >,
    {
        <AccessBase as GetAltElementOfImplCorpusType<
            __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>,
            IP,
            W,
            __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>,
            V,
            V,
            X,
        >>::__get_alt(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_variant_ref_1<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut variant_2<T, U>,
    ) -> *mut __alt<1, V>
    where
        AccessUnion: GetAltUnionMut_2<U, 1, V, *mut U, W>,
    {
        AccessBase::__get_alt_impl_ref_1::<T, U, V, W>(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_variant_ref_1_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut variant<T, __copy_constructor<T, U>>,
    ) -> *mut __alt<1, V>
    where
        AccessUnion: GetAltUnionMut_2<U, 1, V, *mut U, W>,
    {
        AccessBase::__get_alt_impl_ref_1_2::<T, U, V, W>(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_tuple_1<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *mut variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *mut __alt<1, U>
    where
        AccessUnion: GetAltUnionMut_2<V, 1, U, *mut V, W>,
    {
        AccessBase::__get_alt_impl_ref_1_3::<T, U, V, W>(&raw mut (*__v).__impl)
    }

    #[inline]
    pub unsafe fn __get_alt_i32_0(__v: *mut VariantRegister) -> *mut __alt<0, i32> {
        AccessBase::__get_alt_impl_ref_0_3::<i32, pair<Register, ValueKind>, UnionI32TriviallyAvailable>(
            &raw mut (*__v).__impl,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_i32_1(__v: *mut VariantRegister) -> *mut __alt<1, pair<Register, ValueKind>> {
        AccessBase::__get_alt_impl_ref_1_3::<i32, pair<Register, ValueKind>, UnionI32TriviallyAvailable, ()>(
            &raw mut (*__v).__impl,
        )
    }
}

pub trait GetAlt<T, const IP: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp) -> *const __alt<IP, U>;
}

pub trait GetAltElementOfImplCorpusType<T, const IP: usize, U, _Vp, V, W, X>: Sized {
    unsafe fn __get_alt(__v: *mut T) -> *mut __alt<IP, U>;
}

impl<T: Copy, U: Copy, const IP: usize, V: Copy> GetAltVariant<variant_2<T, U>, IP, V, *const variant_2<T, U>>
    for __variant
where
    AccessBase: GetAlt<__copy_assignment_2<T, U>, IP, V, *const __impl<__copy_assignment_2<T, U>>>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const variant_2<T, U>) -> *const __alt<IP, V> {
        __variant::__get_alt_variant_2::<T, U, IP, V>(__v)
    }
}

impl<T: Copy, U: Copy, const IP: usize, V: Copy>
    GetAltVariant<variant<T, __copy_constructor<T, U>>, IP, V, *const variant<T, __copy_constructor<T, U>>>
    for __variant
where
    AccessBase: GetAlt<
            __copy_assignment<T, __copy_constructor<T, U>>,
            IP,
            V,
            *const __impl<__copy_assignment<T, __copy_constructor<T, U>>>,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const variant<T, __copy_constructor<T, U>>) -> *const __alt<IP, V> {
        __variant::__get_alt_variant::<T, U, IP, V>(__v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__variant as GetAltVariant<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, 0, ElementOfImplCorpusType, *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>: __get_alt(__v: *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>) -> *const __alt<0, ElementOfImplCorpusType> = Self::__get_alt_element_of_impl_corpus_type_0);

impl<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy>
    GetAltVariant<
        variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        N,
        W,
        *const variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    > for __variant
where
    AccessBase: GetAlt<
            __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>,
            N,
            W,
            *const __impl<__copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *const variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *const __alt<N, W> {
        __variant::__get_alt_variant_3::<
            8,
            __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>,
            N,
            W,
        >(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy>
    GetAltVariant<variant_3<8, CopyAssignmentArrayType>, N, T, *const variant_3<8, CopyAssignmentArrayType>>
    for __variant
where
    AccessBase: GetAlt<CopyAssignmentArrayType, N, T, *const __impl<CopyAssignmentArrayType>>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const variant_3<8, CopyAssignmentArrayType>) -> *const __alt<N, T> {
        __variant::__get_alt_variant_3::<8, CopyAssignmentArrayType, N, T>(__v)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy> GetAltVariant<VariantNumType, N, T, *const VariantNumType> for __variant
where
    AccessBase: GetAlt<__copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>, N, T, *const ImplRefType>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *const VariantNumType) -> *const __alt<N, T> {
        __variant::__get_alt_variant_3::<4, __copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>, N, T>(__v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__variant as GetAltVariant<VariantElementOfImplCorpusType, 0, TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, *const VariantElementOfImplCorpusType>: __get_alt(__v: *const VariantElementOfImplCorpusType) -> *const AltElementOfImplCorpusTypeVariant = Self::__get_alt_tuple_0_2);

impl<T: Copy, U: Copy, const IP: usize, V: Copy, W: Copy, W_2: Copy, X: Copy, Y: Copy, Z: Copy>
    GetAltDuration<variant<T, U>, IP, V, W, W_2, X, Y, Z> for __variant
where
    AccessBase: GetAltElementOfImplCorpusType<__impl<__copy_assignment<T, U>>, IP, V, W_2, X, Y, Z>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut variant<T, U>) -> *mut __alt<IP, V> {
        __variant::__get_alt_2::<T, U, IP, V, W_2, X, Y, Z>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    GetAltDuration<
        variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        0,
        T,
        *mut variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        (),
        (),
        (),
        (),
    > for __variant
where
    AccessUnion: GetAltUnionMut<V, 0, T, *mut V>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *mut __alt<0, T> {
        __variant::__get_alt_tuple_0::<T, U, V>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const IP: usize, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    GetAltDuration<
        variant_3<8, __copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>>,
        IP,
        X,
        *mut variant_3<8, __copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>>,
        Y,
        Z,
        T2,
        (),
    > for __variant
where
    AccessBase: GetAltElementOfImplCorpusType<
            __impl<__copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>>,
            IP,
            X,
            *mut __impl<__copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>>,
            Y,
            Z,
            T2,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut variant_3<8, __copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>>,
    ) -> *mut __alt<IP, X> {
        __variant::__get_alt_variant_ref::<T, U, V, W, IP, X, Y, Z, T2>(__v)
    }
}

impl<T: Copy, U: Copy, const IP: usize, V: Copy, W: Copy, W_2: Copy, X: Copy, Y: Copy>
    GetAltDuration<variant_2<T, U>, IP, V, W, W_2, X, Y, ()> for __variant
where
    AccessBase: GetAltElementOfImplCorpusType<__impl<__copy_assignment_2<T, U>>, IP, V, W_2, X, X, Y>,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut variant_2<T, U>) -> *mut __alt<IP, V> {
        __variant::__get_alt::<T, U, IP, V, W_2, X, Y>(__v)
    }
}

impl<T: Copy, U: Copy, V: Copy, const IP: usize, W: Copy, X: Copy>
    GetAltDuration<VariantOk<Ok<T>, Err<U>, V>, IP, W, VariantOk<Ok<T>, Err<U>, V>, X, (), (), ()> for __variant
where
    AccessBase: GetAltElementOfImplCorpusType<
            __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>,
            IP,
            W,
            __impl<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>,
            V,
            V,
            X,
        >,
{
    #[inline(always)]
    unsafe fn __get_alt(__v: *mut VariantOk<Ok<T>, Err<U>, V>) -> *mut __alt<IP, W> {
        __variant::__get_alt_ok::<T, U, V, IP, W, X>(__v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__variant as GetAltDuration<VariantNumType, 0, NumType, *mut VariantNumType, (), (), (), ()>: __get_alt(__v: *mut VariantNumType) -> *mut __alt<0, NumType> = Self::__get_alt_num_type_0);
#[cfg(feature = "unittests")]
rt::forward!(__variant as GetAltVariant<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, 1, ElementOfImplCorpusType, *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>: __get_alt(__v: *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>) -> *const __alt<1, usize> = Self::__get_alt_element_of_impl_corpus_type_1);
#[cfg(feature = "unittests")]
rt::forward!(__variant as GetAltVariant<VariantElementOfImplCorpusType, 1, TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>, *const VariantElementOfImplCorpusType>: __get_alt(__v: *const VariantElementOfImplCorpusType) -> *const AltTuple = Self::__get_alt_tuple_1_2);

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GetAltDuration<
        variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        1,
        U,
        *mut variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        W,
        (),
        (),
        (),
    > for __variant
where
    AccessUnion: GetAltUnionMut_2<V, 1, U, *mut V, W>,
{
    #[inline(always)]
    unsafe fn __get_alt(
        __v: *mut variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
    ) -> *mut __alt<1, U> {
        __variant::__get_alt_tuple_1::<T, U, V, W>(__v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__variant as GetAltVariant<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, 2, tuple_13<ElementOfImplCorpusType, u8, bool>, *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>: __get_alt(__v: *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>) -> *const AltElementOfImplCorpusType = Self::__get_alt_element_of_impl_corpus_type_2);
#[cfg(feature = "unittests")]
rt::forward!(__variant as GetAltVariant<VariantElementOfImplCorpusType, 2, TupleElementOfImplCorpusTypeTuple, *const VariantElementOfImplCorpusType>: __get_alt(__v: *const VariantElementOfImplCorpusType) -> *const __alt<2, TupleElementOfImplCorpusTypeTuple> = Self::__get_alt_tuple_2);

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

impl __base_dispatcher_2<0> {
    #[inline]
    pub unsafe fn __dispatch_void_equal_to_0_2(
        __f: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const __base<UnionMonostateTriviallyAvailable>,
        __vs_2: *const __base<UnionMonostateTriviallyAvailable>,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<EqualToVoid>>,
            __alt<0, monostate>,
            __alt<0, monostate>,
            bool,
            *const __alt<0, monostate>,
            *const __alt<0, monostate>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >(
            __f,
            *AccessBase::__get_alt_base_0::<UnionMonostateTriviallyAvailable, monostate>(__vs),
            *AccessBase::__get_alt_base_0::<UnionMonostateTriviallyAvailable, monostate>(__vs_2),
        )
    }
}

impl __base_dispatcher<0> {
    #[inline]
    pub unsafe fn __dispatch_0_ref_10(__f: *mut DestroyClosureString, __vs: *mut BaseTemporalErrorString) {
        __invoke_destroy_closure_2::<string>(
            __f,
            AccessBase::__get_alt::<
                UnionAvailable_3<4, 0, Ok<string>>,
                Ok<string>,
                *mut UnionAvailable_3<4, 0, Ok<string>>,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_11(__f: *mut DestroyClosure<TraitsDuration>, __vs: *mut __base<UnionDuration>) {
        __invoke::<DestroyClosure<TraitsDuration>, *mut AltDuration, AltDuration, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionDuration,
                Ok<unique_ptr<Duration, default_delete<Duration>>>,
                *mut UnionDuration,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_12(__f: *mut DestroyClosure<TraitsInstant>, __vs: *mut __base<UnionInstant>) {
        __invoke::<DestroyClosure<TraitsInstant>, *mut AltInstant, AltInstant, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<UnionInstant, Ok<unique_ptr<Instant, default_delete<Instant>>>, *mut UnionInstant>(
                __vs,
            ),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_13(__f: *mut DestroyClosure<TraitsParsedDate>, __vs: *mut __base<UnionParsedDate>) {
        __invoke::<DestroyClosure<TraitsParsedDate>, *mut AltParsedDate, AltParsedDate, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionParsedDate,
                Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>>,
                *mut UnionParsedDate,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_14(
        __f: *mut DestroyClosure<TraitsParsedDateTime>,
        __vs: *mut __base<UnionParsedDateTime>,
    ) {
        __invoke::<DestroyClosure<TraitsParsedDateTime>, *mut AltParsedDateTime, AltParsedDateTime, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionParsedDateTime,
                Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>,
                *mut UnionParsedDateTime,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_15(
        __f: *mut DestroyClosure<TraitsParsedZonedDateTime>,
        __vs: *mut __base<UnionParsedZonedDateTime>,
    ) {
        __invoke::<
            DestroyClosure<TraitsParsedZonedDateTime>,
            *mut AltParsedZonedDateTime,
            AltParsedZonedDateTime,
            0,
            (),
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt::<
                UnionParsedZonedDateTime,
                Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>,
                *mut UnionParsedZonedDateTime,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_16(__f: *mut DestroyClosure<TraitsPlainDate>, __vs: *mut __base<UnionPlainDate>) {
        __invoke::<DestroyClosure<TraitsPlainDate>, *mut AltPlainDate, AltPlainDate, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionPlainDate,
                Ok<unique_ptr<PlainDate, default_delete<PlainDate>>>,
                *mut UnionPlainDate,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_17(
        __f: *mut DestroyClosure<TraitsPlainDateTime>,
        __vs: *mut __base<UnionPlainDateTime>,
    ) {
        __invoke::<DestroyClosure<TraitsPlainDateTime>, *mut AltPlainDateTime, AltPlainDateTime, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionPlainDateTime,
                Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>,
                *mut UnionPlainDateTime,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_18(
        __f: *mut DestroyClosure<TraitsPlainMonthDay>,
        __vs: *mut __base<UnionPlainMonthDay>,
    ) {
        __invoke::<DestroyClosure<TraitsPlainMonthDay>, *mut AltPlainMonthDay, AltPlainMonthDay, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionPlainMonthDay,
                Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>,
                *mut UnionPlainMonthDay,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_19(__f: *mut DestroyClosure<TraitsPlainTime>, __vs: *mut __base<UnionPlainTime>) {
        __invoke::<DestroyClosure<TraitsPlainTime>, *mut AltPlainTime, AltPlainTime, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionPlainTime,
                Ok<unique_ptr<PlainTime, default_delete<PlainTime>>>,
                *mut UnionPlainTime,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_20(
        __f: *mut DestroyClosure<TraitsPlainYearMonth>,
        __vs: *mut __base<UnionPlainYearMonth>,
    ) {
        __invoke::<DestroyClosure<TraitsPlainYearMonth>, *mut AltPlainYearMonth, AltPlainYearMonth, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionPlainYearMonth,
                Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>,
                *mut UnionPlainYearMonth,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_21(__f: *mut DestroyClosure<TraitsProvider>, __vs: *mut __base<UnionProvider>) {
        __invoke::<DestroyClosure<TraitsProvider>, *mut AltProvider, AltProvider, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionProvider,
                Ok<unique_ptr<Provider, default_delete<Provider>>>,
                *mut UnionProvider,
            >(__vs),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __dispatch_0_ref_22(
        __f: *mut DestroyClosure<TraitsZonedDateTime>,
        __vs: *mut __base<UnionZonedDateTime>,
    ) {
        __invoke::<DestroyClosure<TraitsZonedDateTime>, *mut AltZonedDateTime, AltZonedDateTime, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionZonedDateTime,
                Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>,
                *mut UnionZonedDateTime,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_23(
        __f: *mut DestroyClosureOwnedRelativeTo,
        __vs: *mut BaseTemporalErrorOwnedRelativeTo,
    ) {
        __invoke_destroy_closure_2::<OwnedRelativeTo>(
            __f,
            AccessBase::__get_alt::<
                UnionAvailable_3<4, 0, Ok<OwnedRelativeTo>>,
                Ok<OwnedRelativeTo>,
                *mut UnionAvailable_3<4, 0, Ok<OwnedRelativeTo>>,
            >(__vs),
        );
    }
}

impl __base_dispatcher_2<1> {
    #[inline]
    pub unsafe fn __dispatch_void_equal_to_1_2(
        __f: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const __base<UnionMonostateTriviallyAvailable>,
        __vs_2: *const __base<UnionMonostateTriviallyAvailable>,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<EqualToVoid>>,
            __alt<1, CompareOperationHint>,
            __alt<1, CompareOperationHint>,
            bool,
            *const __alt<1, CompareOperationHint>,
            *const __alt<1, CompareOperationHint>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >(
            __f,
            *AccessBase::__get_alt_base_1::<UnionMonostateTriviallyAvailable, CompareOperationHint>(__vs),
            *AccessBase::__get_alt_base_1::<UnionMonostateTriviallyAvailable, CompareOperationHint>(__vs_2),
        )
    }
}

impl __base_dispatcher<1> {
    #[inline]
    pub unsafe fn __dispatch_1_ref_10(__f: *mut DestroyClosureString, __vs: *mut BaseTemporalErrorString) {}

    #[inline]
    pub unsafe fn __dispatch_1_ref_11(__f: *mut DestroyClosure<TraitsDuration>, __vs: *mut __base<UnionDuration>) {}

    #[inline]
    pub unsafe fn __dispatch_1_ref_12(__f: *mut DestroyClosure<TraitsInstant>, __vs: *mut __base<UnionInstant>) {}

    #[inline]
    pub unsafe fn __dispatch_1_ref_13(__f: *mut DestroyClosure<TraitsParsedDate>, __vs: *mut __base<UnionParsedDate>) {}

    #[inline]
    pub unsafe fn __dispatch_1_ref_14(
        __f: *mut DestroyClosure<TraitsParsedDateTime>,
        __vs: *mut __base<UnionParsedDateTime>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_15(
        __f: *mut DestroyClosure<TraitsParsedZonedDateTime>,
        __vs: *mut __base<UnionParsedZonedDateTime>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_16(__f: *mut DestroyClosure<TraitsPlainDate>, __vs: *mut __base<UnionPlainDate>) {}

    #[inline]
    pub unsafe fn __dispatch_1_ref_17(
        __f: *mut DestroyClosure<TraitsPlainDateTime>,
        __vs: *mut __base<UnionPlainDateTime>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_18(
        __f: *mut DestroyClosure<TraitsPlainMonthDay>,
        __vs: *mut __base<UnionPlainMonthDay>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_19(__f: *mut DestroyClosure<TraitsPlainTime>, __vs: *mut __base<UnionPlainTime>) {}

    #[inline]
    pub unsafe fn __dispatch_1_ref_20(
        __f: *mut DestroyClosure<TraitsPlainYearMonth>,
        __vs: *mut __base<UnionPlainYearMonth>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_21(__f: *mut DestroyClosure<TraitsProvider>, __vs: *mut __base<UnionProvider>) {}

    #[inline]
    pub unsafe fn __dispatch_1_ref_22(
        __f: *mut DestroyClosure<TraitsZonedDateTime>,
        __vs: *mut __base<UnionZonedDateTime>,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_1_ref_23(
        __f: *mut DestroyClosureOwnedRelativeTo,
        __vs: *mut BaseTemporalErrorOwnedRelativeTo,
    ) {
    }
}

impl __base_dispatcher_2<2> {
    #[inline]
    pub unsafe fn __dispatch_void_equal_to_2(
        __f: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const __base<UnionMonostateTriviallyAvailable>,
        __vs_2: *const __base<UnionMonostateTriviallyAvailable>,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<EqualToVoid>>,
            __alt<2, BinaryOperationHint>,
            __alt<2, BinaryOperationHint>,
            bool,
            *const __alt<2, BinaryOperationHint>,
            *const __alt<2, BinaryOperationHint>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >(
            __f,
            *AccessBase::__get_alt_base_2::<UnionMonostateTriviallyAvailable, BinaryOperationHint>(__vs),
            *AccessBase::__get_alt_base_2::<UnionMonostateTriviallyAvailable, BinaryOperationHint>(__vs_2),
        )
    }
}

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_at_monostate(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const __impl<CopyAssignmentBinaryOperationHint>,
        __vs_2: *const __impl<CopyAssignmentBinaryOperationHint>,
    ) -> bool {
        rt::known(*__farray_3::index(VISIT_ALT_AT_FDIAGONAL.p(), __index))(
            __visitor,
            __base::<UnionMonostateTriviallyAvailable>::__as_base(
                &raw const (*__vs).base.base.base.base.base.base.base.base,
            ),
            __base::<UnionMonostateTriviallyAvailable>::__as_base(
                &raw const (*__vs_2).base.base.base.base.base.base.base.base,
            ),
        )
    }
}

pub static VISIT_ALT_AT_FDIAGONAL: rt::Const<__farray_3> = rt::Const::new(__farray_3 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_void_equal_to_0_2
                as unsafe fn(
                    *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
                    *const __base<UnionMonostateTriviallyAvailable>,
                    *const __base<UnionMonostateTriviallyAvailable>,
                ) -> bool,
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_void_equal_to_1_2
                as unsafe fn(
                    *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
                    *const __base<UnionMonostateTriviallyAvailable>,
                    *const __base<UnionMonostateTriviallyAvailable>,
                ) -> bool,
        ),
        Some(
            __base_dispatcher_2::<2>::__dispatch_void_equal_to_2
                as unsafe fn(
                    *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
                    *const __base<UnionMonostateTriviallyAvailable>,
                    *const __base<UnionMonostateTriviallyAvailable>,
                ) -> bool,
        ),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_string(__visitor: *mut DestroyClosureString, __vs: *mut DtorStringBasicString) {
        rt::known(*Self::__at::<__traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_3<4, 0, Ok<string>>, 2>(
            VISIT_ALT_FMATRIX_STRING.p(),
            BaseTemporalErrorString::index(__vs as *const BaseTemporalErrorString),
        ))(__visitor, BaseTemporalErrorString::__as_base_mut(__vs as *mut BaseTemporalErrorString));
    }

    #[inline]
    pub unsafe fn __visit_alt_duration(
        __visitor: *mut DestroyClosure<TraitsDuration>,
        __vs: *mut __dtor<TraitsDuration, UnionDuration>,
    ) {
        rt::known(*Self::__at::<TraitsDuration, UnionDuration, 2>(
            VISIT_ALT_FMATRIX_DURATION.p(),
            __base::<UnionDuration>::index(__vs as *const __base<UnionDuration>),
        ))(__visitor, __base::<UnionDuration>::__as_base_mut(__vs as *mut __base<UnionDuration>));
    }

    #[inline]
    pub unsafe fn __visit_alt_instant(
        __visitor: *mut DestroyClosure<TraitsInstant>,
        __vs: *mut __dtor<TraitsInstant, UnionInstant>,
    ) {
        rt::known(*Self::__at::<TraitsInstant, UnionInstant, 2>(
            VISIT_ALT_FMATRIX_INSTANT.p(),
            __base::<UnionInstant>::index(__vs as *const __base<UnionInstant>),
        ))(__visitor, __base::<UnionInstant>::__as_base_mut(__vs as *mut __base<UnionInstant>));
    }

    #[inline]
    pub unsafe fn __visit_alt_parsed_date(
        __visitor: *mut DestroyClosure<TraitsParsedDate>,
        __vs: *mut __dtor<TraitsParsedDate, UnionParsedDate>,
    ) {
        rt::known(*Self::__at::<TraitsParsedDate, UnionParsedDate, 2>(
            VISIT_ALT_FMATRIX_PARSED_DATE.p(),
            __base::<UnionParsedDate>::index(__vs as *const __base<UnionParsedDate>),
        ))(__visitor, __base::<UnionParsedDate>::__as_base_mut(__vs as *mut __base<UnionParsedDate>));
    }

    #[inline]
    pub unsafe fn __visit_alt_parsed_date_time(
        __visitor: *mut DestroyClosure<TraitsParsedDateTime>,
        __vs: *mut __dtor<TraitsParsedDateTime, UnionParsedDateTime>,
    ) {
        rt::known(*Self::__at::<TraitsParsedDateTime, UnionParsedDateTime, 2>(
            VISIT_ALT_FMATRIX_PARSED_DATE_TIME.p(),
            __base::<UnionParsedDateTime>::index(__vs as *const __base<UnionParsedDateTime>),
        ))(__visitor, __base::<UnionParsedDateTime>::__as_base_mut(__vs as *mut __base<UnionParsedDateTime>));
    }

    #[inline]
    pub unsafe fn __visit_alt_parsed_zoned_date_time(
        __visitor: *mut DestroyClosure<TraitsParsedZonedDateTime>,
        __vs: *mut __dtor<TraitsParsedZonedDateTime, UnionParsedZonedDateTime>,
    ) {
        rt::known(*Self::__at::<TraitsParsedZonedDateTime, UnionParsedZonedDateTime, 2>(
            VISIT_ALT_FMATRIX_PARSED_ZONED_DATE_TIME.p(),
            __base::<UnionParsedZonedDateTime>::index(__vs as *const __base<UnionParsedZonedDateTime>),
        ))(
            __visitor, __base::<UnionParsedZonedDateTime>::__as_base_mut(__vs as *mut __base<UnionParsedZonedDateTime>)
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_date(
        __visitor: *mut DestroyClosure<TraitsPlainDate>,
        __vs: *mut __dtor<TraitsPlainDate, UnionPlainDate>,
    ) {
        rt::known(*Self::__at::<TraitsPlainDate, UnionPlainDate, 2>(
            VISIT_ALT_FMATRIX_PLAIN_DATE.p(),
            __base::<UnionPlainDate>::index(__vs as *const __base<UnionPlainDate>),
        ))(__visitor, __base::<UnionPlainDate>::__as_base_mut(__vs as *mut __base<UnionPlainDate>));
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_date_time(
        __visitor: *mut DestroyClosure<TraitsPlainDateTime>,
        __vs: *mut __dtor<TraitsPlainDateTime, UnionPlainDateTime>,
    ) {
        rt::known(*Self::__at::<TraitsPlainDateTime, UnionPlainDateTime, 2>(
            VISIT_ALT_FMATRIX_PLAIN_DATE_TIME.p(),
            __base::<UnionPlainDateTime>::index(__vs as *const __base<UnionPlainDateTime>),
        ))(__visitor, __base::<UnionPlainDateTime>::__as_base_mut(__vs as *mut __base<UnionPlainDateTime>));
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_month_day(
        __visitor: *mut DestroyClosure<TraitsPlainMonthDay>,
        __vs: *mut __dtor<TraitsPlainMonthDay, UnionPlainMonthDay>,
    ) {
        rt::known(*Self::__at::<TraitsPlainMonthDay, UnionPlainMonthDay, 2>(
            VISIT_ALT_FMATRIX_PLAIN_MONTH_DAY.p(),
            __base::<UnionPlainMonthDay>::index(__vs as *const __base<UnionPlainMonthDay>),
        ))(__visitor, __base::<UnionPlainMonthDay>::__as_base_mut(__vs as *mut __base<UnionPlainMonthDay>));
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_time(
        __visitor: *mut DestroyClosure<TraitsPlainTime>,
        __vs: *mut __dtor<TraitsPlainTime, UnionPlainTime>,
    ) {
        rt::known(*Self::__at::<TraitsPlainTime, UnionPlainTime, 2>(
            VISIT_ALT_FMATRIX_PLAIN_TIME.p(),
            __base::<UnionPlainTime>::index(__vs as *const __base<UnionPlainTime>),
        ))(__visitor, __base::<UnionPlainTime>::__as_base_mut(__vs as *mut __base<UnionPlainTime>));
    }

    #[inline]
    pub unsafe fn __visit_alt_plain_year_month(
        __visitor: *mut DestroyClosure<TraitsPlainYearMonth>,
        __vs: *mut __dtor<TraitsPlainYearMonth, UnionPlainYearMonth>,
    ) {
        rt::known(*Self::__at::<TraitsPlainYearMonth, UnionPlainYearMonth, 2>(
            VISIT_ALT_FMATRIX_PLAIN_YEAR_MONTH.p(),
            __base::<UnionPlainYearMonth>::index(__vs as *const __base<UnionPlainYearMonth>),
        ))(__visitor, __base::<UnionPlainYearMonth>::__as_base_mut(__vs as *mut __base<UnionPlainYearMonth>));
    }

    #[inline]
    pub unsafe fn __visit_alt_provider(
        __visitor: *mut DestroyClosure<TraitsProvider>,
        __vs: *mut __dtor<TraitsProvider, UnionProvider>,
    ) {
        rt::known(*Self::__at::<TraitsProvider, UnionProvider, 2>(
            VISIT_ALT_FMATRIX_PROVIDER.p(),
            __base::<UnionProvider>::index(__vs as *const __base<UnionProvider>),
        ))(__visitor, __base::<UnionProvider>::__as_base_mut(__vs as *mut __base<UnionProvider>));
    }

    #[inline]
    pub unsafe fn __visit_alt_zoned_date_time(
        __visitor: *mut DestroyClosure<TraitsZonedDateTime>,
        __vs: *mut __dtor<TraitsZonedDateTime, UnionZonedDateTime>,
    ) {
        rt::known(*Self::__at::<TraitsZonedDateTime, UnionZonedDateTime, 2>(
            VISIT_ALT_FMATRIX_ZONED_DATE_TIME.p(),
            __base::<UnionZonedDateTime>::index(__vs as *const __base<UnionZonedDateTime>),
        ))(__visitor, __base::<UnionZonedDateTime>::__as_base_mut(__vs as *mut __base<UnionZonedDateTime>));
    }

    #[inline]
    pub unsafe fn __visit_alt_owned_relative_to(
        __visitor: *mut DestroyClosureOwnedRelativeTo,
        __vs: *mut DtorOwnedRelativeTo,
    ) {
        rt::known(*Self::__at::<
            __traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>,
            UnionAvailable_3<4, 0, Ok<OwnedRelativeTo>>,
            2,
        >(
            VISIT_ALT_FMATRIX_OWNED_RELATIVE_TO.p(),
            BaseTemporalErrorOwnedRelativeTo::index(__vs as *const BaseTemporalErrorOwnedRelativeTo),
        ))(
            __visitor, BaseTemporalErrorOwnedRelativeTo::__as_base_mut(__vs as *mut BaseTemporalErrorOwnedRelativeTo)
        );
    }
}

pub static VISIT_ALT_FMATRIX_PARSED_DATE: rt::Const<__farray_2_7> = rt::Const::new(__farray_2_7 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_13
                as unsafe fn(*mut DestroyClosure<TraitsParsedDate>, *mut __base<UnionParsedDate>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_13
                as unsafe fn(*mut DestroyClosure<TraitsParsedDate>, *mut __base<UnionParsedDate>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_TIME: rt::Const<__farray_2_13> = rt::Const::new(__farray_2_13 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_19
                as unsafe fn(*mut DestroyClosure<TraitsPlainTime>, *mut __base<UnionPlainTime>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_19
                as unsafe fn(*mut DestroyClosure<TraitsPlainTime>, *mut __base<UnionPlainTime>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PROVIDER: rt::Const<__farray_2_15> = rt::Const::new(__farray_2_15 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_21
                as unsafe fn(*mut DestroyClosure<TraitsProvider>, *mut __base<UnionProvider>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_21
                as unsafe fn(*mut DestroyClosure<TraitsProvider>, *mut __base<UnionProvider>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_OWNED_RELATIVE_TO: rt::Const<
    __farray<Option<unsafe fn(*mut DestroyClosureOwnedRelativeTo, *mut BaseTemporalErrorOwnedRelativeTo)>, 2>,
> = rt::Const::new(__farray::<
    Option<unsafe fn(*mut DestroyClosureOwnedRelativeTo, *mut BaseTemporalErrorOwnedRelativeTo)>,
    2,
> {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_23
                as unsafe fn(*mut DestroyClosureOwnedRelativeTo, *mut BaseTemporalErrorOwnedRelativeTo),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_23
                as unsafe fn(*mut DestroyClosureOwnedRelativeTo, *mut BaseTemporalErrorOwnedRelativeTo),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_INSTANT: rt::Const<__farray_2_6> = rt::Const::new(__farray_2_6 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_12
                as unsafe fn(*mut DestroyClosure<TraitsInstant>, *mut __base<UnionInstant>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_12
                as unsafe fn(*mut DestroyClosure<TraitsInstant>, *mut __base<UnionInstant>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_MONTH_DAY: rt::Const<__farray_2_12> = rt::Const::new(__farray_2_12 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_18
                as unsafe fn(*mut DestroyClosure<TraitsPlainMonthDay>, *mut __base<UnionPlainMonthDay>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_18
                as unsafe fn(*mut DestroyClosure<TraitsPlainMonthDay>, *mut __base<UnionPlainMonthDay>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_DATE: rt::Const<__farray_2_10> = rt::Const::new(__farray_2_10 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_16
                as unsafe fn(*mut DestroyClosure<TraitsPlainDate>, *mut __base<UnionPlainDate>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_16
                as unsafe fn(*mut DestroyClosure<TraitsPlainDate>, *mut __base<UnionPlainDate>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PARSED_ZONED_DATE_TIME: rt::Const<__farray_2_9> = rt::Const::new(__farray_2_9 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_15
                as unsafe fn(*mut DestroyClosure<TraitsParsedZonedDateTime>, *mut __base<UnionParsedZonedDateTime>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_15
                as unsafe fn(*mut DestroyClosure<TraitsParsedZonedDateTime>, *mut __base<UnionParsedZonedDateTime>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_ZONED_DATE_TIME: rt::Const<__farray_2_16> = rt::Const::new(__farray_2_16 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_22
                as unsafe fn(*mut DestroyClosure<TraitsZonedDateTime>, *mut __base<UnionZonedDateTime>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_22
                as unsafe fn(*mut DestroyClosure<TraitsZonedDateTime>, *mut __base<UnionZonedDateTime>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PARSED_DATE_TIME: rt::Const<__farray_2_8> = rt::Const::new(__farray_2_8 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_14
                as unsafe fn(*mut DestroyClosure<TraitsParsedDateTime>, *mut __base<UnionParsedDateTime>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_14
                as unsafe fn(*mut DestroyClosure<TraitsParsedDateTime>, *mut __base<UnionParsedDateTime>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_YEAR_MONTH: rt::Const<__farray_2_14> = rt::Const::new(__farray_2_14 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_20
                as unsafe fn(*mut DestroyClosure<TraitsPlainYearMonth>, *mut __base<UnionPlainYearMonth>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_20
                as unsafe fn(*mut DestroyClosure<TraitsPlainYearMonth>, *mut __base<UnionPlainYearMonth>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_PLAIN_DATE_TIME: rt::Const<__farray_2_11> = rt::Const::new(__farray_2_11 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_17
                as unsafe fn(*mut DestroyClosure<TraitsPlainDateTime>, *mut __base<UnionPlainDateTime>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_17
                as unsafe fn(*mut DestroyClosure<TraitsPlainDateTime>, *mut __base<UnionPlainDateTime>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_DURATION: rt::Const<__farray_2_5> = rt::Const::new(__farray_2_5 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_11
                as unsafe fn(*mut DestroyClosure<TraitsDuration>, *mut __base<UnionDuration>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_11
                as unsafe fn(*mut DestroyClosure<TraitsDuration>, *mut __base<UnionDuration>),
        ),
    ],
});

pub static VISIT_ALT_FMATRIX_STRING: rt::Const<
    __farray<Option<unsafe fn(*mut DestroyClosureString, *mut BaseTemporalErrorString)>, 2>,
> = rt::Const::new(__farray::<Option<unsafe fn(*mut DestroyClosureString, *mut BaseTemporalErrorString)>, 2> {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_10
                as unsafe fn(*mut DestroyClosureString, *mut BaseTemporalErrorString),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_10
                as unsafe fn(*mut DestroyClosureString, *mut BaseTemporalErrorString),
        ),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __at<T: Copy, U: Copy, const NP: usize>(
        __elems: *const __farray<Option<unsafe fn(*mut DestroyClosure<T>, *mut __base<U>)>, NP>,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut DestroyClosure<T>, *mut __base<U>)> {
        __farray::<Option<unsafe fn(*mut DestroyClosure<T>, *mut __base<U>)>, NP>::index(__elems, __index)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyConstructor<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0, GenericConstructClosureCopyableAnyCopyConstructor>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureCopyableAnyCopyConstructor, __vs: *const CopyConstructorCopyableAny) = Self::__visit_alt_at_copyable_any_copy_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyConstructor<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>, GenericConstructClosureCopyableAnyList>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureCopyableAnyList, __vs: *const CopyConstructorStringTuple) = Self::__visit_alt_at_copyable_any_copy_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyConstructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>, GenericConstructClosureU8>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureU8, __vs: *const __copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>) = Self::__visit_alt_at_element_of_impl_corpus_type_copy_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyConstructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>, GenericConstructClosureU16>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureU16, __vs: *const __copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>) = Self::__visit_alt_at_element_of_impl_corpus_type_copy_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyConstructor<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>, GenericConstructClosureRegexpDFAEdge>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureRegexpDFAEdge, __vs: *const CopyConstructorASTNode) = Self::__visit_alt_at_monostate_copy_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyConstructor<TraitsF64, UnionMonostateAvailable, GenericConstructClosureString>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureString, __vs: *const __copy_constructor<TraitsF64, UnionMonostateAvailable>) = Self::__visit_alt_at_monostate_copy_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyConstructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList, GenericConstructClosureElementOfImplCorpusType>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureElementOfImplCorpusType, __vs: *const __copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>) = Self::__visit_alt_at_variant_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtCopyConstructor<__traits<FunctionType, StructType, ArrayType>, UnionFunctionType, GenericConstructClosureFunctionType>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureFunctionType, __vs: *const CopyConstructorArrayType) = Self::__visit_alt_at_function_type_copy_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0, GenericConstructClosureCopyableAnyMoveConstructor>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureCopyableAnyMoveConstructor, __vs: *mut MoveConstructorCopyableAny) = Self::__visit_alt_at_copyable_any_move_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>, GenericConstructClosureCopyableAnyTuple>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureCopyableAnyTuple, __vs: *mut MoveConstructorStringTuple) = Self::__visit_alt_at_copyable_any_move_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>, GenericConstructClosureI8U8>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureI8U8, __vs: *mut __move_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>) = Self::__visit_alt_at_element_of_impl_corpus_type_move_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>, GenericConstructClosureI8U16>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureI8U16, __vs: *mut __move_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>) = Self::__visit_alt_at_element_of_impl_corpus_type_move_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>, GenericConstructClosureRegexpDFAEdgeVector>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureRegexpDFAEdgeVector, __vs: *mut MoveConstructorASTNode) = Self::__visit_alt_at_monostate_move_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsF64, UnionMonostateAvailable, GenericConstructClosureUsize>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureUsize, __vs: *mut __move_constructor<TraitsF64, UnionMonostateAvailable>) = Self::__visit_alt_at_monostate_move_constructor_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList, GenericConstructClosureTupleVariant>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureTupleVariant, __vs: *mut __move_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>) = Self::__visit_alt_at_tuple);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<__traits_2<TupleVariant, TupleVariant>, UnionTupleList, GenericConstructClosureTupleList>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureTupleList, __vs: *mut __move_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>) = Self::__visit_alt_at_tuple_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAt<__traits<FunctionType, StructType, ArrayType>, UnionFunctionType, GenericConstructClosureStructType>: __visit_alt_at(__index: usize, __visitor: *mut GenericConstructClosureStructType, __vs: *mut MoveConstructorArrayType) = Self::__visit_alt_at_function_type_move_constructor);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtGenericAssignClosure<monostate, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, vector<ASTNode, allocator<ASTNode>>, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>, GenericAssignClosureMonostateMoveAssignment, *mut __assignment<TraitsASTNode, CopyConstructorASTNode>>: __visit_alt_at(__index: usize, __visitor: *mut GenericAssignClosureMonostateMoveAssignment, __vs: *mut __assignment<TraitsASTNode, CopyConstructorASTNode>, __vs_2: *mut __move_assignment<TraitsASTNode, CopyConstructorASTNode>) = Self::__visit_alt_at_monostate_assignment_move_assignment);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAltAtGenericAssignClosure<FunctionType, StructType, ArrayType, UnionFunctionType, GenericAssignClosureFunctionType, *mut AssignmentStructType>: __visit_alt_at(__index: usize, __visitor: *mut GenericAssignClosureFunctionType, __vs: *mut AssignmentStructType, __vs_2: *mut MoveAssignmentArrayType) = Self::__visit_alt_at_function_type_assignment);
#[cfg(feature = "fuzzers")]
rt::forward!(VisitationBase as VisitAltAtVoid<EqualToVoid, __value_visitor<__convert_to_bool<EqualToVoid>>>: __visit_alt_at(__index: usize, __visitor: *mut __value_visitor<__convert_to_bool<EqualToVoid>>, __vs: *const __impl<CopyAssignmentI8I32>, __vs_2: *const __impl<CopyAssignmentI8I32>) -> bool = Self::__visit_alt_at_i32_equal_to);
#[cfg(feature = "fuzzers")]
rt::forward!(VisitationBase as VisitAltAtVoid<not_equal_to, __value_visitor<__convert_to_bool<not_equal_to>>>: __visit_alt_at(__index: usize, __visitor: *mut __value_visitor<__convert_to_bool<not_equal_to>>, __vs: *const __impl<CopyAssignmentI8I32>, __vs_2: *const __impl<CopyAssignmentI8I32>) -> bool = Self::__visit_alt_at_i32_not_equal_to);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0, DestroyClosureCopyableAny, *mut DtorCopyableAny>: __visit_alt(__visitor: *mut DestroyClosureCopyableAny, __vs: *mut DtorCopyableAny) = Self::__visit_alt_copyable_any);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>, DestroyClosure<TraitsString>, *mut DtorStringTuple>: __visit_alt(__visitor: *mut DestroyClosure<TraitsString>, __vs: *mut DtorStringTuple) = Self::__visit_alt_copyable_any_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>, DestroyClosure<TraitsI8U8>, *mut __dtor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsI8U8>, __vs: *mut __dtor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>) = Self::__visit_alt_element_of_impl_corpus_type);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>, DestroyClosure<TraitsI8U16>, *mut __dtor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsI8U16>, __vs: *mut __dtor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>) = Self::__visit_alt_element_of_impl_corpus_type_2);
#[cfg(feature = "fuzzers")]
rt::forward!(VisitationBase as VisitAlt<__traits_2<i32, string>, UnionI32Available, DestroyClosure<__traits_2<i32, string>>, *mut __dtor<__traits_2<i32, string>, UnionI32Available>>: __visit_alt(__visitor: *mut DestroyClosure<__traits_2<i32, string>>, __vs: *mut __dtor<__traits_2<i32, string>, UnionI32Available>) = Self::__visit_alt_i32);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>, DestroyClosure<TraitsASTNode>, *mut DtorASTNode>: __visit_alt(__visitor: *mut DestroyClosure<TraitsASTNode>, __vs: *mut DtorASTNode) = Self::__visit_alt_monostate);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsF64, UnionMonostateAvailable, DestroyClosure<TraitsF64>, *mut __dtor<TraitsF64, UnionMonostateAvailable>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsF64>, __vs: *mut __dtor<TraitsF64, UnionMonostateAvailable>) = Self::__visit_alt_monostate_2);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList, DestroyClosure<TraitsElementOfImplCorpusTypeVariant>, *mut __dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsElementOfImplCorpusTypeVariant>, __vs: *mut __dtor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>) = Self::__visit_alt_variant);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<__traits_2<TupleVariant, TupleVariant>, UnionTupleList, DestroyClosure<__traits_2<TupleVariant, TupleVariant>>, *mut __dtor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>: __visit_alt(__visitor: *mut DestroyClosure<__traits_2<TupleVariant, TupleVariant>>, __vs: *mut __dtor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>) = Self::__visit_alt_variant_2);
rt::forward!(VisitationBase as VisitAlt<__traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_3<4, 0, Ok<string>>, DestroyClosureString, *mut DtorStringBasicString>: __visit_alt(__visitor: *mut DestroyClosureString, __vs: *mut DtorStringBasicString) = Self::__visit_alt_string);
rt::forward!(VisitationBase as VisitAlt<TraitsDuration, UnionDuration, DestroyClosure<TraitsDuration>, *mut __dtor<TraitsDuration, UnionDuration>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsDuration>, __vs: *mut __dtor<TraitsDuration, UnionDuration>) = Self::__visit_alt_duration);
rt::forward!(VisitationBase as VisitAlt<TraitsInstant, UnionInstant, DestroyClosure<TraitsInstant>, *mut __dtor<TraitsInstant, UnionInstant>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsInstant>, __vs: *mut __dtor<TraitsInstant, UnionInstant>) = Self::__visit_alt_instant);
rt::forward!(VisitationBase as VisitAlt<TraitsParsedDate, UnionParsedDate, DestroyClosure<TraitsParsedDate>, *mut __dtor<TraitsParsedDate, UnionParsedDate>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsParsedDate>, __vs: *mut __dtor<TraitsParsedDate, UnionParsedDate>) = Self::__visit_alt_parsed_date);
rt::forward!(VisitationBase as VisitAlt<TraitsParsedDateTime, UnionParsedDateTime, DestroyClosure<TraitsParsedDateTime>, *mut __dtor<TraitsParsedDateTime, UnionParsedDateTime>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsParsedDateTime>, __vs: *mut __dtor<TraitsParsedDateTime, UnionParsedDateTime>) = Self::__visit_alt_parsed_date_time);
rt::forward!(VisitationBase as VisitAlt<TraitsParsedZonedDateTime, UnionParsedZonedDateTime, DestroyClosure<TraitsParsedZonedDateTime>, *mut __dtor<TraitsParsedZonedDateTime, UnionParsedZonedDateTime>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsParsedZonedDateTime>, __vs: *mut __dtor<TraitsParsedZonedDateTime, UnionParsedZonedDateTime>) = Self::__visit_alt_parsed_zoned_date_time);
rt::forward!(VisitationBase as VisitAlt<TraitsPlainDate, UnionPlainDate, DestroyClosure<TraitsPlainDate>, *mut __dtor<TraitsPlainDate, UnionPlainDate>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsPlainDate>, __vs: *mut __dtor<TraitsPlainDate, UnionPlainDate>) = Self::__visit_alt_plain_date);
rt::forward!(VisitationBase as VisitAlt<TraitsPlainDateTime, UnionPlainDateTime, DestroyClosure<TraitsPlainDateTime>, *mut __dtor<TraitsPlainDateTime, UnionPlainDateTime>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsPlainDateTime>, __vs: *mut __dtor<TraitsPlainDateTime, UnionPlainDateTime>) = Self::__visit_alt_plain_date_time);
rt::forward!(VisitationBase as VisitAlt<TraitsPlainMonthDay, UnionPlainMonthDay, DestroyClosure<TraitsPlainMonthDay>, *mut __dtor<TraitsPlainMonthDay, UnionPlainMonthDay>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsPlainMonthDay>, __vs: *mut __dtor<TraitsPlainMonthDay, UnionPlainMonthDay>) = Self::__visit_alt_plain_month_day);
rt::forward!(VisitationBase as VisitAlt<TraitsPlainTime, UnionPlainTime, DestroyClosure<TraitsPlainTime>, *mut __dtor<TraitsPlainTime, UnionPlainTime>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsPlainTime>, __vs: *mut __dtor<TraitsPlainTime, UnionPlainTime>) = Self::__visit_alt_plain_time);
rt::forward!(VisitationBase as VisitAlt<TraitsPlainYearMonth, UnionPlainYearMonth, DestroyClosure<TraitsPlainYearMonth>, *mut __dtor<TraitsPlainYearMonth, UnionPlainYearMonth>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsPlainYearMonth>, __vs: *mut __dtor<TraitsPlainYearMonth, UnionPlainYearMonth>) = Self::__visit_alt_plain_year_month);
rt::forward!(VisitationBase as VisitAlt<TraitsProvider, UnionProvider, DestroyClosure<TraitsProvider>, *mut __dtor<TraitsProvider, UnionProvider>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsProvider>, __vs: *mut __dtor<TraitsProvider, UnionProvider>) = Self::__visit_alt_provider);
rt::forward!(VisitationBase as VisitAlt<TraitsZonedDateTime, UnionZonedDateTime, DestroyClosure<TraitsZonedDateTime>, *mut __dtor<TraitsZonedDateTime, UnionZonedDateTime>>: __visit_alt(__visitor: *mut DestroyClosure<TraitsZonedDateTime>, __vs: *mut __dtor<TraitsZonedDateTime, UnionZonedDateTime>) = Self::__visit_alt_zoned_date_time);
rt::forward!(VisitationBase as VisitAlt<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>, UnionAvailable_3<4, 0, Ok<OwnedRelativeTo>>, DestroyClosureOwnedRelativeTo, *mut DtorOwnedRelativeTo>: __visit_alt(__visitor: *mut DestroyClosureOwnedRelativeTo, __vs: *mut DtorOwnedRelativeTo) = Self::__visit_alt_owned_relative_to);
#[cfg(feature = "unittests")]
rt::forward!(VisitationBase as VisitAlt<__traits<FunctionType, StructType, ArrayType>, UnionFunctionType, DestroyClosure<__traits<FunctionType, StructType, ArrayType>>, *mut DtorArrayType>: __visit_alt(__visitor: *mut DestroyClosure<__traits<FunctionType, StructType, ArrayType>>, __vs: *mut DtorArrayType) = Self::__visit_alt_function_type);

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
        __convert_to_bool<T>: Invoke<U, *const U>,
    {
        <__convert_to_bool<T> as Invoke<U, *const U>>::__invoke(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, __alts: *const __alt<1, string>, __alts_2: *const __alt<1, string>) -> bool
    where
        __convert_to_bool<T>: InvokeNotEqualTo,
    {
        <__convert_to_bool<T> as InvokeNotEqualTo>::__invoke(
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
        __vs: *const VariantI8I32,
        __vs_2: *const VariantI8I32,
    ) -> bool
    where
        VisitationBase: VisitAltAtVoid<T, __value_visitor<__convert_to_bool<T>>>,
    {
        <VisitationBase as VisitAltAtVoid<T, __value_visitor<__convert_to_bool<T>>>>::__visit_alt_at(
            __index,
            __visitor,
            &raw const (*__vs).__impl,
            &raw const (*__vs_2).__impl,
        )
    }

    #[inline]
    pub unsafe fn __visit_value_at<T: Copy, U: Copy>(
        __index: usize,
        __visitor: *mut __convert_to_bool<T>,
        __vs: *const U,
        __vs_2: *const U,
    ) -> bool
    where
        Self: VisitAltAtVoidVariant<T, U, __value_visitor<__convert_to_bool<T>>, *const U>,
    {
        <Self as VisitAltAtVoidVariant<T, U, __value_visitor<__convert_to_bool<T>>, *const U>>::__visit_alt_at(
            __index,
            &mut Self::__make_value_visitor::<T>(__visitor),
            __vs,
            __vs_2,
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
        __vs: *const VariantBinaryOperationHint,
        __vs_2: *const VariantBinaryOperationHint,
    ) -> bool {
        VisitationBase::__visit_alt_at_monostate(
            __index,
            __visitor,
            &raw const (*__vs).__impl,
            &raw const (*__vs_2).__impl,
        )
    }
}

pub trait VisitAltAtVoid<T, _Visitor>: Sized {
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut _Visitor,
        __vs: *const __impl<CopyAssignmentI8I32>,
        __vs_2: *const __impl<CopyAssignmentI8I32>,
    ) -> bool;
}

impl<T: Copy> VisitAltAtVoidVariant<T, VariantI8I32, __value_visitor<__convert_to_bool<T>>, *const VariantI8I32>
    for VisitationVariant
where
    VisitationBase: VisitAltAtVoid<T, __value_visitor<__convert_to_bool<T>>>,
{
    #[inline(always)]
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<T>>,
        __vs: *const VariantI8I32,
        __vs_2: *const VariantI8I32,
    ) -> bool {
        VisitationVariant::__visit_alt_at::<T>(__index, __visitor, __vs, __vs_2)
    }
}

rt::forward!(VisitationVariant as VisitAltAtVoidVariant<EqualToVoid, VariantBinaryOperationHint, __value_visitor<__convert_to_bool<EqualToVoid>>, *const VariantBinaryOperationHint>: __visit_alt_at(__index: usize, __visitor: *mut __value_visitor<__convert_to_bool<EqualToVoid>>, __vs: *const VariantBinaryOperationHint, __vs_2: *const VariantBinaryOperationHint) -> bool = Self::__visit_alt_at_void);

pub trait VisitAltAtVoidVariant<T, U, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt_at(__index: usize, __visitor: *mut _Visitor, __vs: _Vs0, __vs_2: _Vs0) -> bool;
}

pub trait Invoke<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> bool;
}

pub trait InvokeNotEqualTo: Sized {
    unsafe fn __invoke(__args: Self, __args_2: *const string, __args_3: *const string) -> bool;
}

impl<const N: usize, U: Copy, T: Copy>
    CallWithOps<__alt<N, U>, __alt<N, U>, bool, *const __alt<N, U>, *const __alt<N, U>, (), 0, 0, 0, 0, 0, 0, ()>
    for __value_visitor<__convert_to_bool<T>>
where
    __convert_to_bool<T>: Invoke<U, *const U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __alts: __alt<N, U>, __alts_2: __alt<N, U>) -> bool {
        __value_visitor::<__convert_to_bool<T>>::call::<N, U>(this, __alts, __alts_2)
    }
}

impl<T: Copy>
    CallWithOps<
        *const __alt<1, string>,
        *const __alt<1, string>,
        bool,
        *const __alt<1, string>,
        *const __alt<1, string>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for __value_visitor<__convert_to_bool<T>>
where
    __convert_to_bool<T>: InvokeNotEqualTo,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __alts: *const __alt<1, string>, __alts_2: *const __alt<1, string>) -> bool {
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
        _Tp: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        <_Tp as v8_maybe::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_t, __args: _Tp) -> Self { Self { __value: __args } }

    #[inline]
    pub unsafe fn new_2<T: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        Self { __value: <_Tp as NewWithZone<T, (), false, (), (), false>>::new(__args) }
    }

    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self, p1: in_place_t, __args: T)
    where
        _Tp: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <_Tp as ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).__value,
            __args,
        );
    }

    #[inline]
    pub unsafe fn new_move(p1: in_place_t, __args: *mut _Tp) -> Self { Self { __value: *__args } }

    #[inline]
    pub unsafe fn new_3(p1: in_place_t, __args: *const _Tp) -> Self { Self { __value: *__args } }

    #[inline]
    pub unsafe fn from_in_place_t(p1: in_place_t) -> Self
    where
        _Tp: v8_maybe::New,
    {
        Self { __value: <_Tp as v8_maybe::New>::new() }
    }
}

#[cfg(feature = "unittests")]
pub type AltElementOfImplCorpusTypeVariant =
    __alt<0, TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>;

impl<T: Copy> __alt<0, Ok<T>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        Ok::<T>::destroy_2(&raw mut (*this).__value);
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
    pub unsafe fn destroy_2(this: *mut Self) { list::<T, allocator<T>>::destroy(&raw mut (*this).__value); }
}

#[cfg(feature = "unittests")]
pub type AltCopyableAny = __alt<1, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type AltTuple = __alt<
    1,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AltRegexpDFAEdge = __alt<1, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>;

#[cfg(feature = "unittests")]
pub type AltI8Tuple = __alt<2, list<TupleI8, allocator<TupleI8>>>;

pub type AltElementOfImplCorpusType = __alt<2, tuple_13<ElementOfImplCorpusType, u8, bool>>;

#[cfg(feature = "unittests")]
pub type AltString =
    __alt<2, TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type AltASTNode = __alt<2, vector<ASTNode, allocator<ASTNode>>>;

impl<const INDEX: usize, T: Copy> __alt<INDEX, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        vector::<T, allocator<T>>::destroy_2(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn new_vector(p1: in_place_t, __args: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { __value: vector::<T, allocator<T>>::new_copy(__args) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_vector_2(p1: in_place_t, __args: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        T: ConstructMove<*const T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self { __value: vector::<T, allocator<T>>::new_copy_vector_5(__args) }
    }
}

pub type AltU8 = __alt<3, vector<u8, allocator<u8>>>;

pub type AltU16 = __alt<3, vector<u16, allocator<u16>>>;

#[cfg(feature = "unittests")]
pub type AltIRObject = __alt<4, vector<IRObject, allocator<IRObject>>>;

impl __alt<2, *mut OpIndex> {
    #[inline]
    pub unsafe fn new_v<T: Copy>(p1: in_place_t, __args: *mut V<T>) -> Self { Self { __value: __args as *mut OpIndex } }
}

#[cfg(feature = "fuzzers")]
rt::forward!(__alt<0, i32> as NewInPlaceT: new(p1: in_place_t) -> Self = __alt::<0, i32>::from_0);
#[cfg(feature = "unittests")]
rt::forward!(__alt<0, monostate> as NewInPlaceT: new(p1: in_place_t) -> Self = __alt::<0, monostate>::from_0);
#[cfg(feature = "unittests")]
rt::forward!(__alt<2, f64> as NewInPlaceT: new(p1: in_place_t) -> Self = __alt::<2, f64>::from_2);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2<const DESTRUCTIBLE_TRAIT: i32, const INDEX: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTriviallyAvailable<T, const INDEX: usize, _Types0> {
    pub __tail: T,
    pub _of: std::marker::PhantomData<_Types0>,
}

impl<T: Copy, const INDEX: usize, _Types0: Copy> UnionTriviallyAvailable<T, INDEX, _Types0> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<INDEX, _Types0> { &raw const self.__tail as *mut __alt<INDEX, _Types0> }
}

pub type UnionI8 = UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, ElementOfImplCorpusType, 2>, 0, i8>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0<T, _Types1, _Types0> {
    pub __tail: UnionTriviallyAvailable<T, 1, _Types1>,
    pub _of: std::marker::PhantomData<(_Types1, _Types0)>,
}

impl<T: Copy, _Types1: Copy, _Types0: Copy> __union_0<T, _Types1, _Types0> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, _Types0> { &raw const self.__tail as *mut __alt<0, _Types0> }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union<const INDEX: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub __head: __alt<INDEX, _Types0>,
    pub _of: std::marker::PhantomData<_Types1>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __union<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionTriviallyAvailable_2<N, _Types1, M> {
        &raw const self.__head as *mut UnionTriviallyAvailable_2<N, _Types1, M>
    }
}

pub type UnionElementOfImplCorpusTypeI32 = __union<0, ElementOfImplCorpusType, i32, 1, 2>;

pub type UnionElementOfImplCorpusTypeU32 = __union<0, ElementOfImplCorpusType, u32, 1, 2>;

#[cfg(feature = "unittests")]
pub type UnionExitCodeT = __union<0, ExitCodeT, SignalT, 1, 2>;

pub type UnionI32TriviallyAvailable = __union<0, i32, pair<Register, ValueKind>, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionMonostateTriviallyAvailable {
    pub __dummy: i8,
}

impl UnionMonostateTriviallyAvailable {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, monostate> { &raw const self.__dummy as *mut __alt<0, monostate> }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionCompareOperationHint {
        &raw const self.__dummy as *mut UnionCompareOperationHint
    }
}

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeTuple0 =
    UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, tuple::TupleElementOfImplCorpusTypeVariant, 2>, 0, tuple_1_4>;

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeVariant =
    __union<0, TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_4>, 1, 2>;

pub type UnionBool = UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, Err<TemporalError>, 2>, 0, Ok<bool>>;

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
    pub unsafe fn __tail(&self) -> *mut UnionTriviallyAvailable_2<1, Err<TemporalError>, 2> {
        &raw const self.bytes as *mut UnionTriviallyAvailable_2<1, Err<TemporalError>, 2>
    }
}

pub type UnionI8Ok = UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, Err<TemporalError>, 2>, 0, Ok<i8>>;

pub type UnionTimeZone = UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, Err<TemporalError>, 2>, 0, Ok<TimeZone>>;

pub type UnionWasmModuleObject = __union<0, Local<WasmModuleObject>, Local<Value>, 1, 2>;

pub type UnionPageIterator = __union<0, PageIterator, LargePageIterator, 1, 2>;

pub type UnionZone = __union<0, *mut Zone, *mut AccountingAllocator, 1, 2>;

pub type UnionOptionMatchWildcardChangeOpAssumption = __union_0<
    UnionTriviallyAvailable_2<2, *mut ChangeOpAssumption, 3>,
    ChangeOpAssumption,
    OptionMatchWildcard<ChangeOpAssumption>,
>;

pub type UnionOptionMatchWildcardChangeOpKind =
    __union_0<UnionTriviallyAvailable_2<2, *mut ChangeOpKind, 3>, ChangeOpKind, OptionMatchWildcard<ChangeOpKind>>;

pub type UnionOptionMatchWildcardRegisterRepresentation = __union_0<
    UnionTriviallyAvailable_2<2, *mut RegisterRepresentation, 3>,
    RegisterRepresentation,
    OptionMatchWildcard<RegisterRepresentation>,
>;

pub type UnionOptionMatchWildcardWordBinopOpKind = __union_0<
    UnionTriviallyAvailable_2<2, *mut WordBinopOpKind, 3>,
    WordBinopOpKind,
    OptionMatchWildcard<WordBinopOpKind>,
>;

pub type UnionOptionMatchWildcardWordRepresentation = __union_0<
    UnionTriviallyAvailable_2<2, *mut WordRepresentation, 3>,
    WordRepresentation,
    OptionMatchWildcard<WordRepresentation>,
>;

pub type UnionValueMatchWildcard =
    __union_0<UnionTriviallyAvailable_2<2, *mut OpIndex, 3>, OpIndex, ValueMatchWildcardWord>;

pub type UnionFlag = __union<0, Flag, Flag, 1, 2>;

pub type UnionGenericKind = __union<0, GenericKind, u32, 1, 2>;

#[cfg(feature = "testing")]
pub type UnionWasmValuePrintSymbol = __union<0, WasmValue, PrintSymbol, 1, 2>;

pub type UnionWasmValueMessageTemplate = __union<0, WasmValue, MessageTemplate, 1, 2>;

#[cfg(feature = "unittests")]
pub type UnionNumType = UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, RefType, 2>, 0, NumType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTriviallyAvailable_2<const INDEX: usize, _Types0, const N: usize> {
    pub __head: __alt<INDEX, _Types0>,
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionTriviallyAvailable_2<INDEX, _Types0, N> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2<{ trait_::TRIVIALLY_AVAILABLE }, N> {
        &raw const self.__head as *mut __union_0_2<{ trait_::TRIVIALLY_AVAILABLE }, N>
    }
}

pub trait NewInPlaceIndexTPrintSymbol<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self;
}

pub type UnionRegister = UnionTriviallyAvailable_2<1, pair<Register, ValueKind>, 2>;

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

pub type UnionTimedHistogramUpdate = __union<1, TimedHistogramUpdate, StatsCounterUpdate, 2, 3>;

pub type UnionChangeOpAssumption =
    UnionTriviallyAvailable<UnionTriviallyAvailable_2<2, *mut ChangeOpAssumption, 3>, 1, ChangeOpAssumption>;

pub type UnionChangeOpKind =
    UnionTriviallyAvailable<UnionTriviallyAvailable_2<2, *mut ChangeOpKind, 3>, 1, ChangeOpKind>;

pub type UnionOpIndex = UnionTriviallyAvailable<UnionTriviallyAvailable_2<2, *mut OpIndex, 3>, 1, OpIndex>;

pub type UnionRegisterRepresentation =
    UnionTriviallyAvailable<UnionTriviallyAvailable_2<2, *mut RegisterRepresentation, 3>, 1, RegisterRepresentation>;

pub type UnionWordBinopOpKind =
    UnionTriviallyAvailable<UnionTriviallyAvailable_2<2, *mut WordBinopOpKind, 3>, 1, WordBinopOpKind>;

pub type UnionWordRepresentation =
    UnionTriviallyAvailable<UnionTriviallyAvailable_2<2, *mut WordRepresentation, 3>, 1, WordRepresentation>;

pub type UnionElementOfImplCorpusTypeTuple2 =
    UnionTriviallyAvailable_2<2, tuple_13<ElementOfImplCorpusType, u8, bool>, 3>;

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
    pub unsafe fn __tail(&self) -> *mut __union_0_2<{ trait_::TRIVIALLY_AVAILABLE }, 3> {
        &raw const self.__dummy as *mut __union_0_2<{ trait_::TRIVIALLY_AVAILABLE }, 3>
    }
}

pub type UnionOpIndexPtrF32 = __union<2, *mut OpIndex, f32, 3, 4>;

pub type UnionOpIndexPtrU32 = __union<2, *mut OpIndex, u32, 3, 4>;

pub type UnionOpIndexPtrUsize = __union<2, *mut OpIndex, usize, 3, 4>;

impl<U: Copy, V: Copy, T: Copy, const INDEX: usize, _Types0: Copy> NewWithInPlaceIndexTAndArgs<1, U, V>
    for UnionTriviallyAvailable<T, INDEX, _Types0>
where
    T: NewInPlaceIndexTPrintSymbol<U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: U) -> Self {
        UnionTriviallyAvailable::<T, INDEX, _Types0>::new::<U, V>(p1, __args)
    }
}

impl<_Types0: Copy, T: Copy, const N: usize, _Types1: Copy, const M: usize, const INDEX: usize>
    NewWithIsolate<in_place_index_t<0>, _Types0, T>
    for UnionTriviallyAvailable<UnionTriviallyAvailable_2<N, _Types1, M>, INDEX, _Types0>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        UnionTriviallyAvailable::<UnionTriviallyAvailable_2<N, _Types1, M>, INDEX, _Types0>::new_2(p1, __args)
    }
}

impl<_Types1: Copy, T: Copy, _Types2: Copy, _Types0: Copy> NewWithInPlaceIndexTAndArgs<1, _Types1, T>
    for __union_0<UnionTriviallyAvailable_2<2, _Types2, 3>, _Types1, _Types0>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        __union_0::<UnionTriviallyAvailable_2<2, _Types2, 3>, _Types1, _Types0>::new_copy(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType> as NewWithInPlaceIndexTAndArgs<2, *mut tuple_13<ElementOfImplCorpusType, u8, bool>, tuple_13<ElementOfImplCorpusType, u8, bool>>: new(p1: in_place_index_t<2>, __args: *mut tuple_13<ElementOfImplCorpusType, u8, bool>) -> Self = __union_0::<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>::new_copy_element_of_impl_corpus_type);

impl<_Types0: Copy, _Types2: Copy, _Types1: Copy> NewWithIsolate<in_place_index_t<0>, _Types0, _Types0>
    for __union_0<UnionTriviallyAvailable_2<2, _Types2, 3>, _Types1, _Types0>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        __union_0::<UnionTriviallyAvailable_2<2, _Types2, 3>, _Types1, _Types0>::new(p1, __args)
    }
}

impl<_Types1: Copy, T: Copy, const INDEX: usize, _Types0: Copy, const N: usize, const M: usize>
    NewWithInPlaceIndexTAndArgs<1, _Types1, T> for __union<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        __union::<INDEX, _Types0, _Types1, N, M>::new(p1, __args)
    }
}

impl<_Types0: Copy, T: Copy, _Types1: Copy> NewWithIsolate<in_place_index_t<0>, _Types0, T>
    for __union<0, _Types0, _Types1, 1, 2>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        __union::<0, _Types0, _Types1, 1, 2>::new_3(p1, __args)
    }
}

rt::forward!(UnionMonostateTriviallyAvailable as NewWithInPlaceIndexTAndArgs<1, CompareOperationHint, *const CompareOperationHint>: new(p1: in_place_index_t<1>, __args: CompareOperationHint) -> Self = Self::new_1);
rt::forward!(UnionMonostateTriviallyAvailable as NewWithInPlaceIndexTAndArgs<2, BinaryOperationHint, *const BinaryOperationHint>: new(p1: in_place_index_t<2>, __args: BinaryOperationHint) -> Self = Self::new_2);
rt::forward!(UnionMonostateTriviallyAvailable as NewWithIsolate<in_place_index_t<0>, monostate, monostate>: new(p1: in_place_index_t<0>, __args: monostate) -> Self = Self::new_monostate);

impl<T: Copy> NewWithInPlaceIndexTAndArgs<1, *mut Err<TemporalError>, Err<TemporalError>> for UnionOk<Ok<T>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: *mut Err<TemporalError>) -> Self {
        UnionOk::<Ok<T>>::new(p1, __args)
    }
}

impl<T: Copy> NewWithIsolate<in_place_index_t<0>, Ok<T>, Ok<T>> for UnionOk<Ok<T>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Ok<T>) -> Self { UnionOk::<Ok<T>>::new_ok(p1, __args) }
}

rt::forward!(UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate> as NewWithInPlaceIndexTAndArgs<2, *mut StatsCounterUpdate, StatsCounterUpdate>: new(p1: in_place_index_t<2>, __args: *mut StatsCounterUpdate) -> Self = UnionTriviallyAvailable::<UnionTimedHistogramUpdate, 0, HistogramUpdate>::new_stats_counter_update);

impl<U: Copy, T: Copy, _Types1: Copy, _Types0: Copy> NewWithInPlaceIndexTAndArgs<2, *mut U, *mut *mut U>
    for __union_0<T, _Types1, _Types0>
where
    T: NewInPlaceIndexTPrintSymbol<*mut U, *mut *mut U>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: *mut U) -> Self {
        __union_0::<T, _Types1, _Types0>::new_copy_ptr_ref::<U>(p1, __args)
    }
}

rt::forward!(__union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>> as NewWithInPlaceIndexTAndArgs<3, u32, *mut u32>: new(p1: in_place_index_t<3>, __args: u32) -> Self = __union_0::<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>::new_copy);

impl<_Types0: Copy, T: Copy, const INDEX: usize, const N: usize> NewInPlaceIndexTPrintSymbol<_Types0, T>
    for UnionTriviallyAvailable_2<INDEX, _Types0, N>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        UnionTriviallyAvailable_2::<INDEX, _Types0, N>::new_3(p1, __args)
    }
}

impl<T: Copy, _Types1: Copy> NewInPlaceIndexTPrintSymbol<*mut V<T>, *mut *mut V<T>>
    for __union<2, *mut OpIndex, _Types1, 3, 4>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: *mut V<T>) -> Self {
        __union::<2, *mut OpIndex, _Types1, 3, 4>::new_v::<T>(p1, __args)
    }
}

impl<T: Copy, const INDEX: usize, _Types0: Copy> UnionTriviallyAvailable<T, INDEX, _Types0> {
    #[inline]
    pub unsafe fn new<U: Copy, V: Copy>(p1: in_place_index_t<1>, __args: U) -> Self
    where
        T: NewInPlaceIndexTPrintSymbol<U, V>,
    {
        Self {
            __tail: <T as NewInPlaceIndexTPrintSymbol<U, V>>::new(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl<const N: usize, _Types1: Copy, const M: usize, const INDEX: usize, _Types0: Copy>
    UnionTriviallyAvailable<UnionTriviallyAvailable_2<N, _Types1, M>, INDEX, _Types0>
{
    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let mut this =
            Self { __tail: rt::room::<UnionTriviallyAvailable_2<N, _Types1, M>>(), _of: std::marker::PhantomData };
        *this.__head() = __alt::<INDEX, _Types0>::new(IN_PLACE, __args);
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: in_place_index_t<1>, __args: *mut _Types1) -> Self {
        Self {
            __tail: UnionTriviallyAvailable_2::<N, _Types1, M>::new(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types2: Copy, _Types1: Copy, _Types0: Copy>
    __union_0<UnionTriviallyAvailable_2<2, _Types2, 3>, _Types1, _Types0>
{
    #[inline]
    pub unsafe fn new_copy(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        Self {
            __tail: UnionTriviallyAvailable::<UnionTriviallyAvailable_2<2, _Types2, 3>, 1, _Types1>::new_2(
                IN_PLACE_INDEX_0,
                __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let mut this = Self {
            __tail: rt::room::<UnionTriviallyAvailable<UnionTriviallyAvailable_2<2, _Types2, 3>, 1, _Types1>>(),
            _of: std::marker::PhantomData,
        };
        *this.__head() = __alt::<0, _Types0>::new(IN_PLACE, __args);
        this
    }
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __union<INDEX, _Types0, _Types1, N, M>
{
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        let mut this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() = UnionTriviallyAvailable_2::<N, _Types1, M>::new_3(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        Self { __head: __alt::<INDEX, _Types0>::new_move(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl<_Types0: Copy, _Types1: Copy> __union<0, _Types0, _Types1, 1, 2> {
    #[inline]
    pub unsafe fn new_3(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        Self { __head: __alt::<0, _Types0>::new(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl UnionMonostateTriviallyAvailable {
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
        *this.__tail() = UnionTriviallyAvailable_2::<1, Err<TemporalError>, 2>::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_ok(p1: in_place_index_t<0>, __args: Ok<T>) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, Ok<T>>::new(IN_PLACE, __args);
        this
    }
}

impl<T: Copy, _Types0: Copy> UnionTriviallyAvailable<T, 0, _Types0> {
    #[inline]
    pub unsafe fn new_move_2(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        let mut this = Self { __tail: rt::room::<T>(), _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, _Types0>::new_move(IN_PLACE, __args);
        this
    }
}

impl UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate> {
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
}

impl<T: Copy, _Types1: Copy, _Types0: Copy> __union_0<T, _Types1, _Types0> {
    #[inline]
    pub unsafe fn new_copy_ptr_ref<U: Copy>(p1: in_place_index_t<2>, __args: *mut U) -> Self
    where
        T: NewInPlaceIndexTPrintSymbol<*mut U, *mut *mut U>,
    {
        Self {
            __tail: UnionTriviallyAvailable::<T, 1, _Types1>::new::<*mut U, *mut *mut U>(IN_PLACE_INDEX_1, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl UnionValueMatchWildcard {
    #[inline]
    pub unsafe fn new_copy_word(p1: in_place_index_t<2>, __args: *mut V<Word>) -> Self {
        Self { __tail: UnionOpIndex::new_word(IN_PLACE_INDEX_1, __args), _of: std::marker::PhantomData }
    }
}

impl __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>> {
    #[inline]
    pub unsafe fn new_copy(p1: in_place_index_t<3>, __args: u32) -> Self {
        Self {
            __tail: UnionTriviallyAvailable::<UnionOpIndexPtrU32, 1, OpIndex>::new_u32(IN_PLACE_INDEX_2, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionTriviallyAvailable_2<INDEX, _Types0, N> {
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
        *this.__tail() = UnionTriviallyAvailable_2::<2, StatsCounterUpdate, 3>::new(IN_PLACE_INDEX_0, __args);
        this
    }
}

impl UnionTriviallyAvailable<UnionOpIndexPtrU32, 1, OpIndex> {
    #[inline]
    pub unsafe fn new_u32(p1: in_place_index_t<2>, __args: u32) -> Self {
        Self { __tail: UnionOpIndexPtrU32::new(IN_PLACE_INDEX_1, __args), _of: std::marker::PhantomData }
    }
}

impl UnionOpIndex {
    #[inline]
    pub unsafe fn new_word(p1: in_place_index_t<1>, __args: *mut V<Word>) -> Self {
        Self {
            __tail: UnionTriviallyAvailable_2::<2, *mut OpIndex, 3>::new_2(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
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

impl<_Types1: Copy> __union<2, *mut OpIndex, _Types1, 3, 4> {
    #[inline]
    pub unsafe fn new_v<T: Copy>(p1: in_place_index_t<0>, __args: *mut V<T>) -> Self {
        Self { __head: __alt::<2, *mut OpIndex>::new_v::<T>(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl UnionTriviallyAvailable_2<2, *mut OpIndex, 3> {
    #[inline]
    pub unsafe fn new_2(p1: in_place_index_t<0>, __args: *mut V<Word>) -> Self {
        Self { __head: __alt::<2, *mut OpIndex>::new_v::<Word>(IN_PLACE, __args) }
    }
}

pub trait NewInPlaceT: Sized {
    unsafe fn new(p1: in_place_t) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable<T, const INDEX: usize, _Types0 = ElementOfImplCorpusType> {
    pub __tail: T,
    pub _of: std::marker::PhantomData<_Types0>,
}

impl<T: Copy, const INDEX: usize, _Types0: Copy> UnionAvailable<T, INDEX, _Types0> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__tail as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<INDEX, _Types0> { &raw const self.__tail as *mut __alt<INDEX, _Types0> }
}

pub type UnionI32Available = UnionAvailable<UnionAvailable_4<1, string, 2>, 0, i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable_3<const N: usize, const INDEX: usize, _Types0, T = UnionAvailable_4<1, Err<TemporalError>, 2>>
{
    pub bytes: [u64; N],
    pub _of: std::marker::PhantomData<(_Types0, T)>,
}

impl<const N: usize, const INDEX: usize, _Types0: Copy, T: Copy> UnionAvailable_3<N, INDEX, _Types0, T> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.bytes as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<INDEX, _Types0> { &raw const self.bytes as *mut __alt<INDEX, _Types0> }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut T { &raw const self.bytes as *mut T }
}

#[cfg(feature = "unittests")]
pub type UnionElementOfImplCorpusTypeList = UnionAvailable_3<
    9,
    0,
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    UnionTupleVariant,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionAvailable_2<const INDEX: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub __head: __alt<INDEX, _Types0>,
    pub _of: std::marker::PhantomData<_Types1>,
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionAvailable_2<INDEX, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionAvailable_4<N, _Types1, M> {
        &raw const self.__head as *mut UnionAvailable_4<N, _Types1, M>
    }
}

#[cfg(feature = "unittests")]
pub type UnionTupleList = UnionAvailable_2<0, TupleVariant, TupleVariant, 1, 2>;

pub type UnionDuration = UnionAvailable_3<4, 0, Ok<unique_ptr<Duration, default_delete<Duration>>>>;

pub type UnionInstant = UnionAvailable_3<4, 0, Ok<unique_ptr<Instant, default_delete<Instant>>>>;

pub type UnionParsedDate = UnionAvailable_3<4, 0, Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>>>;

pub type UnionParsedDateTime = UnionAvailable_3<4, 0, Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>>;

pub type UnionParsedZonedDateTime =
    UnionAvailable_3<4, 0, Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>>;

pub type UnionPlainDate = UnionAvailable_3<4, 0, Ok<unique_ptr<PlainDate, default_delete<PlainDate>>>>;

pub type UnionPlainDateTime = UnionAvailable_3<4, 0, Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>>;

pub type UnionPlainMonthDay = UnionAvailable_3<4, 0, Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>>;

pub type UnionPlainTime = UnionAvailable_3<4, 0, Ok<unique_ptr<PlainTime, default_delete<PlainTime>>>>;

pub type UnionPlainYearMonth = UnionAvailable_3<4, 0, Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionProvider {
    pub __head: AltProvider,
}

impl UnionProvider {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionMonostateErr { &raw const self.__head as *mut UnionMonostateErr }
}

pub type UnionZonedDateTime = UnionAvailable_3<4, 0, Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1<_Types0, _Types1, _Types2> {
    pub __head: __alt<1, _Types0>,
    pub _of: std::marker::PhantomData<(_Types1, _Types2)>,
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> __union_1<_Types0, _Types1, _Types2> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut UnionAvailable_2<2, _Types1, _Types2, 3, 4> {
        &raw const self.__head as *mut UnionAvailable_2<2, _Types1, _Types2, 3, 4>
    }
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
pub struct UnionAvailable_4<const INDEX: usize, _Types0, const N: usize> {
    pub __head: __alt<INDEX, _Types0>,
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionAvailable_4<INDEX, _Types0, N> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const self.__head as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2<{ trait_::AVAILABLE }, N> {
        &raw const self.__head as *mut __union_0_2<{ trait_::AVAILABLE }, N>
    }
}

pub trait NewInPlaceIndexTString<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self;
}

#[cfg(feature = "unittests")]
pub type UnionCopyableAnyList = UnionAvailable_2<
    1,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    2,
    3,
>;

#[cfg(feature = "unittests")]
pub type UnionTupleVariant = UnionAvailable<
    UnionAvailable_4<2, TupleElementOfImplCorpusTypeTuple, 3>,
    1,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub trait NewInPlaceIndexTTuple<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<1>, __args: T) -> UnionTupleVariant;
}

#[cfg(feature = "unittests")]
pub type UnionRegexpDFAEdge =
    UnionAvailable_2<1, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, vector<ASTNode, allocator<ASTNode>>, 2, 3>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionMonostateErr {
    pub __dummy: i8,
}

impl UnionMonostateErr {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<1, Err<monostate>> {
        &raw const self.__dummy as *mut __alt<1, Err<monostate>>
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2<{ trait_::AVAILABLE }, 2> {
        &raw const self.__dummy as *mut __union_0_2<{ trait_::AVAILABLE }, 2>
    }
}

#[cfg(feature = "unittests")]
pub trait NewInPlaceIndexTIrObject<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<3>, __args: T) -> UnionUsize;
}

#[cfg(feature = "unittests")]
pub type UnionStructType = UnionAvailable_3<4, 1, StructType, UnionAvailable_4<2, ArrayType, 3>>;

#[cfg(feature = "unittests")]
pub type UnionCopyableAny2 = UnionAvailable_2<2, CopyableAny, CopyableAny, 3, 4>;

#[cfg(feature = "unittests")]
pub type UnionI8TupleU8 = UnionAvailable_2<2, list<TupleI8, allocator<TupleI8>>, vector<u8, allocator<u8>>, 3, 4>;

#[cfg(feature = "unittests")]
pub type UnionI8TupleU16 = UnionAvailable_2<2, list<TupleI8, allocator<TupleI8>>, vector<u16, allocator<u16>>, 3, 4>;

#[cfg(feature = "unittests")]
pub type UnionStringTuple = UnionAvailable_4<
    2,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    3,
>;

#[cfg(feature = "unittests")]
pub type UnionASTNode = UnionAvailable_4<2, vector<ASTNode, allocator<ASTNode>>, 3>;

#[cfg(feature = "unittests")]
pub type UnionStringBasicString = UnionAvailable_2<3, string, vector<IRObject, allocator<IRObject>>, 4, 5>;

pub type UnionU8 = UnionAvailable_4<3, vector<u8, allocator<u8>>, 4>;

pub type UnionU16 = UnionAvailable_4<3, vector<u16, allocator<u16>>, 4>;

#[cfg(feature = "unittests")]
pub type UnionIRObject = UnionAvailable_4<4, vector<IRObject, allocator<IRObject>>, 5>;

#[cfg(feature = "unittests")]
rt::forward!(UnionCopyableAny0 as New: new(p1: __valueless_t) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> NewWithInPlaceIndexTAndArgs<1, T, U> for UnionCopyableAny0
where
    CopyableAny: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: T) -> Self {
        UnionCopyableAny0::new_in_place_index_t::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> NewWithInPlaceIndexTAndArgs<2, T, U> for UnionCopyableAny0
where
    CopyableAny: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: T) -> Self {
        UnionCopyableAny0::new_in_place_index_t_2::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> NewWithInPlaceIndexTAndArgs<3, T, U> for UnionCopyableAny0
where
    CopyableAny: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: T) -> Self {
        UnionCopyableAny0::new_in_place_index_t_3::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> NewWithIsolate<in_place_index_t<0>, T, U> for UnionCopyableAny0
where
    CopyableAny: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self {
        UnionCopyableAny0::new_in_place_index_t_copyable_any::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionCopyableAny0 as Destroy: destroy(this: *mut Self) = Self::destroy);

impl<T: Copy, _Types0: Copy> New for UnionAvailable<T, 0, _Types0> {
    #[inline(always)]
    unsafe fn new(p1: __valueless_t) -> Self { UnionAvailable::<T, 0, _Types0>::new(p1) }
}

impl<U: Copy, V: Copy, T: Copy, _Types0: Copy> ConstructWithInPlaceIndexT<1, U, V> for UnionAvailable<T, 0, _Types0>
where
    T: ConstructWithInPlaceIndexTList<U, V>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: U) {
        UnionAvailable::<T, 0, _Types0>::construct_1::<U, V>(this, p1, __args)
    }
}

impl<U: Copy, V: Copy, T: Copy, _Types0: Copy> ConstructWithInPlaceIndexT<2, U, V> for UnionAvailable<T, 0, _Types0>
where
    T: ConstructWithInPlaceIndexT<1, U, V>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: U) {
        UnionAvailable::<T, 0, _Types0>::construct::<U, V>(this, p1, __args)
    }
}

impl<T: Copy, _Types0: Copy> Destroy for UnionAvailable<T, 0, _Types0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnionAvailable::<T, 0, _Types0>::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionAvailable<UnionI8VariantU8, 0> as NewWithInPlaceIndexTAndArgs<3, *const vector<u8, allocator<u8>>, *const vector<u8, allocator<u8>>>: new(p1: in_place_index_t<3>, __args: *const vector<u8, allocator<u8>>) -> Self = <UnionAvailable<UnionI8VariantU8, 0>>::new_in_place_index_t_u8);

#[cfg(feature = "unittests")]
impl<T: Copy> NewWithInPlaceIndexTAndArgs<3, *mut vector<T, allocator<T>>, vector<T, allocator<T>>>
    for UnionAvailable<
        __union_1<
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        0,
    >
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: *mut vector<T, allocator<T>>) -> Self {
        <UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >>::new_in_place_index_t_vector(p1, __args)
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

#[cfg(feature = "unittests")]
rt::forward!(UnionAvailable<UnionI8VariantU16, 0> as NewWithInPlaceIndexTAndArgs<3, *const vector<u16, allocator<u16>>, *const vector<u16, allocator<u16>>>: new(p1: in_place_index_t<3>, __args: *const vector<u16, allocator<u16>>) -> Self = <UnionAvailable<UnionI8VariantU16, 0>>::new_in_place_index_t_u16);

impl<U: Copy, V: Copy, T: Copy, const INDEX: usize, _Types0: Copy> NewWithInPlaceIndexTAndArgs<1, U, V>
    for UnionAvailable<T, INDEX, _Types0>
where
    T: NewInPlaceIndexTString<U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: U) -> Self {
        UnionAvailable::<T, INDEX, _Types0>::new_in_place_index_t_2::<U, V>(p1, __args)
    }
}

impl<T: Copy, const INDEX: usize, _Types0: Copy> NewWithZone<in_place_index_t<0>, (), false, (), (), false>
    for UnionAvailable<T, INDEX, _Types0>
where
    __alt<INDEX, _Types0>: NewInPlaceT,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>) -> Self { UnionAvailable::<T, INDEX, _Types0>::from_in_place_index_t(p1) }
}

impl<
    U: Copy,
    T: Copy,
    const N: usize,
    _Types1: Copy,
    T_2: Copy,
    const M: usize,
    const K: usize,
    const INDEX: usize,
    _Types0: Copy,
> NewWithInPlaceIndexTAndArgs<2, U, T>
    for UnionAvailable<UnionAvailable_2<N, _Types1, vector<T_2, allocator<T_2>>, M, K>, INDEX, _Types0>
where
    vector<T_2, allocator<T_2>>: NewWithZone<U, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: U) -> Self {
        UnionAvailable::<UnionAvailable_2<N, _Types1, vector<T_2, allocator<T_2>>, M, K>, INDEX, _Types0>::new_in_place_index_t_2_2::<U>(p1, __args)
    }
}

impl<const N: usize, _Types1: Copy, T: Copy, const M: usize, const K: usize, const INDEX: usize, _Types0: Copy>
    NewWithInPlaceIndexT<2>
    for UnionAvailable<UnionAvailable_2<N, _Types1, vector<T, allocator<T>>, M, K>, INDEX, _Types0>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>) -> Self {
        UnionAvailable::<UnionAvailable_2<N, _Types1, vector<T, allocator<T>>, M, K>, INDEX, _Types0>::from_in_place_index_t_as(p1)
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
impl<T: Copy, _Args0: Copy> NewWithInPlaceIndexTAndArgs<3, T, _Args0> for UnionMonostateAvailable
where
    string: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: T) -> Self {
        UnionMonostateAvailable::new_in_place_index_t_3::<T, _Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionMonostateAvailable as NewWithInPlaceIndexT<3>: new(p1: in_place_index_t<3>) -> Self = Self::from_in_place_index_t_as_3);

#[cfg(feature = "unittests")]
impl<T: Copy, _Args0: Copy> NewWithInPlaceIndexTAndArgs<4, T, _Args0> for UnionMonostateAvailable
where
    UnionUsize: NewInPlaceIndexTIrObject<T, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<4>, __args: T) -> Self {
        UnionMonostateAvailable::new_in_place_index_t_4::<T, _Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionMonostateAvailable as NewWithInPlaceIndexT<4>: new(p1: in_place_index_t<4>) -> Self = Self::from_in_place_index_t_as_4);
#[cfg(feature = "unittests")]
rt::forward!(UnionMonostateAvailable as NewWithZone<in_place_index_t<0>, (), false, (), (), false>: new(p1: in_place_index_t<0>) -> Self = Self::from_in_place_index_t);

#[cfg(feature = "unittests")]
impl<T: Copy> NewWithIsolate<in_place_index_t<0>, monostate, T> for UnionMonostateAvailable {
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: monostate) -> Self {
        UnionMonostateAvailable::new_in_place_index_t_monostate(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionMonostateAvailable as Destroy: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(UnionElementOfImplCorpusTypeList as New: new(p1: __valueless_t) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ConstructWithInPlaceIndexT<1, T, U> for UnionElementOfImplCorpusTypeList
where
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>:
        ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: T) {
        UnionElementOfImplCorpusTypeList::construct::<T>(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Args0: Copy> NewWithInPlaceIndexTAndArgs<2, T, _Args0> for UnionElementOfImplCorpusTypeList
where
    UnionTupleVariant: NewInPlaceIndexTTuple<T, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: T) -> Self {
        UnionElementOfImplCorpusTypeList::new_in_place_index_t::<T, _Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ConstructWithInPlaceIndexTList<T, U> for UnionElementOfImplCorpusTypeList
where
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>:
        ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>, __args: T) {
        UnionElementOfImplCorpusTypeList::construct_element_of_impl_corpus_type::<T>(this, p1, __args)
    }
}

impl<const N: usize, _Types0: Copy, T: Copy> Destroy for UnionAvailable_3<N, 0, _Types0, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnionAvailable_3::<N, 0, _Types0, T>::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionTupleList as New: new(p1: __valueless_t) -> Self = Self::new);

impl<T: Copy, U: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    ConstructWithInPlaceIndexT<1, T, U> for UnionAvailable_2<INDEX, _Types0, _Types1, N, M>
where
    _Types1: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: T) {
        UnionAvailable_2::<INDEX, _Types0, _Types1, N, M>::construct::<T>(this, p1, __args)
    }
}

impl<T: Copy, U: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    ConstructWithInPlaceIndexTList<T, U> for UnionAvailable_2<INDEX, _Types0, _Types1, N, M>
where
    _Types0: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>, __args: T) {
        UnionAvailable_2::<INDEX, _Types0, _Types1, N, M>::construct_2::<T>(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionTupleList as Destroy: destroy(this: *mut Self) = Self::destroy);

impl<_Types1: Copy, const INDEX: usize, _Types0: Copy, const N: usize, const M: usize>
    NewWithInPlaceIndexTAndArgs<1, *mut _Types1, _Types1>
    for UnionAvailable_3<4, INDEX, _Types0, UnionAvailable_4<N, _Types1, M>>
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: *mut _Types1) -> Self {
        UnionAvailable_3::<4, INDEX, _Types0, UnionAvailable_4<N, _Types1, M>>::new_in_place_index_t(p1, __args)
    }
}

impl<T: Copy, U: Copy, const INDEX: usize, _Types0: Copy, const N: usize, _Types1: Copy, const M: usize>
    NewWithIsolate<in_place_index_t<0>, T, U> for UnionAvailable_3<4, INDEX, _Types0, UnionAvailable_4<N, _Types1, M>>
where
    _Types0: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self {
        UnionAvailable_3::<4, INDEX, _Types0, UnionAvailable_4<N, _Types1, M>>::new_in_place_index_t_2::<T>(p1, __args)
    }
}

rt::forward!(UnionProvider as NewWithInPlaceIndexTAndArgs<1, Err<monostate>, Err<monostate>>: new(p1: in_place_index_t<1>, __args: Err<monostate>) -> Self = Self::new);
rt::forward!(UnionProvider as NewWithIsolate<in_place_index_t<0>, *mut Ok<unique_ptr<Provider, default_delete<Provider>>>, Ok<unique_ptr<Provider, default_delete<Provider>>>>: new(p1: in_place_index_t<0>, __args: *mut Ok<unique_ptr<Provider, default_delete<Provider>>>) -> Self = Self::new_provider);
rt::forward!(UnionProvider as Destroy: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(UnionFunctionType as New: new(p1: __valueless_t) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> NewWithInPlaceIndexTAndArgs<1, T, U> for UnionFunctionType
where
    StructType: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: T) -> Self {
        UnionFunctionType::new_in_place_index_t::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Args0: Copy> NewWithInPlaceIndexTAndArgs<2, T, _Args0> for UnionFunctionType
where
    UnionStructType: NewWithInPlaceIndexTAndArgs<1, T, _Args0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: T) -> Self {
        UnionFunctionType::new_in_place_index_t_2::<T, _Args0>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> NewWithIsolate<in_place_index_t<0>, T, U> for UnionFunctionType
where
    FunctionType: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self {
        UnionFunctionType::new_in_place_index_t_function_type::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionFunctionType as Destroy: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, T_2: Copy> ConstructWithInPlaceIndexT<1, U, T>
    for __union_1<
        list<TupleI8Variant, allocator<TupleI8Variant>>,
        list<TupleI8, allocator<TupleI8>>,
        vector<T_2, allocator<T_2>>,
    >
where
    list<TupleI8, allocator<TupleI8>>: ConstructMove<U, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: U) {
        __union_1::<
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T_2, allocator<T_2>>,
        >::construct::<U>(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, T_2: Copy> ConstructWithInPlaceIndexTList<U, T>
    for __union_1<
        list<TupleI8Variant, allocator<TupleI8Variant>>,
        list<TupleI8, allocator<TupleI8>>,
        vector<T_2, allocator<T_2>>,
    >
where
    list<TupleI8Variant, allocator<TupleI8Variant>>: ConstructMove<U, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>, __args: U) {
        __union_1::<
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T_2, allocator<T_2>>,
        >::construct_i8::<U>(this, p1, __args)
    }
}

impl<T: Copy, U: Copy, const INDEX: usize, _Types0: Copy, const N: usize> NewInPlaceIndexTString<T, U>
    for UnionAvailable_4<INDEX, _Types0, N>
where
    _Types0: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self {
        UnionAvailable_4::<INDEX, _Types0, N>::with_args::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionTupleVariant as NewInPlaceIndexTTuple<*const TupleElementOfImplCorpusTypeTuple, *const TupleElementOfImplCorpusTypeTuple>: new(p1: in_place_index_t<1>, __args: *const TupleElementOfImplCorpusTypeTuple) -> Self = Self::new_in_place_index_t_tuple);
#[cfg(feature = "unittests")]
rt::forward!(UnionTupleVariant as NewInPlaceIndexTTuple<*mut TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeTuple>: new(p1: in_place_index_t<1>, __args: *mut TupleElementOfImplCorpusTypeTuple) -> Self = Self::new_in_place_index_t_element_of_impl_corpus_type);

impl<T: Copy, U: Copy, const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    NewInPlaceIndexTString<T, U> for UnionAvailable_2<INDEX, _Types0, _Types1, N, M>
where
    _Types0: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: T) -> Self {
        UnionAvailable_2::<INDEX, _Types0, _Types1, N, M>::new_in_place_index_t_2::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnionUsize as NewInPlaceIndexTIrObject<*const vector<IRObject, allocator<IRObject>>, *const vector<IRObject, allocator<IRObject>>>: new(p1: in_place_index_t<3>, __args: *const vector<IRObject, allocator<IRObject>>) -> Self = Self::with_args_3);
#[cfg(feature = "unittests")]
rt::forward!(UnionUsize as NewInPlaceIndexTIrObject<*mut vector<IRObject, allocator<IRObject>>, vector<IRObject, allocator<IRObject>>>: new(p1: in_place_index_t<3>, __args: *mut vector<IRObject, allocator<IRObject>>) -> Self = Self::with_args_3_move);
#[cfg(feature = "unittests")]
rt::forward!(UnionStructType as NewWithInPlaceIndexTAndArgs<1, *const ArrayType, *const ArrayType>: new(p1: in_place_index_t<1>, __args: *const ArrayType) -> Self = Self::new_in_place_index_t_array_type);

#[cfg(feature = "unittests")]
impl UnionCopyableAny0 {
    #[inline]
    pub unsafe fn new_in_place_index_t<T: Copy>(p1: in_place_index_t<1>, __args: T) -> Self
    where
        CopyableAny: NewWithZone<T, (), false, (), (), false>,
    {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() =
            __union_1::<CopyableAny, CopyableAny, CopyableAny>::new_copyable_any_2::<T>(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2<T: Copy>(p1: in_place_index_t<2>, __args: T) -> Self
    where
        CopyableAny: NewWithZone<T, (), false, (), (), false>,
    {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() =
            __union_1::<CopyableAny, CopyableAny, CopyableAny>::new_copyable_any::<T>(IN_PLACE_INDEX_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3<T: Copy>(p1: in_place_index_t<3>, __args: T) -> Self
    where
        CopyableAny: NewWithZone<T, (), false, (), (), false>,
    {
        let mut this = Self { __head: rt::room!(__alt<0, CopyableAny>) };
        *this.__tail() = __union_1::<CopyableAny, CopyableAny, CopyableAny>::new::<T>(IN_PLACE_INDEX_2, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        CopyableAny: NewWithZone<T, (), false, (), (), false>,
    {
        Self { __head: __alt::<0, CopyableAny>::new_2::<T>(IN_PLACE, __args) }
    }
}

impl<T: Copy, _Types0: Copy> UnionAvailable<T, 0, _Types0> {
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self { __tail: rt::room::<T>(), _of: std::marker::PhantomData };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn construct_1<U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: U)
    where
        T: ConstructWithInPlaceIndexTList<U, V>,
    {
        <T as ConstructWithInPlaceIndexTList<U, V>>::construct(&raw mut (*this).__tail, IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy>(this: *mut Self, p1: in_place_index_t<2>, __args: U)
    where
        T: ConstructWithInPlaceIndexT<1, U, V>,
    {
        <T as ConstructWithInPlaceIndexT<1, U, V>>::construct(&raw mut (*this).__tail, IN_PLACE_INDEX_1, __args);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[cfg(feature = "unittests")]
impl UnionAvailable<UnionCopyableAnyList, 0, CopyableAny> {
    #[inline]
    pub unsafe fn new_in_place_index_t_copyable_any<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        CopyableAny: NewWithZone<T, (), false, (), (), false>,
    {
        let mut this = Self { __tail: rt::room!(UnionCopyableAnyList), _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, CopyableAny>::new_2::<T>(IN_PLACE, __args);
        this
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
    pub unsafe fn new_in_place_index_t_vector(p1: in_place_index_t<3>, __args: *mut vector<T, allocator<T>>) -> Self {
        Self {
            __tail: __union_1::<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >::new::<*mut vector<T, allocator<T>>>(IN_PLACE_INDEX_2, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, const INDEX: usize, _Types0: Copy> UnionAvailable<T, INDEX, _Types0> {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let mut this = Self { __tail: rt::room::<T>(), _of: std::marker::PhantomData };
        *this.__head() = __alt::<INDEX, _Types0>::new(IN_PLACE, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2<U: Copy, V: Copy>(p1: in_place_index_t<1>, __args: U) -> Self
    where
        T: NewInPlaceIndexTString<U, V>,
    {
        Self {
            __tail: <T as NewInPlaceIndexTString<U, V>>::new(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<0>) -> Self
    where
        __alt<INDEX, _Types0>: NewInPlaceT,
    {
        let mut this = Self { __tail: rt::room::<T>(), _of: std::marker::PhantomData };
        *this.__head() = <__alt<INDEX, _Types0> as NewInPlaceT>::new(IN_PLACE);
        this
    }
}

impl<const N: usize, _Types1: Copy, T: Copy, const M: usize, const K: usize, const INDEX: usize, _Types0: Copy>
    UnionAvailable<UnionAvailable_2<N, _Types1, vector<T, allocator<T>>, M, K>, INDEX, _Types0>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_in_place_index_t_vector(p1: in_place_index_t<2>, __args: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        T: ConstructMove<*const T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self {
            __tail: UnionAvailable_2::<N, _Types1, vector<T, allocator<T>>, M, K>::new_in_place_index_t_vector(
                IN_PLACE_INDEX_1,
                __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_2<U: Copy>(p1: in_place_index_t<2>, __args: U) -> Self
    where
        vector<T, allocator<T>>: NewWithZone<U, (), false, (), (), false>,
    {
        Self {
            __tail: UnionAvailable_2::<N, _Types1, vector<T, allocator<T>>, M, K>::new_in_place_index_t::<U>(
                IN_PLACE_INDEX_1,
                __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_as(p1: in_place_index_t<2>) -> Self {
        Self {
            __tail: UnionAvailable_2::<N, _Types1, vector<T, allocator<T>>, M, K>::from_in_place_index_t_1(
                IN_PLACE_INDEX_1,
            ),
            _of: std::marker::PhantomData,
        }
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
    pub unsafe fn new_in_place_index_t_3<T: Copy, _Args0: Copy>(p1: in_place_index_t<3>, __args: T) -> Self
    where
        string: NewWithZone<T, (), false, (), (), false>,
    {
        Self { __tail: UnionUsize::with_args_2::<T, _Args0>(IN_PLACE_INDEX_2, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_4<T: Copy, _Args0: Copy>(p1: in_place_index_t<4>, __args: T) -> Self
    where
        UnionUsize: NewInPlaceIndexTIrObject<T, _Args0>,
    {
        Self { __tail: <UnionUsize as NewInPlaceIndexTIrObject<T, _Args0>>::new(IN_PLACE_INDEX_3, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_monostate(p1: in_place_index_t<0>, __args: monostate) -> Self {
        let mut this = Self { __tail: rt::room!(UnionUsize) };
        *this.__head() = __alt::<0, monostate>::new(IN_PLACE, __args);
        this
    }
}

#[cfg(feature = "unittests")]
impl UnionElementOfImplCorpusTypeList {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: T)
    where
        TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        UnionTupleVariant::construct_variant::<T>((*this).__tail(), IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t<T: Copy, _Args0: Copy>(p1: in_place_index_t<2>, __args: T) -> Self
    where
        UnionTupleVariant: NewInPlaceIndexTTuple<T, _Args0>,
    {
        let mut this = Self { bytes: [0; 9], _of: std::marker::PhantomData };
        *this.__tail() = <UnionTupleVariant as NewInPlaceIndexTTuple<T, _Args0>>::new(IN_PLACE_INDEX_1, __args);
        this
    }

    #[inline]
    pub unsafe fn construct_element_of_impl_corpus_type<T: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: T)
    where
        TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>:
            ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        AltElementOfImplCorpusTypeVariant::construct::<T>((*this).__head(), IN_PLACE, __args);
    }
}

impl<const N: usize, _Types0: Copy, T: Copy> UnionAvailable_3<N, 0, _Types0, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl<const INDEX: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    UnionAvailable_2<INDEX, _Types0, _Types1, N, M>
{
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: T)
    where
        _Types1: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        UnionAvailable_4::<N, _Types1, M>::construct::<T>((*this).__tail(), IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_2<T: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: T)
    where
        _Types0: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __alt::<INDEX, _Types0>::construct::<T>(&raw mut (*this).__head, IN_PLACE, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t<T: Copy>(p1: in_place_index_t<1>, __args: T) -> Self
    where
        _Types1: NewWithZone<T, (), false, (), (), false>,
    {
        let mut this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() = UnionAvailable_4::<N, _Types1, M>::with_args::<T>(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        _Types0: NewWithZone<T, (), false, (), (), false>,
    {
        Self { __head: __alt::<INDEX, _Types0>::new_2::<T>(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl<const INDEX: usize, _Types0: Copy, const N: usize, _Types1: Copy, const M: usize>
    UnionAvailable_3<4, INDEX, _Types0, UnionAvailable_4<N, _Types1, M>>
{
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<1>, __args: *mut _Types1) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__tail() = UnionAvailable_4::<N, _Types1, M>::with_args_move(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        _Types0: NewWithZone<T, (), false, (), (), false>,
    {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__head() = __alt::<INDEX, _Types0>::new_2::<T>(IN_PLACE, __args);
        this
    }
}

impl UnionProvider {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<1>, __args: Err<monostate>) -> Self {
        let mut this = Self { __head: rt::room!(AltProvider) };
        *this.__tail() = UnionMonostateErr::new(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_provider(
        p1: in_place_index_t<0>,
        __args: *mut Ok<unique_ptr<Provider, default_delete<Provider>>>,
    ) -> Self {
        Self { __head: AltProvider::new_2::<*mut Ok<unique_ptr<Provider, default_delete<Provider>>>>(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[cfg(feature = "unittests")]
impl UnionFunctionType {
    #[inline]
    pub unsafe fn new_in_place_index_t<T: Copy>(p1: in_place_index_t<1>, __args: T) -> Self
    where
        StructType: NewWithZone<T, (), false, (), (), false>,
    {
        let mut this = Self { __head: rt::room!(__alt<0, FunctionType>) };
        *this.__tail() = UnionStructType::new_in_place_index_t_2::<T>(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2<T: Copy, _Args0: Copy>(p1: in_place_index_t<2>, __args: T) -> Self
    where
        UnionStructType: NewWithInPlaceIndexTAndArgs<1, T, _Args0>,
    {
        let mut this = Self { __head: rt::room!(__alt<0, FunctionType>) };
        *this.__tail() = <UnionStructType as NewWithInPlaceIndexTAndArgs<1, T, _Args0>>::new(IN_PLACE_INDEX_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_function_type<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        FunctionType: NewWithZone<T, (), false, (), (), false>,
    {
        Self { __head: __alt::<0, FunctionType>::new_2::<T>(IN_PLACE, __args) }
    }
}

#[cfg(feature = "unittests")]
impl __union_1<CopyableAny, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn new_copyable_any<T: Copy>(p1: in_place_index_t<1>, __args: T) -> Self
    where
        CopyableAny: NewWithZone<T, (), false, (), (), false>,
    {
        let mut this = Self { __head: rt::room!(__alt<1, CopyableAny>), _of: std::marker::PhantomData };
        *this.__tail() = UnionCopyableAny2::new_in_place_index_t_2::<T>(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_copyable_any_2<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        CopyableAny: NewWithZone<T, (), false, (), (), false>,
    {
        Self { __head: __alt::<1, CopyableAny>::new_2::<T>(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy> __union_1<_Types0, _Types1, _Types2> {
    #[inline]
    pub unsafe fn new<T: Copy>(p1: in_place_index_t<2>, __args: T) -> Self
    where
        _Types2: NewWithZone<T, (), false, (), (), false>,
    {
        let mut this = Self { __head: rt::room::<__alt<1, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() =
            UnionAvailable_2::<2, _Types1, _Types2, 3, 4>::new_in_place_index_t::<T>(IN_PLACE_INDEX_1, __args);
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
    pub unsafe fn construct<U: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: U)
    where
        list<TupleI8, allocator<TupleI8>>: ConstructMove<U, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        UnionAvailable_2::<2, list<TupleI8, allocator<TupleI8>>, vector<T, allocator<T>>, 3, 4>::construct_2::<U>(
            (*this).__tail(),
            IN_PLACE_INDEX_0,
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_i8<U: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: U)
    where
        list<TupleI8Variant, allocator<TupleI8Variant>>: ConstructMove<U, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        AltI8Variant::construct::<U>(&raw mut (*this).__head, IN_PLACE, __args);
    }
}

impl<const INDEX: usize, _Types0: Copy, const N: usize> UnionAvailable_4<INDEX, _Types0, N> {
    #[inline]
    pub unsafe fn with_args<T: Copy>(p1: in_place_index_t<0>, __args: T) -> Self
    where
        _Types0: NewWithZone<T, (), false, (), (), false>,
    {
        Self { __head: __alt::<INDEX, _Types0>::new_2::<T>(IN_PLACE, __args) }
    }

    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: T)
    where
        _Types0: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __alt::<INDEX, _Types0>::construct::<T>(&raw mut (*this).__head, IN_PLACE, __args);
    }

    #[inline]
    pub unsafe fn with_args_move(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        Self { __head: __alt::<INDEX, _Types0>::new_move(IN_PLACE, __args) }
    }
}

#[cfg(feature = "unittests")]
impl UnionTupleVariant {
    #[inline]
    pub unsafe fn construct_variant<T: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: T)
    where
        TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        AltTuple::construct::<T>((*this).__head(), IN_PLACE, __args);
    }
}

impl<const INDEX: usize, _Types0: Copy, T: Copy, const N: usize, const M: usize>
    UnionAvailable_2<INDEX, _Types0, vector<T, allocator<T>>, N, M>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_in_place_index_t_vector(p1: in_place_index_t<1>, __args: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        T: ConstructMove<*const T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let mut this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() = UnionAvailable_4::<N, vector<T, allocator<T>>, M>::with_args_vector(IN_PLACE_INDEX_0, __args);
        this
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_1(p1: in_place_index_t<1>) -> Self {
        let mut this = Self { __head: rt::room::<__alt<INDEX, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() = UnionAvailable_4::<N, vector<T, allocator<T>>, M>::new(IN_PLACE_INDEX_0);
        this
    }
}

impl UnionMonostateErr {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: Err<monostate>) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt::<1, Err<monostate>>::new(IN_PLACE, __args);
        this
    }
}

#[cfg(feature = "unittests")]
impl UnionUsize {
    #[inline]
    pub unsafe fn with_args(p1: in_place_index_t<1>, __args: f64) -> Self {
        Self {
            __tail: UnionAvailable::<UnionStringBasicString, 2, f64>::new_in_place_index_t(IN_PLACE_INDEX_0, __args),
        }
    }

    #[inline]
    pub unsafe fn with_args_2<T: Copy, _Args0: Copy>(p1: in_place_index_t<2>, __args: T) -> Self
    where
        string: NewWithZone<T, (), false, (), (), false>,
    {
        Self {
            __tail: UnionAvailable::<UnionStringBasicString, 2, f64>::new_in_place_index_t_2::<T, _Args0>(
                IN_PLACE_INDEX_1,
                __args,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_args_usize(p1: in_place_index_t<0>, __args: usize) -> Self {
        let mut this = Self { __tail: rt::room!(UnionAvailable<UnionStringBasicString, 2, f64>) };
        *this.__head() = __alt::<1, usize>::new(IN_PLACE, __args);
        this
    }
}

impl<_Types0: Copy> UnionAvailable_4<2, _Types0, 3> {
    #[inline]
    pub unsafe fn with_args_2(p1: in_place_index_t<0>, __args: *const _Types0) -> Self {
        Self { __head: __alt::<2, _Types0>::new_3(IN_PLACE, __args) }
    }
}

impl<const INDEX: usize, T: Copy, const N: usize> UnionAvailable_4<INDEX, vector<T, allocator<T>>, N> {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        Self { __head: __alt::<INDEX, vector<T, allocator<T>>>::from_in_place_t(IN_PLACE) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_args_vector(p1: in_place_index_t<0>, __args: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        T: ConstructMove<*const T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self { __head: __alt::<INDEX, vector<T, allocator<T>>>::new_vector_2(IN_PLACE, __args) }
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base<T> {
    pub __data: T,
    pub __index: u8,
}

impl<T: Copy> __base<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(&raw mut (*this).__data);
    }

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
    pub unsafe fn construct<_Types1: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: *mut _Types1)
    where
        T: ConstructWithInPlaceIndexT<1, *mut _Types1, _Types1>,
    {
        <T as ConstructWithInPlaceIndexT<1, *mut _Types1, _Types1>>::construct(
            &raw mut (*this).__data,
            IN_PLACE_INDEX_1,
            __args,
        );
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn from_in_place_index_t_2(p1: in_place_index_t<0>) -> Self
    where
        T: NewWithZone<in_place_index_t<0>, (), false, (), (), false>,
    {
        Self {
            __data: <T as NewWithZone<in_place_index_t<0>, (), false, (), (), false>>::new(IN_PLACE_INDEX_0),
            __index: 0,
        }
    }

    #[inline]
    pub unsafe fn construct_0<_Types0: Copy>(this: *mut Self, p1: in_place_index_t<0>, __args: *mut _Types0)
    where
        T: ConstructWithInPlaceIndexTList<*mut _Types0, _Types0>,
    {
        <T as ConstructWithInPlaceIndexTList<*mut _Types0, _Types0>>::construct(
            &raw mut (*this).__data,
            IN_PLACE_INDEX_0,
            __args,
        );
        (*this).__index = 0;
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == VARIANT_NPOS }

    #[inline]
    pub unsafe fn valueless_by_exception_2(self) -> bool { self.index_2() == VARIANT_NPOS }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { VARIANT_NPOS } else { (*this).__index as usize }
    }

    #[inline]
    pub unsafe fn index_2(self) -> usize { if self.__index == 255 { VARIANT_NPOS } else { self.__index as usize } }

    #[inline]
    pub unsafe fn __as_base_mut(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_move(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base(this: *const Self) -> *const Self { this }
}

pub type BaseTemporalErrorString = __base<UnionAvailable_3<4, 0, Ok<string>>>;

pub type BaseTemporalErrorOwnedRelativeTo = __base<UnionAvailable_3<4, 0, Ok<OwnedRelativeTo>>>;

pub type BaseF32 = __base<__union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type BaseU32 = __base<__union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type BaseUsize = __base<__union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

impl<T: Copy, _Types0: Copy> __base<UnionAvailable<T, 0, _Types0>> {
    #[inline]
    pub unsafe fn construct_2<_Types2: Copy>(this: *mut Self, p1: in_place_index_t<2>, __args: *mut _Types2)
    where
        T: ConstructWithInPlaceIndexT<1, *mut _Types2, _Types2>,
    {
        UnionAvailable::<T, 0, _Types0>::construct::<*mut _Types2, _Types2>(
            &raw mut (*this).__data,
            IN_PLACE_INDEX_2,
            __args,
        );
        (*this).__index = 2;
    }
}

impl<_Types1: Copy, _Types0: Copy>
    __base<UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, _Types1, 2>, 0, _Types0>>
{
    #[inline]
    pub unsafe fn from_in_place_index_t_move_1(p1: in_place_index_t<1>, __args: *mut _Types1) -> Self {
        Self {
            __data: UnionTriviallyAvailable::<UnionTriviallyAvailable_2<1, _Types1, 2>, 0, _Types0>::new_move(
                IN_PLACE_INDEX_1,
                __args,
            ),
            __index: 1,
        }
    }
}

impl<_Types0: Copy, _Types1: Copy> __base<__union<0, _Types0, _Types1, 1, 2>> {
    #[inline]
    pub unsafe fn from_in_place_index_t_move_0(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        Self { __data: __union::<0, _Types0, _Types1, 1, 2>::new_2(IN_PLACE_INDEX_0, __args), __index: 0 }
    }
}

impl<T: Copy, _Types0: Copy> __base<UnionTriviallyAvailable<T, 0, _Types0>> {
    #[inline]
    pub unsafe fn from_in_place_index_t_move_0(p1: in_place_index_t<0>, __args: *mut _Types0) -> Self {
        Self { __data: UnionTriviallyAvailable::<T, 0, _Types0>::new_move_2(IN_PLACE_INDEX_0, __args), __index: 0 }
    }
}

impl __base<UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>> {
    #[inline]
    pub unsafe fn from_in_place_index_t_histogram_update(
        p1: in_place_index_t<1>,
        __args: *mut TimedHistogramUpdate,
    ) -> Self {
        Self {
            __data:
                UnionTriviallyAvailable::<UnionTimedHistogramUpdate, 0, HistogramUpdate>::new_timed_histogram_update(
                    IN_PLACE_INDEX_1,
                    __args,
                ),
            __index: 1,
        }
    }
}

impl __base<UnionValueMatchWildcard> {
    #[inline]
    pub unsafe fn from_in_place_index_t_value_match_wildcard(p1: in_place_index_t<2>, __args: *mut V<Word>) -> Self {
        Self { __data: UnionValueMatchWildcard::new_copy_word(IN_PLACE_INDEX_2, __args), __index: 2 }
    }
}

pub trait New: Sized {
    unsafe fn new(p1: __valueless_t) -> Self;
}

impl<U: Copy, V: Copy, T: Copy> NewInPlaceIndexT<0, U, V> for __base<T>
where
    T: NewWithIsolate<in_place_index_t<0>, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: U) -> Self { __base::<T>::from_in_place_index_t::<U, V>(p1, __args) }
}

impl<U: Copy, V: Copy, T: Copy> NewInPlaceIndexT<1, U, V> for __base<T>
where
    T: NewWithInPlaceIndexTAndArgs<1, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: U) -> Self {
        __base::<T>::from_in_place_index_t_1::<U, V>(p1, __args)
    }
}

impl<U: Copy, V: Copy, T: Copy> NewInPlaceIndexT<2, U, V> for __base<T>
where
    T: NewWithInPlaceIndexTAndArgs<2, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: U) -> Self {
        __base::<T>::from_in_place_index_t_2_2::<U, V>(p1, __args)
    }
}

impl<U: Copy, V: Copy, T: Copy> NewInPlaceIndexT<3, U, V> for __base<T>
where
    T: NewWithInPlaceIndexTAndArgs<3, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: U) -> Self {
        __base::<T>::from_in_place_index_t_3::<U, V>(p1, __args)
    }
}

impl<_Types1: Copy, T: Copy> Construct<1, _Types1> for __base<T>
where
    T: ConstructWithInPlaceIndexT<1, *mut _Types1, _Types1>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut _Types1) {
        __base::<T>::construct::<_Types1>(this, p1, __args)
    }
}

impl<_Types2: Copy, T: Copy, _Types0: Copy> Construct<2, _Types2> for __base<UnionAvailable<T, 0, _Types0>>
where
    T: ConstructWithInPlaceIndexT<1, *mut _Types2, _Types2>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: *mut _Types2) {
        __base::<UnionAvailable<T, 0, _Types0>>::construct_2::<_Types2>(this, p1, __args)
    }
}

impl<_Types0: Copy, T: Copy> Construct<0, _Types0> for __base<T>
where
    T: ConstructWithInPlaceIndexTList<*mut _Types0, _Types0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<0>, __args: *mut _Types0) {
        __base::<T>::construct_0::<_Types0>(this, p1, __args)
    }
}

pub trait NewInPlaceIndexT<const N: usize, T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, __args: T) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_2<_Traits, T> {
    pub base: __base<T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy, T: Copy> __dtor_2<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexT<N, U, V>,
    {
        Self { base: <__base<T> as NewInPlaceIndexT<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) { (*this).base.__index = 255; }
}

pub type DtorElementOfImplCorpusType = __dtor_2<
    TraitsElementOfImplCorpusType,
    __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
>;

pub type DtorRegister = __dtor_2<__traits_2<i32, pair<Register, ValueKind>>, UnionI32TriviallyAvailable>;

pub type DtorBinaryOperationHint =
    __dtor_2<__traits<monostate, CompareOperationHint, BinaryOperationHint>, UnionMonostateTriviallyAvailable>;

impl<T: Copy, U: Copy> __dtor_2<__traits_2<T, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>> {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self { base: __base::<UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>>::from_in_place_index_t_move_1(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type DtorElementOfImplCorpusTypeVariant = __dtor_2<
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_4>>,
    UnionElementOfImplCorpusTypeVariant,
>;

impl<T: Copy, U: Copy> __dtor_2<__traits_2<T, U>, __union<0, T, U, 1, 2>> {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: __base::<__union<0, T, U, 1, 2>>::from_in_place_index_t_move_0(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type DtorBool = __dtor_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

pub type DtorF64 = __dtor_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type DtorIsize = __dtor_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type DtorI8 = __dtor_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type DtorTimeZone = __dtor_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __dtor_2<_Traits, UnionTriviallyAvailable<T, 0, U>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<0>, p2: *mut U) -> Self {
        Self {
            base: __base::<UnionTriviallyAvailable<T, 0, U>>::from_in_place_index_t_move_0(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type DtorWasmModuleObject = __dtor_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type DtorStatsCounterUpdate = __dtor_2<
    __traits<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

impl DtorStatsCounterUpdate {
    #[inline]
    pub unsafe fn new_histogram_update(p1: in_place_index_t<1>, p2: *mut TimedHistogramUpdate) -> Self {
        Self { base: __base::<UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>>::from_in_place_index_t_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type DtorChangeOpAssumption = __dtor_2<
    __traits<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, *mut ChangeOpAssumption>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type DtorChangeOpKind = __dtor_2<
    __traits<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type DtorRegisterRepresentation = __dtor_2<
    __traits<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, *mut RegisterRepresentation>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type DtorWordBinopOpKind = __dtor_2<
    __traits<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, *mut WordBinopOpKind>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type DtorWordRepresentation = __dtor_2<
    __traits<OptionMatchWildcard<WordRepresentation>, WordRepresentation, *mut WordRepresentation>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type DtorOpIndexF32 =
    __dtor_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type DtorOpIndex = __dtor_2<__traits<ValueMatchWildcardWord, OpIndex, *mut OpIndex>, UnionValueMatchWildcard>;

impl DtorOpIndex {
    #[inline]
    pub unsafe fn new_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self {
            base: __base::<UnionValueMatchWildcard>::from_in_place_index_t_value_match_wildcard(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type DtorOpIndexU32 =
    __dtor_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type DtorOpIndexUsize =
    __dtor_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8_3<N, U, V> for __dtor_2<_Traits, T>
where
    __base<T>: NewInPlaceIndexT<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self { __dtor_2::<_Traits, T>::new::<N, U, V>(p1, p2) }
}

pub trait VisitAlt<T, U, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt(__visitor: *mut _Visitor, __vs: _Vs0);
}

pub trait Construct<const N: usize, T>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<N>, __args: *mut T);
}

#[cfg(feature = "unittests")]
pub type DestroyClosureCopyableAny = DestroyClosure<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

pub type DestroyClosureOwnedRelativeTo = DestroyClosure<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>>;

pub type DestroyClosureString = DestroyClosure<__traits_2<Ok<string>, Err<TemporalError>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor<_Traits, T> {
    pub base: __base<T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

#[cfg(feature = "unittests")]
pub type DtorCopyableAny = __dtor<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0>;

impl<_Traits: Copy, T: Copy> __dtor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexT<N, U, V>,
    {
        Self { base: <__base<T> as NewInPlaceIndexT<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self
    where
        T: New,
    {
        Self { base: __base::<T>::new(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: *mut U)
    where
        __base<T>: Construct<N, U>,
    {
        <__base<T> as Construct<N, U>>::construct(this as *mut __base<T>, p1, p2);
    }

    #[inline]
    pub unsafe fn from_in_place_index_t(p1: in_place_index_t<0>) -> Self
    where
        T: NewWithZone<in_place_index_t<0>, (), false, (), (), false>,
    {
        Self { base: __base::<T>::from_in_place_index_t_2(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut Self>,
    {
        if !__base::<T>::valueless_by_exception(this as *const __base<T>) {
            <VisitationBase as VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut Self>>::__visit_alt(
                &mut DestroyClosure::<_Traits> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut Self>,
        T: Destroy,
    {
        Self::__destroy(this);
        __base::<T>::destroy(this as *mut __base<T>);
    }
}

#[cfg(feature = "unittests")]
pub type DtorStringTuple = __dtor<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type DtorASTNode = __dtor<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>;

pub type DtorStringBasicString = __dtor<__traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_3<4, 0, Ok<string>>>;

pub type DtorOwnedRelativeTo =
    __dtor<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>, UnionAvailable_3<4, 0, Ok<OwnedRelativeTo>>>;

#[cfg(feature = "unittests")]
pub type DtorArrayType = __dtor<__traits<FunctionType, StructType, ArrayType>, UnionFunctionType>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8_3<N, U, V> for __dtor<_Traits, T>
where
    __base<T>: NewInPlaceIndexT<N, U, V>,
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

impl<const N: usize, T: Copy, _Traits: Copy> CallWithAlt<*mut __alt<N, T>, __alt<N, T>, 0, (), 0, 0>
    for DestroyClosure<_Traits>
where
    T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __alt: *mut __alt<N, T>) { DestroyClosure::<_Traits>::call::<N, T>(this, __alt) }
}

impl<_Traits: Copy, T: Copy> New_2<in_place_index_t<0>> for __dtor<_Traits, T>
where
    T: NewWithZone<in_place_index_t<0>, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>) -> Self { __dtor::<_Traits, T>::from_in_place_index_t(p1) }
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
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        __alt::<N, T>::destroy(__alt);
    }

    #[inline]
    pub unsafe fn call_alt_2<const N: usize, T: Copy>(this: *const Self, __alt: *mut __alt<N, vector<T, allocator<T>>>)
    where
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        __alt::<N, vector<T, allocator<T>>>::destroy_2(__alt);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    DestroyClosure<
        __traits_4<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_alt<const N: usize, U: Copy>(this: *const Self, __alt: *mut __alt<N, list<U, allocator<U>>>) {
        __alt::<N, list<U, allocator<U>>>::destroy_2(__alt);
    }
}

impl<T: Copy> DestroyClosure<__traits_2<Ok<T>, Err<TemporalError>>> {
    #[inline]
    pub unsafe fn call_alt(this: *const Self, __alt: *mut __alt<0, Ok<T>>)
    where
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        __alt::<0, Ok<T>>::destroy_2(__alt);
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
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type CtorElementOfImplCorpusType =
    __ctor<__traits_2<i8, ElementOfImplCorpusType>, __dtor_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

impl<_Traits: Copy, T: Copy> __ctor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: NewInPlaceIndexTI8_3<N, U, V>,
    {
        Self { base: <T as NewInPlaceIndexTI8_3<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type CtorCopyableAny = __ctor<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, DtorCopyableAny>;

impl<_Traits: Copy, T: Copy> __ctor<_Traits, __dtor<_Traits, T>> {
    #[inline]
    pub unsafe fn new<U: Copy>(p1: U) -> Self
    where
        __dtor<_Traits, T>: New_2<U>,
    {
        Self { base: <__dtor<_Traits, T> as New_2<U>>::new(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
        T: Destroy,
    {
        __dtor::<_Traits, T>::destroy(this as *mut __dtor<_Traits, T>);
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: *mut U)
    where
        __base<T>: Construct<N, U>,
    {
        __dtor::<_Traits, T>::construct::<N, U>(this as *mut __dtor<_Traits, T>, p1, p2);
    }

    #[inline]
    pub unsafe fn __generic_construct_traits___copy_constructor(
        __lhs: *mut Self,
        __rhs: *const __copy_constructor<_Traits, T>,
    ) where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAtCopyConstructor<
                _Traits,
                T,
                GenericConstructClosure<_Traits, *const __copy_constructor<_Traits, T>, T>,
            >,
    {
        __dtor::<_Traits, T>::__destroy(__lhs as *mut __dtor<_Traits, T>);
        if !__base::<T>::valueless_by_exception(&raw const (*__rhs).base.base.base.base) {
            let rhs_index = __base::<T>::index(&raw const (*__rhs).base.base.base.base);
            <VisitationBase as VisitAltAtCopyConstructor<
                _Traits,
                T,
                GenericConstructClosure<_Traits, *const __copy_constructor<_Traits, T>, T>,
            >>::__visit_alt_at(
                rhs_index,
                &mut GenericConstructClosure::<_Traits, *const __copy_constructor<_Traits, T>, T> {
                    __lhs,
                    _of: std::marker::PhantomData,
                },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
        }
    }

    #[inline]
    pub unsafe fn __generic_construct(__lhs: *mut Self, __rhs: *mut __move_constructor<_Traits, T>)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAt<_Traits, T, GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>>,
    {
        __dtor::<_Traits, T>::__destroy(__lhs as *mut __dtor<_Traits, T>);
        if !__base::<T>::valueless_by_exception(__rhs as *const __base<T>) {
            let rhs_index = __base::<T>::index(__rhs as *const __base<T>);
            <VisitationBase as VisitAltAt<
                _Traits,
                T,
                GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>,
            >>::__visit_alt_at(
                rhs_index,
                &mut GenericConstructClosure::<_Traits, __move_constructor<_Traits, T>, T> {
                    __lhs,
                    _of: std::marker::PhantomData,
                },
                __rhs,
            );
            (*__lhs).base.base.__index = rhs_index as u8;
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
    __ctor<__traits<monostate, CompareOperationHint, BinaryOperationHint>, DtorBinaryOperationHint>;

#[cfg(feature = "unittests")]
pub type CtorElementOfImplCorpusTypeVariant = __ctor<
    __traits_2<tuple_1_4, tuple::TupleElementOfImplCorpusTypeVariant>,
    __dtor_2<__traits_2<tuple_1_4, tuple::TupleElementOfImplCorpusTypeVariant>, UnionElementOfImplCorpusTypeTuple0>,
>;

impl<T: Copy, U: Copy>
    __ctor<
        __traits_2<T, U>,
        __dtor_2<__traits_2<T, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>>,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_move(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self { base: __dtor_2::<__traits_2<T, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>>::new_in_place_index_t(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type CtorTuple =
    __ctor<__traits_2<TupleVariant, TupleVariant>, __dtor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>>;

#[cfg(feature = "unittests")]
pub type CtorElementOfImplCorpusTypeTuple =
    __ctor<__traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_4>>, DtorElementOfImplCorpusTypeVariant>;

impl<T: Copy, U: Copy> __ctor<__traits_2<T, U>, __dtor_2<__traits_2<T, U>, __union<0, T, U, 1, 2>>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_move(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: __dtor_2::<__traits_2<T, U>, __union<0, T, U, 1, 2>>::new_in_place_index_t(p1, p2),
            _of: std::marker::PhantomData,
        }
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

impl<_Traits: Copy, T: Copy, U: Copy> __ctor<_Traits, __dtor_2<_Traits, UnionTriviallyAvailable<T, 0, U>>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_move_2(p1: in_place_index_t<0>, p2: *mut U) -> Self {
        Self {
            base: __dtor_2::<_Traits, UnionTriviallyAvailable<T, 0, U>>::new_in_place_index_t_2(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type CtorValue = __ctor<__traits_2<Local<WasmModuleObject>, Local<Value>>, DtorWasmModuleObject>;

pub type CtorTimedHistogramUpdate =
    __ctor<__traits<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>, DtorStatsCounterUpdate>;

impl CtorTimedHistogramUpdate {
    #[inline]
    pub unsafe fn new_in_place_index_t_histogram_update(
        p1: in_place_index_t<1>,
        p2: *mut TimedHistogramUpdate,
    ) -> Self {
        Self { base: DtorStatsCounterUpdate::new_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CtorLargePageIterator = __ctor<
    __traits_2<PageIterator, LargePageIterator>,
    __dtor_2<__traits_2<PageIterator, LargePageIterator>, UnionPageIterator>,
>;

pub type CtorAccountingAllocator = __ctor<
    __traits_2<*mut Zone, *mut AccountingAllocator>,
    __dtor_2<__traits_2<*mut Zone, *mut AccountingAllocator>, UnionZone>,
>;

pub type CtorChangeOpAssumption = __ctor<
    __traits<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, *mut ChangeOpAssumption>,
    DtorChangeOpAssumption,
>;

pub type CtorChangeOpKind =
    __ctor<__traits<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind>, DtorChangeOpKind>;

pub type CtorRegisterRepresentation = __ctor<
    __traits<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, *mut RegisterRepresentation>,
    DtorRegisterRepresentation,
>;

pub type CtorWordBinopOpKind =
    __ctor<__traits<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, *mut WordBinopOpKind>, DtorWordBinopOpKind>;

pub type CtorWordRepresentation = __ctor<
    __traits<OptionMatchWildcard<WordRepresentation>, WordRepresentation, *mut WordRepresentation>,
    DtorWordRepresentation,
>;

pub type CtorOpIndex = __ctor<__traits<ValueMatchWildcardWord, OpIndex, *mut OpIndex>, DtorOpIndex>;

impl CtorOpIndex {
    #[inline]
    pub unsafe fn new_in_place_index_t_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self { base: DtorOpIndex::new_value_match_wildcard(p1, p2), _of: std::marker::PhantomData }
    }
}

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
pub type CtorStructType = __ctor<__traits<FunctionType, StructType, ArrayType>, DtorArrayType>;

#[cfg(feature = "unittests")]
pub type CtorRefType = __ctor<__traits_2<NumType, RefType>, __dtor_2<__traits_2<NumType, RefType>, UnionNumType>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericConstructClosure<_Traits, _Rhs, T> {
    pub __lhs: *mut __ctor<_Traits, __dtor<_Traits, T>>,
    pub _of: std::marker::PhantomData<(_Traits, _Rhs)>,
}

impl<_Traits: Copy, T: Copy> GenericConstructClosure<_Traits, *const __copy_constructor<_Traits, T>, T> {
    #[inline]
    pub unsafe fn call_alt<U: Copy>(this: *const Self, __rhs_alt: *const __alt<0, U>)
    where
        *mut T: ConstructAt<in_place_index_t<0>, *const U, *const in_place_index_t<0>, *const U>,
    {
        <*mut T as ConstructAt<in_place_index_t<0>, *const U, *const in_place_index_t<0>, *const U>>::__construct_at(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_0,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_6<U: Copy>(this: *const Self, __rhs_alt: *const __alt<1, U>)
    where
        T: NewWithInPlaceIndexTAndArgs<1, *const U, *const U>,
    {
        __construct_at_in_place_index_t_union::<T, 1, *const U, *const U>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_4<U: Copy>(this: *const Self, __rhs_alt: *const __alt<2, U>)
    where
        T: NewWithInPlaceIndexTAndArgs<2, *const U, *const U>,
    {
        __construct_at_in_place_index_t_union::<T, 2, *const U, *const U>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_3<U: Copy>(this: *const Self, __rhs_alt: *const __alt<3, U>)
    where
        T: NewWithInPlaceIndexTAndArgs<3, *const U, *const U>,
    {
        __construct_at_in_place_index_t_union::<T, 3, *const U, *const U>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_3,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_2<U: Copy>(this: *const Self, __rhs_alt: *const __alt<1, U>)
    where
        T: ConstructWithInPlaceIndexT<1, *const U, *const U>,
    {
        __construct_at_in_place_index_t_union_2::<T, 1, *const U, *const U>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl<_Traits: Copy, T: Copy> GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T> {
    #[inline]
    pub unsafe fn call_alt_move<U: Copy>(this: *const Self, __rhs_alt: *mut __alt<0, U>)
    where
        *mut T: ConstructAt<in_place_index_t<0>, *mut U, *const in_place_index_t<0>, U>,
    {
        <*mut T as ConstructAt<in_place_index_t<0>, *mut U, *const in_place_index_t<0>, U>>::__construct_at(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_0,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_move_5<U: Copy>(this: *const Self, __rhs_alt: *mut __alt<1, U>)
    where
        T: NewWithInPlaceIndexTAndArgs<1, *mut U, U>,
    {
        __construct_at_in_place_index_t_union::<T, 1, *mut U, U>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_move_3<U: Copy>(this: *const Self, __rhs_alt: *mut __alt<2, U>)
    where
        T: NewWithInPlaceIndexTAndArgs<2, *mut U, U>,
    {
        __construct_at_in_place_index_t_union::<T, 2, *mut U, U>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_move_4<U: Copy>(this: *const Self, __rhs_alt: *mut __alt<3, U>)
    where
        T: NewWithInPlaceIndexTAndArgs<3, *mut U, U>,
    {
        __construct_at_in_place_index_t_union::<T, 3, *mut U, U>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_3,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn call_alt_move_2<U: Copy>(this: *const Self, __rhs_alt: *mut __alt<1, U>)
    where
        T: ConstructWithInPlaceIndexT<1, *mut U, U>,
    {
        __construct_at_in_place_index_t_union_2::<T, 1, *mut U, U>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl<_Traits: Copy, T: Copy, U: Copy>
    GenericConstructClosure<
        _Traits,
        *const __copy_constructor<_Traits, UnionAvailable<T, 0, U>>,
        UnionAvailable<T, 0, U>,
    >
{
    #[inline]
    pub unsafe fn call_alt_5<V: Copy>(this: *const Self, __rhs_alt: *const __alt<2, V>)
    where
        T: ConstructWithInPlaceIndexT<1, *const V, *const V>,
    {
        __construct_at_in_place_index_t_union_2::<UnionAvailable<T, 0, U>, 2, *const V, *const V>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            &raw const (*__rhs_alt).__value,
        );
    }
}

impl<_Traits: Copy, T: Copy, U: Copy>
    GenericConstructClosure<_Traits, __move_constructor<_Traits, UnionAvailable<T, 0, U>>, UnionAvailable<T, 0, U>>
{
    #[inline]
    pub unsafe fn call_alt_move_6<V: Copy>(this: *const Self, __rhs_alt: *mut __alt<2, V>)
    where
        T: ConstructWithInPlaceIndexT<1, *mut V, V>,
    {
        __construct_at_in_place_index_t_union_2::<UnionAvailable<T, 0, U>, 2, *mut V, V>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

impl<_Traits: Copy, _Rhs: Copy, T: Copy> GenericConstructClosure<_Traits, _Rhs, T> {
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(this: *const Self, __rhs_alt: __alt<0, U>)
    where
        T: NewWithIsolate<in_place_index_t<0>, U, V>,
    {
        __construct_at_ptr_ptr_3::<T, in_place_index_t<0>, U, V>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_0,
            __rhs_alt.__value,
        );
    }
}

#[cfg(feature = "unittests")]
impl<_Rhs: Copy> GenericConstructClosure<TraitsF64, _Rhs, UnionMonostateAvailable> {
    #[inline]
    pub unsafe fn call_2<T: Copy>(this: *const Self, __rhs_alt: __alt<1, usize>) {
        __construct_at_in_place_index_t_union::<UnionMonostateAvailable, 1, usize, T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_1,
            __rhs_alt.__value,
        );
    }

    #[inline]
    pub unsafe fn call_3<T: Copy>(this: *const Self, __rhs_alt: __alt<2, f64>) {
        __construct_at_in_place_index_t_union::<UnionMonostateAvailable, 2, f64, T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            IN_PLACE_INDEX_2,
            __rhs_alt.__value,
        );
    }
}

pub trait VisitAltAtCopyConstructor<T, U, _Visitor>: Sized {
    unsafe fn __visit_alt_at(__index: usize, __visitor: *mut _Visitor, __vs: *const __copy_constructor<T, U>);
}

pub trait VisitAltAt<T, U, _Visitor>: Sized {
    unsafe fn __visit_alt_at(__index: usize, __visitor: *mut _Visitor, __vs: *mut __move_constructor<T, U>);
}

#[cfg(feature = "unittests")]
pub type GenericConstructClosureString = GenericConstructClosure<
    TraitsF64,
    *const __copy_constructor<TraitsF64, UnionMonostateAvailable>,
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
    *const __copy_constructor<TraitsElementOfImplCorpusTypeVariant, UnionElementOfImplCorpusTypeList>,
    UnionElementOfImplCorpusTypeList,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureU8 = GenericConstructClosure<
    TraitsI8U8,
    *const __copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>,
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
    *const CopyConstructorASTNode,
    UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureU16 = GenericConstructClosure<
    TraitsI8U16,
    *const __copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>,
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
    __traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    *const CopyConstructorCopyableAny,
    UnionCopyableAny0,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureCopyableAnyMoveConstructor = GenericConstructClosure<
    __traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    MoveConstructorCopyableAny,
    UnionCopyableAny0,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureCopyableAnyList = GenericConstructClosure<
    TraitsString,
    *const CopyConstructorStringTuple,
    UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureCopyableAnyTuple = GenericConstructClosure<
    TraitsString,
    MoveConstructorStringTuple,
    UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureStructType =
    GenericConstructClosure<__traits<FunctionType, StructType, ArrayType>, MoveConstructorArrayType, UnionFunctionType>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureFunctionType = GenericConstructClosure<
    __traits<FunctionType, StructType, ArrayType>,
    *const CopyConstructorArrayType,
    UnionFunctionType,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureElementOfImplCorpusType = GenericConstructClosure<
    __traits_2<TupleVariant, TupleVariant>,
    *const __copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>,
    UnionTupleList,
>;

#[cfg(feature = "unittests")]
pub type GenericConstructClosureTupleList = GenericConstructClosure<
    __traits_2<TupleVariant, TupleVariant>,
    __move_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>,
    UnionTupleList,
>;

impl<U: Copy, _Traits: Copy, T: Copy> CallWithAlt<*const __alt<0, U>, *const __alt<0, U>, 0, (), 0, 0>
    for GenericConstructClosure<_Traits, *const __copy_constructor<_Traits, T>, T>
where
    *mut T: ConstructAt<in_place_index_t<0>, *const U, *const in_place_index_t<0>, *const U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<0, U>) {
        GenericConstructClosure::<_Traits, *const __copy_constructor<_Traits, T>, T>::call_alt::<U>(this, __rhs_alt)
    }
}

impl<U: Copy, _Traits: Copy, T: Copy> CallWithAlt<*const __alt<2, U>, *const __alt<2, U>, 0, (), 0, 0>
    for GenericConstructClosure<_Traits, *const __copy_constructor<_Traits, T>, T>
where
    T: NewWithInPlaceIndexTAndArgs<2, *const U, *const U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<2, U>) {
        GenericConstructClosure::<_Traits, *const __copy_constructor<_Traits, T>, T>::call_alt_4::<U>(this, __rhs_alt)
    }
}

impl<U: Copy, _Traits: Copy, T: Copy> CallWithAlt<*const __alt<3, U>, *const __alt<3, U>, 0, (), 0, 0>
    for GenericConstructClosure<_Traits, *const __copy_constructor<_Traits, T>, T>
where
    T: NewWithInPlaceIndexTAndArgs<3, *const U, *const U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<3, U>) {
        GenericConstructClosure::<_Traits, *const __copy_constructor<_Traits, T>, T>::call_alt_3::<U>(this, __rhs_alt)
    }
}

impl<U: Copy, _Traits: Copy, T: Copy> CallWithAlt<*mut __alt<0, U>, __alt<0, U>, 0, (), 0, 0>
    for GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>
where
    *mut T: ConstructAt<in_place_index_t<0>, *mut U, *const in_place_index_t<0>, U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<0, U>) {
        GenericConstructClosure::<_Traits, __move_constructor<_Traits, T>, T>::call_alt_move::<U>(this, __rhs_alt)
    }
}

impl<U: Copy, _Traits: Copy, T: Copy> CallWithAlt<*mut __alt<2, U>, __alt<2, U>, 0, (), 0, 0>
    for GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>
where
    T: NewWithInPlaceIndexTAndArgs<2, *mut U, U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<2, U>) {
        GenericConstructClosure::<_Traits, __move_constructor<_Traits, T>, T>::call_alt_move_3::<U>(this, __rhs_alt)
    }
}

impl<U: Copy, _Traits: Copy, T: Copy> CallWithAlt<*mut __alt<3, U>, __alt<3, U>, 0, (), 0, 0>
    for GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>
where
    T: NewWithInPlaceIndexTAndArgs<3, *mut U, U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<3, U>) {
        GenericConstructClosure::<_Traits, __move_constructor<_Traits, T>, T>::call_alt_move_4::<U>(this, __rhs_alt)
    }
}

impl<U: Copy, _Traits: Copy, T: Copy> CallWithAlt<*const __alt<1, U>, *const __alt<1, U>, 0, (), 0, 0>
    for GenericConstructClosure<_Traits, *const __copy_constructor<_Traits, T>, T>
where
    T: ConstructWithInPlaceIndexT<1, *const U, *const U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *const __alt<1, U>) {
        GenericConstructClosure::<_Traits, *const __copy_constructor<_Traits, T>, T>::call_alt_2::<U>(this, __rhs_alt)
    }
}

impl<U: Copy, _Traits: Copy, T: Copy> CallWithAlt<*mut __alt<1, U>, __alt<1, U>, 0, (), 0, 0>
    for GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>
where
    T: ConstructWithInPlaceIndexT<1, *mut U, U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: *mut __alt<1, U>) {
        GenericConstructClosure::<_Traits, __move_constructor<_Traits, T>, T>::call_alt_move_2::<U>(this, __rhs_alt)
    }
}

impl<U: Copy, T: Copy, _Traits: Copy, _Rhs: Copy, T_2: Copy, V: Copy> CallWithAlt<__alt<0, U>, T, 0, V, 0, 0>
    for GenericConstructClosure<_Traits, _Rhs, T_2>
where
    T_2: NewWithIsolate<in_place_index_t<0>, U, V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: __alt<0, U>) {
        GenericConstructClosure::<_Traits, _Rhs, T_2>::call::<U, V>(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy, T_2: Copy> CallWithAlt<__alt<1, usize>, T, 0, T_2, 0, 0>
    for GenericConstructClosure<TraitsF64, _Rhs, UnionMonostateAvailable>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: __alt<1, usize>) {
        GenericConstructClosure::<TraitsF64, _Rhs, UnionMonostateAvailable>::call_2::<T_2>(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy, T_2: Copy> CallWithAlt<__alt<2, f64>, T, 0, T_2, 0, 0>
    for GenericConstructClosure<TraitsF64, _Rhs, UnionMonostateAvailable>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __rhs_alt: __alt<2, f64>) {
        GenericConstructClosure::<TraitsF64, _Rhs, UnionMonostateAvailable>::call_3::<T_2>(this, __rhs_alt)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(GenericConstructClosureString as CallWithAlt<*const AltIRObject, *const AltIRObject, 0, (), 0, 0>: call(this: *const Self, __rhs_alt: *const AltIRObject) = Self::call_monostate_copy_constructor_usize);
#[cfg(feature = "unittests")]
rt::forward!(GenericConstructClosureUsize as CallWithAlt<*mut AltIRObject, AltIRObject, 0, (), 0, 0>: call(this: *const Self, __rhs_alt: *mut AltIRObject) = Self::call_monostate_move_constructor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_2<_Traits, T> {
    pub base: __ctor<_Traits, __dtor_2<_Traits, T>>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy, T: Copy> __move_constructor_2<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexT<N, U, V>,
    {
        Self {
            base: __ctor::<_Traits, __dtor_2<_Traits, T>>::new_in_place_index_t::<N, U, V>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveConstructorElementOfImplCorpusType = __move_constructor_2<
    TraitsElementOfImplCorpusType,
    __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
>;

pub type MoveConstructorRegister =
    __move_constructor_2<__traits_2<i32, pair<Register, ValueKind>>, UnionI32TriviallyAvailable>;

pub type MoveConstructorBinaryOperationHint = __move_constructor_2<
    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
    UnionMonostateTriviallyAvailable,
>;

impl<T: Copy, U: Copy>
    __move_constructor_2<__traits_2<T, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>>
{
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __ctor::<
                __traits_2<T, U>,
                __dtor_2<__traits_2<T, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>>,
            >::new_in_place_index_t_move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type MoveConstructorElementOfImplCorpusTypeVariant = __move_constructor_2<
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_4>>,
    UnionElementOfImplCorpusTypeVariant,
>;

impl<T: Copy, U: Copy> __move_constructor_2<__traits_2<T, U>, __union<0, T, U, 1, 2>> {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self { base: __ctor::<__traits_2<T, U>, __dtor_2<__traits_2<T, U>, __union<0, T, U, 1, 2>>>::new_in_place_index_t_move(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type MoveConstructorBool = __move_constructor_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

pub type MoveConstructorF64 = __move_constructor_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type MoveConstructorIsize = __move_constructor_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type MoveConstructorI8 = __move_constructor_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type MoveConstructorTimeZone = __move_constructor_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __move_constructor_2<_Traits, UnionTriviallyAvailable<T, 0, U>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<0>, p2: *mut U) -> Self {
        Self {
            base: __ctor::<_Traits, __dtor_2<_Traits, UnionTriviallyAvailable<T, 0, U>>>::new_in_place_index_t_move_2(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveConstructorWasmModuleObject =
    __move_constructor_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type MoveConstructorStatsCounterUpdate = __move_constructor_2<
    __traits<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

impl MoveConstructorStatsCounterUpdate {
    #[inline]
    pub unsafe fn new_histogram_update(p1: in_place_index_t<1>, p2: *mut TimedHistogramUpdate) -> Self {
        Self {
            base: CtorTimedHistogramUpdate::new_in_place_index_t_histogram_update(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveConstructorChangeOpAssumption = __move_constructor_2<
    __traits<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, *mut ChangeOpAssumption>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type MoveConstructorChangeOpKind = __move_constructor_2<
    __traits<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type MoveConstructorRegisterRepresentation = __move_constructor_2<
    __traits<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, *mut RegisterRepresentation>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type MoveConstructorWordBinopOpKind = __move_constructor_2<
    __traits<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, *mut WordBinopOpKind>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type MoveConstructorWordRepresentation = __move_constructor_2<
    __traits<OptionMatchWildcard<WordRepresentation>, WordRepresentation, *mut WordRepresentation>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type MoveConstructorOpIndexF32 =
    __move_constructor_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type MoveConstructorOpIndex =
    __move_constructor_2<__traits<ValueMatchWildcardWord, OpIndex, *mut OpIndex>, UnionValueMatchWildcard>;

impl MoveConstructorOpIndex {
    #[inline]
    pub unsafe fn new_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self { base: CtorOpIndex::new_in_place_index_t_value_match_wildcard(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type MoveConstructorOpIndexU32 =
    __move_constructor_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type MoveConstructorOpIndexUsize =
    __move_constructor_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor<_Traits, T> {
    pub base: __ctor<_Traits, __dtor<_Traits, T>>,
    pub _of: std::marker::PhantomData<_Traits>,
}

#[cfg(feature = "unittests")]
pub type MoveConstructorCopyableAny =
    __move_constructor<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0>;

impl<_Traits: Copy, T: Copy> __move_constructor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexT<N, U, V>,
    {
        Self {
            base: __ctor::<_Traits, __dtor<_Traits, T>>::new_in_place_index_t::<N, U, V>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new<U: Copy>(p1: U) -> Self
    where
        __dtor<_Traits, T>: New_2<U>,
    {
        Self { base: __ctor::<_Traits, __dtor<_Traits, T>>::new::<U>(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: *mut U)
    where
        __base<T>: Construct<N, U>,
    {
        __ctor::<_Traits, __dtor<_Traits, T>>::construct::<N, U>(
            this as *mut __ctor<_Traits, __dtor<_Traits, T>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __that: *mut Self)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAt<_Traits, T, GenericConstructClosure<_Traits, Self, T>>,
    {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(Self, base.base.base.__index) + size_of::<u8>(),
        );
        __ctor::<_Traits, __dtor<_Traits, T>>::__generic_construct(
            this as *mut __ctor<_Traits, __dtor<_Traits, T>>,
            __that,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
        T: Destroy,
    {
        __ctor::<_Traits, __dtor<_Traits, T>>::destroy(this as *mut __ctor<_Traits, __dtor<_Traits, T>>);
    }
}

#[cfg(feature = "unittests")]
pub type MoveConstructorStringTuple =
    __move_constructor<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type MoveConstructorASTNode = __move_constructor<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>;

pub type MoveConstructorStringBasicString =
    __move_constructor<__traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_3<4, 0, Ok<string>>>;

pub type MoveConstructorOwnedRelativeTo = __move_constructor<
    __traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>,
    UnionAvailable_3<4, 0, Ok<OwnedRelativeTo>>,
>;

#[cfg(feature = "unittests")]
pub type MoveConstructorArrayType =
    __move_constructor<__traits<FunctionType, StructType, ArrayType>, UnionFunctionType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_2<_Traits, T> {
    pub base: __move_constructor_2<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy, T: Copy> __copy_constructor_2<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexT<N, U, V>,
    {
        Self { base: __move_constructor_2::<_Traits, T>::new::<N, U, V>(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CopyConstructorElementOfImplCorpusType = __copy_constructor_2<
    TraitsElementOfImplCorpusType,
    __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
>;

pub type CopyConstructorRegister =
    __copy_constructor_2<__traits_2<i32, pair<Register, ValueKind>>, UnionI32TriviallyAvailable>;

pub type CopyConstructorBinaryOperationHint = __copy_constructor_2<
    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
    UnionMonostateTriviallyAvailable,
>;

impl<T: Copy, U: Copy>
    __copy_constructor_2<__traits_2<T, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>>
{
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __move_constructor_2::<
                __traits_2<T, U>,
                UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>,
            >::new_in_place_index_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type CopyConstructorElementOfImplCorpusTypeVariant = __copy_constructor_2<
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_4>>,
    UnionElementOfImplCorpusTypeVariant,
>;

impl<T: Copy, U: Copy> __copy_constructor_2<__traits_2<T, U>, __union<0, T, U, 1, 2>> {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: __move_constructor_2::<__traits_2<T, U>, __union<0, T, U, 1, 2>>::new_in_place_index_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type CopyConstructorBool = __copy_constructor_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

pub type CopyConstructorF64 = __copy_constructor_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type CopyConstructorIsize = __copy_constructor_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type CopyConstructorI8 = __copy_constructor_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type CopyConstructorTimeZone = __copy_constructor_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __copy_constructor_2<_Traits, UnionTriviallyAvailable<T, 0, U>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<0>, p2: *mut U) -> Self {
        Self {
            base: __move_constructor_2::<_Traits, UnionTriviallyAvailable<T, 0, U>>::new_in_place_index_t_2(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type CopyConstructorWasmModuleObject =
    __copy_constructor_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type CopyConstructorStatsCounterUpdate = __copy_constructor_2<
    __traits<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

impl CopyConstructorStatsCounterUpdate {
    #[inline]
    pub unsafe fn new_histogram_update(p1: in_place_index_t<1>, p2: *mut TimedHistogramUpdate) -> Self {
        Self { base: MoveConstructorStatsCounterUpdate::new_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CopyConstructorChangeOpAssumption = __copy_constructor_2<
    __traits<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, *mut ChangeOpAssumption>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type CopyConstructorChangeOpKind = __copy_constructor_2<
    __traits<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type CopyConstructorRegisterRepresentation = __copy_constructor_2<
    __traits<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, *mut RegisterRepresentation>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type CopyConstructorWordBinopOpKind = __copy_constructor_2<
    __traits<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, *mut WordBinopOpKind>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type CopyConstructorWordRepresentation = __copy_constructor_2<
    __traits<OptionMatchWildcard<WordRepresentation>, WordRepresentation, *mut WordRepresentation>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type CopyConstructorOpIndexF32 =
    __copy_constructor_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type CopyConstructorOpIndex =
    __copy_constructor_2<__traits<ValueMatchWildcardWord, OpIndex, *mut OpIndex>, UnionValueMatchWildcard>;

impl CopyConstructorOpIndex {
    #[inline]
    pub unsafe fn new_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self { base: MoveConstructorOpIndex::new_value_match_wildcard(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CopyConstructorOpIndexU32 =
    __copy_constructor_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type CopyConstructorOpIndexUsize =
    __copy_constructor_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8<N, U, V>
    for __copy_constructor_2<_Traits, T>
where
    __base<T>: NewInPlaceIndexT<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self { __copy_constructor_2::<_Traits, T>::new::<N, U, V>(p1, p2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor<_Traits, T> {
    pub base: __move_constructor<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

#[cfg(feature = "unittests")]
pub type CopyConstructorCopyableAny =
    __copy_constructor<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, UnionCopyableAny0>;

impl<_Traits: Copy, T: Copy> __copy_constructor<_Traits, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexT<N, U, V>,
    {
        Self {
            base: __move_constructor::<_Traits, T>::new_in_place_index_t::<N, U, V>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new<U: Copy>(p1: U) -> Self
    where
        __dtor<_Traits, T>: New_2<U>,
    {
        Self { base: __move_constructor::<_Traits, T>::new::<U>(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: *mut U)
    where
        __base<T>: Construct<N, U>,
    {
        __move_constructor::<_Traits, T>::construct::<N, U>(this as *mut __move_constructor<_Traits, T>, p1, p2);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __that: *const Self)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAtCopyConstructor<_Traits, T, GenericConstructClosure<_Traits, *const Self, T>>,
    {
        let made = Self::new::<__valueless_t>(__valueless_t { _empty: 0 });
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(Self, base.base.base.base.__index) + size_of::<u8>(),
        );
        __ctor::<_Traits, __dtor<_Traits, T>>::__generic_construct_traits___copy_constructor(
            &raw mut (*this).base.base,
            __that,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAt<_Traits, T, GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>>,
    {
        __move_constructor::<_Traits, T>::construct_move(
            this as *mut __move_constructor<_Traits, T>,
            other as *mut __move_constructor<_Traits, T>,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
        T: Destroy,
    {
        __move_constructor::<_Traits, T>::destroy(this as *mut __move_constructor<_Traits, T>);
    }
}

#[cfg(feature = "unittests")]
pub type CopyConstructorStringTuple =
    __copy_constructor<TraitsString, UnionAvailable<UnionCopyableAnyList, 0, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type CopyConstructorASTNode = __copy_constructor<TraitsASTNode, UnionAvailable<UnionRegexpDFAEdge, 0, monostate>>;

pub type CopyConstructorStringBasicString =
    __copy_constructor<__traits_2<Ok<string>, Err<TemporalError>>, UnionAvailable_3<4, 0, Ok<string>>>;

#[cfg(feature = "unittests")]
pub type CopyConstructorArrayType =
    __copy_constructor<__traits<FunctionType, StructType, ArrayType>, UnionFunctionType>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8<N, U, V>
    for __copy_constructor<_Traits, T>
where
    __base<T>: NewInPlaceIndexT<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self {
        __copy_constructor::<_Traits, T>::new_in_place_index_t::<N, U, V>(p1, p2)
    }
}

impl<_Traits: Copy, T: Copy> Destroy_2 for __copy_constructor<_Traits, T>
where
    VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __copy_constructor::<_Traits, T>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyConstructorOkTraits<_Traits, T> {
    pub base: __move_constructor<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<T: Copy, U: Copy, V: Copy> CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V> {
    #[inline]
    pub unsafe fn new<const N: usize, W: Copy, X: Copy>(p1: in_place_index_t<N>, p2: W) -> Self
    where
        __base<V>: NewInPlaceIndexT<N, W, X>,
    {
        Self {
            base: __move_constructor::<__traits_2<Ok<T>, Err<U>>, V>::new_in_place_index_t::<N, W, X>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<
                __traits_2<Ok<T>, Err<U>>,
                V,
                DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
                *mut __dtor<__traits_2<Ok<T>, Err<U>>, V>,
            >,
        V: Destroy,
    {
        __move_constructor::<__traits_2<Ok<T>, Err<U>>, V>::destroy(
            this as *mut __move_constructor<__traits_2<Ok<T>, Err<U>>, V>,
        );
    }
}

pub type CopyConstructorOwnedRelativeTo = CopyConstructorOkTraits<
    __traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>,
    UnionAvailable_3<4, 0, Ok<OwnedRelativeTo>>,
>;

impl<const N: usize, W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> NewInPlaceIndexTI8<N, W, X>
    for CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V>
where
    __base<V>: NewInPlaceIndexT<N, W, X>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: W) -> Self {
        CopyConstructorOkTraits::<__traits_2<Ok<T>, Err<U>>, V>::new::<N, W, X>(p1, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy> Destroy_2 for CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V>
where
    VisitationBase: VisitAlt<
            __traits_2<Ok<T>, Err<U>>,
            V,
            DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
            *mut __dtor<__traits_2<Ok<T>, Err<U>>, V>,
        >,
    V: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CopyConstructorOkTraits::<__traits_2<Ok<T>, Err<U>>, V>::destroy(this) }
}

pub trait NewInPlaceIndexTI8<const N: usize, T, U>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, p2: T) -> Self;
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment<_Traits, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Traits>,
}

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
        Self { base: <T as NewInPlaceIndexTI8<N, U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_2,
    {
        <T as Destroy_2>::destroy(this as *mut T);
    }
}

#[cfg(feature = "unittests")]
pub type AssignmentCopyableAny =
    __assignment<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyConstructorCopyableAny>;

impl<_Traits: Copy, T: Copy> __assignment<_Traits, __copy_constructor<_Traits, T>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAtCopyConstructor<
                _Traits,
                T,
                GenericConstructClosure<_Traits, *const __copy_constructor<_Traits, T>, T>,
            >,
    {
        __copy_constructor::<_Traits, T>::construct_copy(
            this as *mut __copy_constructor<_Traits, T>,
            other as *const __copy_constructor<_Traits, T>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAt<_Traits, T, GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>>,
    {
        __copy_constructor::<_Traits, T>::construct_move(
            this as *mut __copy_constructor<_Traits, T>,
            other as *mut __copy_constructor<_Traits, T>,
        );
    }

    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: *mut U)
    where
        __base<T>: Construct<N, U>,
    {
        __copy_constructor::<_Traits, T>::construct::<N, U>(this as *mut __copy_constructor<_Traits, T>, p1, p2);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        T: NewWithZone<in_place_index_t<0>, (), false, (), (), false>,
    {
        Self { base: __copy_constructor::<_Traits, T>::new::<in_place_index_t<0>>(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __emplace_0_move<_Args0: Copy>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
        *mut T: ConstructAt<in_place_index_t<0>, *mut _Args0, *const in_place_index_t<0>, _Args0>,
        AccessUnion: GetAltUnionMut<T, 0, _Args0, *mut T>,
    {
        __dtor::<_Traits, T>::__destroy(&raw mut (*this).base.base.base.base);
        <*mut T as ConstructAt<in_place_index_t<0>, *mut _Args0, *const in_place_index_t<0>, _Args0>>::__construct_at(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            __args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits_0::<_Traits, T, _Args0>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1<_Args0: Copy, U: Copy>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
        T: NewWithInPlaceIndexTAndArgs<1, *mut _Args0, _Args0>,
        AccessUnion: GetAltUnionMut_2<T, 1, _Args0, *mut T, U>,
    {
        __dtor::<_Traits, T>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union::<T, 1, *mut _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
            __args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits_1::<_Traits, T, _Args0, U>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace<_Args0: Copy, U: Copy>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
        T: NewWithInPlaceIndexTAndArgs<2, *mut _Args0, _Args0>,
        AccessUnion: GetAltUnionMut_3<T, 2, _Args0, *mut T, U>,
    {
        __dtor::<_Traits, T>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union::<T, 2, *mut _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
            __args,
        );
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_traits_2::<_Traits, T, _Args0, U>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_2<_Args0: Copy, U: Copy>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
        T: ConstructWithInPlaceIndexT<1, *mut _Args0, _Args0>,
        AccessUnion: GetAltUnionMut_2<T, 1, _Args0, *mut T, U>,
    {
        __dtor::<_Traits, T>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union_2::<T, 1, *mut _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
            __args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits_1::<_Traits, T, _Args0, U>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_2<U: Copy, V: Copy>(this: *mut Self) -> *mut U
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
        T: NewWithInPlaceIndexT<2>,
        AccessUnion: GetAltUnionMut_3<T, 2, U, *mut T, V>,
    {
        __dtor::<_Traits, T>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union_3::<T, 2>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
        );
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_traits_2::<_Traits, T, U, V>(this)).__value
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
    __assignment<__traits<monostate, CompareOperationHint, BinaryOperationHint>, CopyConstructorBinaryOperationHint>;

#[cfg(feature = "unittests")]
pub type AssignmentElementOfImplCorpusTypeVariant = __assignment<
    __traits_2<tuple_1_4, tuple::TupleElementOfImplCorpusTypeVariant>,
    __copy_constructor_2<
        __traits_2<tuple_1_4, tuple::TupleElementOfImplCorpusTypeVariant>,
        UnionElementOfImplCorpusTypeTuple0,
    >,
>;

impl<T: Copy, U: Copy>
    __assignment<
        __traits_2<T, U>,
        __copy_constructor_2<__traits_2<T, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>>,
    >
{
    #[inline]
    pub unsafe fn with__move(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __copy_constructor_2::<
                __traits_2<T, U>,
                UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>,
            >::new_in_place_index_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type AssignmentTuple = __assignment<
    __traits_2<TupleVariant, TupleVariant>,
    __copy_constructor<__traits_2<TupleVariant, TupleVariant>, UnionTupleList>,
>;

#[cfg(feature = "unittests")]
pub type AssignmentElementOfImplCorpusTypeTuple = __assignment<
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_4>>,
    CopyConstructorElementOfImplCorpusTypeVariant,
>;

impl<T: Copy, U: Copy> __assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, __union<0, T, U, 1, 2>>> {
    #[inline]
    pub unsafe fn with__move(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: __copy_constructor_2::<__traits_2<T, U>, __union<0, T, U, 1, 2>>::new_in_place_index_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __assign_alt<const IP: usize, _Tp: Copy, _Arg: Copy>(
        this: *mut Self,
        __a: *mut __alt<IP, _Tp>,
        __arg: *mut _Tp,
    ) where
        Self: EmplaceI8<_Tp, IP, _Arg, ()>,
    {
        if (*this).base.base.base.base.base.index_2() == IP {
            (*__a).__value = *__arg;
        } else {
            <Self as EmplaceI8<_Tp, IP, _Arg, ()>>::__emplace(this, __arg);
        }
    }
}

pub type AssignmentTemporalErrorBool = __assignment<__traits_2<Ok<bool>, Err<TemporalError>>, CopyConstructorBool>;

pub type AssignmentTemporalErrorF64 = __assignment<__traits_2<Ok<f64>, Err<TemporalError>>, CopyConstructorF64>;

pub type AssignmentTemporalErrorIsize = __assignment<__traits_2<Ok<isize>, Err<TemporalError>>, CopyConstructorIsize>;

pub type AssignmentTemporalErrorI8 = __assignment<__traits_2<Ok<i8>, Err<TemporalError>>, CopyConstructorI8>;

pub type AssignmentTemporalErrorString =
    __assignment<__traits_2<Ok<string>, Err<TemporalError>>, CopyConstructorStringBasicString>;

pub type AssignmentTemporalErrorOwnedRelativeTo =
    __assignment<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>, CopyConstructorOwnedRelativeTo>;

pub type AssignmentTemporalErrorTimeZone =
    __assignment<__traits_2<Ok<TimeZone>, Err<TemporalError>>, CopyConstructorTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy>
    __assignment<_Traits, __copy_constructor_2<_Traits, UnionTriviallyAvailable<T, 0, U>>>
{
    #[inline]
    pub unsafe fn with__move_2(p1: in_place_index_t<0>, p2: *mut U) -> Self {
        Self {
            base: __copy_constructor_2::<_Traits, UnionTriviallyAvailable<T, 0, U>>::new_in_place_index_t_2(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type AssignmentValue =
    __assignment<__traits_2<Local<WasmModuleObject>, Local<Value>>, CopyConstructorWasmModuleObject>;

pub type AssignmentTimedHistogramUpdate = __assignment<
    __traits<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    CopyConstructorStatsCounterUpdate,
>;

impl AssignmentTimedHistogramUpdate {
    #[inline]
    pub unsafe fn with_histogram_update(p1: in_place_index_t<1>, p2: *mut TimedHistogramUpdate) -> Self {
        Self { base: CopyConstructorStatsCounterUpdate::new_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type AssignmentLargePageIterator = __assignment<
    __traits_2<PageIterator, LargePageIterator>,
    __copy_constructor_2<__traits_2<PageIterator, LargePageIterator>, UnionPageIterator>,
>;

pub type AssignmentAccountingAllocator = __assignment<
    __traits_2<*mut Zone, *mut AccountingAllocator>,
    __copy_constructor_2<__traits_2<*mut Zone, *mut AccountingAllocator>, UnionZone>,
>;

pub type AssignmentChangeOpAssumption = __assignment<
    __traits<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, *mut ChangeOpAssumption>,
    CopyConstructorChangeOpAssumption,
>;

pub type AssignmentChangeOpKind = __assignment<
    __traits<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind>,
    CopyConstructorChangeOpKind,
>;

pub type AssignmentRegisterRepresentation = __assignment<
    __traits<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, *mut RegisterRepresentation>,
    CopyConstructorRegisterRepresentation,
>;

pub type AssignmentWordBinopOpKind = __assignment<
    __traits<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, *mut WordBinopOpKind>,
    CopyConstructorWordBinopOpKind,
>;

pub type AssignmentWordRepresentation = __assignment<
    __traits<OptionMatchWildcard<WordRepresentation>, WordRepresentation, *mut WordRepresentation>,
    CopyConstructorWordRepresentation,
>;

pub type AssignmentOpIndex =
    __assignment<__traits<ValueMatchWildcardWord, OpIndex, *mut OpIndex>, CopyConstructorOpIndex>;

impl AssignmentOpIndex {
    #[inline]
    pub unsafe fn with_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self { base: CopyConstructorOpIndex::new_value_match_wildcard(p1, p2), _of: std::marker::PhantomData }
    }
}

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
pub type AssignmentStructType = __assignment<__traits<FunctionType, StructType, ArrayType>, CopyConstructorArrayType>;

#[cfg(feature = "unittests")]
pub type AssignmentRefType =
    __assignment<__traits_2<NumType, RefType>, __copy_constructor_2<__traits_2<NumType, RefType>, UnionNumType>>;

impl<T: Copy, U: Copy, V: Copy> __assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>> {
    #[inline]
    pub unsafe fn __emplace_0<_Args0: Copy>(this: *mut Self, __args: *mut T) -> *mut T
    where
        V: NewWithIsolate<in_place_index_t<0>, T, _Args0>,
        AccessUnion: GetAltUnionMut<V, 0, T, *mut V>,
    {
        __dtor_2::<__traits_2<T, U>, V>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_ptr_ptr_3::<V, in_place_index_t<0>, T, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits_0_2::<T, U, V>(this)).__value
    }
}

impl<T: Copy, _Args0: Copy, U: Copy>
    __assignment<__traits_2<T, _Args0>, __copy_constructor_2<__traits_2<T, _Args0>, U>>
{
    #[inline]
    pub unsafe fn __emplace<V: Copy>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        U: NewWithInPlaceIndexTAndArgs<1, _Args0, _Args0>,
        AccessUnion: GetAltUnionMut_2<U, 1, _Args0, *mut U, V>,
    {
        __dtor_2::<__traits_2<T, _Args0>, U>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union::<U, 1, _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_1,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*AccessBase::__get_alt_traits_1_2::<T, _Args0, U, V>(this)).__value
    }
}

impl<T: Copy, U: Copy, V: Copy, _Args0: Copy, W: Copy>
    __assignment<__traits_4<T, U, V, _Args0>, __copy_constructor<__traits_4<T, U, V, _Args0>, W>>
{
    #[inline]
    pub unsafe fn __emplace_3(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt<
                __traits_4<T, U, V, _Args0>,
                W,
                DestroyClosure<__traits_4<T, U, V, _Args0>>,
                *mut __dtor<__traits_4<T, U, V, _Args0>, W>,
            >,
        W: NewWithInPlaceIndexTAndArgs<3, *mut _Args0, _Args0>,
        AccessUnion: GetAltUnionMut_4<W, _Args0, *mut W, ()>,
    {
        __dtor::<__traits_4<T, U, V, _Args0>, W>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union::<W, 3, *mut _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_3,
            __args,
        );
        (*this).base.base.base.base.base.__index = 3;
        &raw mut (*AccessBase::__get_alt_traits_3::<__traits_4<T, U, V, _Args0>, W, _Args0, ()>(this)).__value
    }
}

impl<_Traits: Copy, T: Copy, U: Copy> __assignment<_Traits, __copy_constructor<_Traits, UnionAvailable<T, 0, U>>> {
    #[inline]
    pub unsafe fn __emplace_2_2<_Args0: Copy>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        VisitationBase: VisitAlt<
                _Traits,
                UnionAvailable<T, 0, U>,
                DestroyClosure<_Traits>,
                *mut __dtor<_Traits, UnionAvailable<T, 0, U>>,
            >,
        T: ConstructWithInPlaceIndexT<1, *mut _Args0, _Args0>,
        AccessUnion: GetAltUnionMut_2<T, 2, _Args0, *mut T, ()>,
    {
        __dtor::<_Traits, UnionAvailable<T, 0, U>>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_in_place_index_t_union_2::<UnionAvailable<T, 0, U>, 2, *mut _Args0, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_2,
            __args,
        );
        (*this).base.base.base.base.base.__index = 2;
        &raw mut (*AccessBase::__get_alt_traits_2::<_Traits, UnionAvailable<T, 0, U>, _Args0, *mut T>(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_0<_Args0: Copy>(this: *mut Self, __args: *mut U) -> *mut U
    where
        VisitationBase: VisitAlt<
                _Traits,
                UnionAvailable<T, 0, U>,
                DestroyClosure<_Traits>,
                *mut __dtor<_Traits, UnionAvailable<T, 0, U>>,
            >,
    {
        __dtor::<_Traits, UnionAvailable<T, 0, U>>::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_ptr_ptr_3::<UnionAvailable<T, 0, U>, in_place_index_t<0>, U, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits_0::<_Traits, UnionAvailable<T, 0, U>, U>(this)).__value
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>> {
    #[inline]
    pub unsafe fn __assign_alt<const IP: usize, _Tp: Copy, X: Copy>(
        this: *mut Self,
        __a: *mut __alt<IP, _Tp>,
        __arg: *mut _Tp,
    ) where
        _Tp: AssignMove<*mut _Tp, (), (), ()>,
        Self: Emplace<_Tp, IP, X>,
    {
        if __base::<W>::index(&raw const (*this).base.base.base.base.base) == IP {
            <_Tp as AssignMove<*mut _Tp, (), (), ()>>::assign_move(&raw mut (*__a).__value, __arg);
        } else {
            <Self as Emplace<_Tp, IP, X>>::__emplace(this, __arg);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __generic_assign(
        this: *mut Self,
        __that: *mut __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
    ) where
        VisitationBase: VisitAlt<__traits<T, U, V>, W, DestroyClosure<__traits<T, U, V>>, *mut __dtor<__traits<T, U, V>, W>>
            + VisitAltAtGenericAssignClosure<
                T,
                U,
                V,
                W,
                GenericAssignClosure<
                    __traits<T, U, V>,
                    __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
                    W,
                >,
                *mut Self,
            >,
    {
        if __base::<W>::valueless_by_exception(&raw const (*this).base.base.base.base.base)
            && __base::<W>::valueless_by_exception(__that as *const __base<W>)
        {
            // do nothing.
        } else if __base::<W>::valueless_by_exception(__that as *const __base<W>) {
            __dtor::<__traits<T, U, V>, W>::__destroy(&raw mut (*this).base.base.base.base);
        } else {
            <VisitationBase as VisitAltAtGenericAssignClosure<
                T,
                U,
                V,
                W,
                GenericAssignClosure<
                    __traits<T, U, V>,
                    __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
                    W,
                >,
                *mut Self,
            >>::__visit_alt_at(
                __base::<W>::index(__that as *const __base<W>),
                &mut GenericAssignClosure::<
                    __traits<T, U, V>,
                    __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericAssignClosure<_Traits, _That, T = UnionFunctionType> {
    pub this_: *mut __assignment<_Traits, __copy_constructor<_Traits, T>>,
    pub _of: std::marker::PhantomData<(_Traits, _That)>,
}

#[cfg(feature = "unittests")]
impl GenericAssignClosureMonostateCopyAssignment {
    #[inline]
    pub unsafe fn call<const N: usize, T: Copy>(
        this: *const Self,
        __this_alt: *mut __alt<N, T>,
        __that_alt: *const __alt<N, T>,
    ) where
        __assignment<TraitsASTNode, CopyConstructorASTNode>: AssignAlt<N, T, *const T>,
    {
        <__assignment<TraitsASTNode, CopyConstructorASTNode> as AssignAlt<N, T, *const T>>::__assign_alt(
            (*this).this_,
            __this_alt,
            &raw const (*__that_alt).__value,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    GenericAssignClosure<
        __traits<T, U, V>,
        __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
        W,
    >
{
    #[inline]
    pub unsafe fn call<const N: usize, X: Copy, Y: Copy>(
        this: *const Self,
        __this_alt: *mut __alt<N, X>,
        __that_alt: *mut __alt<N, X>,
    ) where
        X: AssignMove<*mut X, (), (), ()>,
        __assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>: Emplace<X, N, Y>,
    {
        __assignment::<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>::__assign_alt::<N, X, Y>(
            (*this).this_,
            __this_alt,
            &raw mut (*__that_alt).__value,
        );
    }
}

impl<T: Copy, _Args0: Copy, U: Copy, V: Copy> EmplaceI8<T, 0, _Args0, ()>
    for __assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>
where
    V: NewWithIsolate<in_place_index_t<0>, T, _Args0>,
    AccessUnion: GetAltUnionMut<V, 0, T, *mut V>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut T) -> *mut T {
        __assignment::<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>::__emplace_0::<_Args0>(this, __args)
    }
}

impl<_Args0: Copy, T: Copy, U: Copy, V: Copy> EmplaceI8<_Args0, 1, _Args0, V>
    for __assignment<__traits_2<T, _Args0>, __copy_constructor_2<__traits_2<T, _Args0>, U>>
where
    U: NewWithInPlaceIndexTAndArgs<1, _Args0, _Args0>,
    AccessUnion: GetAltUnionMut_2<U, 1, _Args0, *mut U, V>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<__traits_2<T, _Args0>, __copy_constructor_2<__traits_2<T, _Args0>, U>>::__emplace::<V>(
            this, __args,
        )
    }
}

impl<_Args0: Copy, _Traits: Copy, T: Copy> Emplace<_Args0, 0, ()>
    for __assignment<_Traits, __copy_constructor<_Traits, T>>
where
    VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
    *mut T: ConstructAt<in_place_index_t<0>, *mut _Args0, *const in_place_index_t<0>, _Args0>,
    AccessUnion: GetAltUnionMut<T, 0, _Args0, *mut T>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::__emplace_0_move::<_Args0>(this, __args)
    }
}

impl<_Args0: Copy, _Traits: Copy, T: Copy, U: Copy> Emplace<_Args0, 1, U>
    for __assignment<_Traits, __copy_constructor<_Traits, T>>
where
    VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
    T: NewWithInPlaceIndexTAndArgs<1, *mut _Args0, _Args0>,
    AccessUnion: GetAltUnionMut_2<T, 1, _Args0, *mut T, U>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::__emplace_1::<_Args0, U>(this, __args)
    }
}

impl<_Args0: Copy, _Traits: Copy, T: Copy, U: Copy> Emplace<_Args0, 2, U>
    for __assignment<_Traits, __copy_constructor<_Traits, T>>
where
    VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
    T: NewWithInPlaceIndexTAndArgs<2, *mut _Args0, _Args0>,
    AccessUnion: GetAltUnionMut_3<T, 2, _Args0, *mut T, U>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::__emplace::<_Args0, U>(this, __args)
    }
}

impl<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Emplace<_Args0, 3, ()>
    for __assignment<__traits_4<T, U, V, _Args0>, __copy_constructor<__traits_4<T, U, V, _Args0>, W>>
where
    VisitationBase: VisitAlt<
            __traits_4<T, U, V, _Args0>,
            W,
            DestroyClosure<__traits_4<T, U, V, _Args0>>,
            *mut __dtor<__traits_4<T, U, V, _Args0>, W>,
        >,
    W: NewWithInPlaceIndexTAndArgs<3, *mut _Args0, _Args0>,
    AccessUnion: GetAltUnionMut_4<W, _Args0, *mut W, ()>,
{
    #[inline(always)]
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __assignment::<__traits_4<T, U, V, _Args0>, __copy_constructor<__traits_4<T, U, V, _Args0>, W>>::__emplace_3(
            this, __args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as Emplace<ElementOfImplCorpusType, 0, ()>: __emplace(this: *mut Self, __args: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType = __assignment::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::__emplace);
#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as Emplace<ElementOfImplCorpusType, 1, ()>: __emplace(this: *mut Self, __args: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType = __assignment::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::__emplace_element_of_impl_corpus_type);
#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as Emplace<tuple_13<ElementOfImplCorpusType, u8, bool>, 2, ()>: __emplace(this: *mut Self, __args: *mut tuple_13<ElementOfImplCorpusType, u8, bool>) -> *mut tuple_13<ElementOfImplCorpusType, u8, bool> = __assignment::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::__emplace_element_of_impl_corpus_type_tuple);

pub trait EmplaceI8<T, const IP: usize, _Args0, U>: Sized {
    unsafe fn __emplace(this: *mut Self, __args: *mut T) -> *mut T;
}

pub trait Emplace<_Args0, const IP: usize, T>: Sized {
    unsafe fn __emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0;
}

#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsASTNode, CopyConstructorASTNode> as AssignAlt<0, monostate, *const monostate>: __assign_alt(this: *mut Self, __a: *mut __alt<0, monostate>, __arg: *const monostate) = __assignment::<TraitsASTNode, CopyConstructorASTNode>::__assign_alt_monostate);
#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsASTNode, CopyConstructorASTNode> as AssignAlt<1, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>: __assign_alt(this: *mut Self, __a: *mut AltRegexpDFAEdge, __arg: *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>) = __assignment::<TraitsASTNode, CopyConstructorASTNode>::__assign_alt_regexp_dfa_edge);
#[cfg(feature = "unittests")]
rt::forward!(__assignment<TraitsASTNode, CopyConstructorASTNode> as AssignAlt<2, vector<ASTNode, allocator<ASTNode>>, *const vector<ASTNode, allocator<ASTNode>>>: __assign_alt(this: *mut Self, __a: *mut AltASTNode, __arg: *const vector<ASTNode, allocator<ASTNode>>) = __assignment::<TraitsASTNode, CopyConstructorASTNode>::__assign_alt_ast_node);

pub trait VisitAltAtGenericAssignClosure<T, U, V, W, _Visitor, _Vs0>: Sized {
    unsafe fn __visit_alt_at(
        __index: usize,
        __visitor: *mut _Visitor,
        __vs: _Vs0,
        __vs_2: *mut __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
    );
}

#[cfg(feature = "unittests")]
pub trait AssignAlt<const IP: usize, _Tp, _Arg>: Sized {
    unsafe fn __assign_alt(
        this: *mut __assignment<TraitsASTNode, CopyConstructorASTNode>,
        __a: *mut __alt<IP, _Tp>,
        __arg: _Arg,
    );
}

#[cfg(feature = "unittests")]
pub type GenericAssignClosureFunctionType =
    GenericAssignClosure<__traits<FunctionType, StructType, ArrayType>, MoveAssignmentArrayType>;

#[cfg(feature = "unittests")]
pub type GenericAssignClosureMonostateMoveAssignment = GenericAssignClosure<
    TraitsASTNode,
    __move_assignment<TraitsASTNode, CopyConstructorASTNode>,
    UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
>;

#[cfg(feature = "unittests")]
pub type GenericAssignClosureMonostateCopyAssignment = GenericAssignClosure<
    TraitsASTNode,
    *const __copy_assignment<TraitsASTNode, CopyConstructorASTNode>,
    UnionAvailable<UnionRegexpDFAEdge, 0, monostate>,
>;

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy>
    CallWith2Ops_2<*mut __alt<N, T>, *const __alt<N, T>, __alt<N, T>, *const __alt<N, T>, 0, 0, 0, 0, 0, 0, ()>
    for GenericAssignClosureMonostateCopyAssignment
where
    __assignment<TraitsASTNode, CopyConstructorASTNode>: AssignAlt<N, T, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __this_alt: *mut __alt<N, T>, __that_alt: *const __alt<N, T>) {
        GenericAssignClosureMonostateCopyAssignment::call::<N, T>(this, __this_alt, __that_alt)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, X: Copy, T: Copy, U: Copy, V: Copy, W: Copy, Y: Copy>
    CallWith2Ops_2<*mut __alt<N, X>, *mut __alt<N, X>, __alt<N, X>, __alt<N, X>, 0, 0, 0, 0, 0, 0, Y>
    for GenericAssignClosure<
        __traits<T, U, V>,
        __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
        W,
    >
where
    X: AssignMove<*mut X, (), (), ()>,
    __assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>: Emplace<X, N, Y>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __this_alt: *mut __alt<N, X>, __that_alt: *mut __alt<N, X>) {
        GenericAssignClosure::<
            __traits<T, U, V>,
            __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
            W,
        >::call::<N, X, Y>(this, __this_alt, __that_alt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_2<_Traits, T> {
    pub base: __assignment<_Traits, __copy_constructor_2<_Traits, T>>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy, T: Copy> __move_assignment_2<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexT<N, U, V>,
    {
        Self {
            base: __assignment::<_Traits, __copy_constructor_2<_Traits, T>>::with_::<N, U, V>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveAssignmentBinaryOperationHint = __move_assignment_2<
    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
    UnionMonostateTriviallyAvailable,
>;

pub type MoveAssignmentBool = __move_assignment_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

impl<T: Copy, U: Copy>
    __move_assignment_2<__traits_2<T, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_move(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __assignment::<
                __traits_2<T, U>,
                __copy_constructor_2<
                    __traits_2<T, U>,
                    UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>,
                >,
            >::with__move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveAssignmentF64 = __move_assignment_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type MoveAssignmentIsize = __move_assignment_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type MoveAssignmentI8I8 = __move_assignment_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type MoveAssignmentTimeZone = __move_assignment_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __move_assignment_2<_Traits, UnionTriviallyAvailable<T, 0, U>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_move_2(p1: in_place_index_t<0>, p2: *mut U) -> Self {
        Self {
            base:
                __assignment::<_Traits, __copy_constructor_2<_Traits, UnionTriviallyAvailable<T, 0, U>>>::with__move_2(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

pub type MoveAssignmentWasmModuleObject =
    __move_assignment_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type MoveAssignmentStatsCounterUpdate = __move_assignment_2<
    __traits<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

impl MoveAssignmentStatsCounterUpdate {
    #[inline]
    pub unsafe fn new_histogram_update(p1: in_place_index_t<1>, p2: *mut TimedHistogramUpdate) -> Self {
        Self { base: AssignmentTimedHistogramUpdate::with_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type MoveAssignmentChangeOpAssumption = __move_assignment_2<
    __traits<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, *mut ChangeOpAssumption>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type MoveAssignmentChangeOpKind = __move_assignment_2<
    __traits<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type MoveAssignmentRegisterRepresentation = __move_assignment_2<
    __traits<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, *mut RegisterRepresentation>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type MoveAssignmentWordBinopOpKind = __move_assignment_2<
    __traits<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, *mut WordBinopOpKind>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type MoveAssignmentWordRepresentation = __move_assignment_2<
    __traits<OptionMatchWildcard<WordRepresentation>, WordRepresentation, *mut WordRepresentation>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type MoveAssignmentOpIndexF32 =
    __move_assignment_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type MoveAssignmentOpIndex =
    __move_assignment_2<__traits<ValueMatchWildcardWord, OpIndex, *mut OpIndex>, UnionValueMatchWildcard>;

impl MoveAssignmentOpIndex {
    #[inline]
    pub unsafe fn new_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self { base: AssignmentOpIndex::with_value_match_wildcard(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type MoveAssignmentOpIndexU32 =
    __move_assignment_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type MoveAssignmentOpIndexUsize =
    __move_assignment_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

impl<T: Copy> __move_assignment_2<__traits_2<WasmValue, T>, __union<0, WasmValue, T, 1, 2>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_wasm_value(p1: in_place_index_t<0>, p2: *mut WasmValue) -> Self {
        Self {
            base: __assignment::<
                __traits_2<WasmValue, T>,
                __copy_constructor_2<__traits_2<WasmValue, T>, __union<0, WasmValue, T, 1, 2>>,
            >::with__move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment<_Traits, T> {
    pub base: __assignment<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

#[cfg(feature = "unittests")]
pub type MoveAssignmentCopyableAny =
    __move_assignment<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyConstructorCopyableAny>;

impl<_Traits: Copy, T: Copy> __move_assignment<_Traits, T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: NewInPlaceIndexTI8<N, U, V>,
    {
        Self { base: __assignment::<_Traits, T>::with_::<N, U, V>(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_2,
    {
        __assignment::<_Traits, T>::destroy(this as *mut __assignment<_Traits, T>);
    }
}

impl<_Traits: Copy, T: Copy> __move_assignment<_Traits, __copy_constructor<_Traits, T>> {
    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: *mut U)
    where
        __base<T>: Construct<N, U>,
    {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::construct::<N, U>(
            this as *mut __assignment<_Traits, __copy_constructor<_Traits, T>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        T: NewWithZone<in_place_index_t<0>, (), false, (), (), false>,
    {
        Self { base: __assignment::<_Traits, __copy_constructor<_Traits, T>>::new(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAtCopyConstructor<
                _Traits,
                T,
                GenericConstructClosure<_Traits, *const __copy_constructor<_Traits, T>, T>,
            >,
    {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_copy(
            this as *mut __assignment<_Traits, __copy_constructor<_Traits, T>>,
            other as *const __assignment<_Traits, __copy_constructor<_Traits, T>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAt<_Traits, T, GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>>,
    {
        __assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_move(
            this as *mut __assignment<_Traits, __copy_constructor<_Traits, T>>,
            other as *mut __assignment<_Traits, __copy_constructor<_Traits, T>>,
        );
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
    __traits_2<tuple_1_4, tuple::TupleElementOfImplCorpusTypeVariant>,
    __copy_constructor_2<
        __traits_2<tuple_1_4, tuple::TupleElementOfImplCorpusTypeVariant>,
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
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_4>>,
    CopyConstructorElementOfImplCorpusTypeVariant,
>;

pub type MoveAssignmentString =
    __move_assignment<__traits_2<Ok<string>, Err<TemporalError>>, CopyConstructorStringBasicString>;

pub type MoveAssignmentOwnedRelativeTo =
    __move_assignment<__traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>, CopyConstructorOwnedRelativeTo>;

#[cfg(feature = "unittests")]
pub type MoveAssignmentArrayType =
    __move_assignment<__traits<FunctionType, StructType, ArrayType>, CopyConstructorArrayType>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __that: *mut Self) -> *mut Self
    where
        VisitationBase: VisitAlt<__traits<T, U, V>, W, DestroyClosure<__traits<T, U, V>>, *mut __dtor<__traits<T, U, V>, W>>
            + VisitAltAtGenericAssignClosure<
                T,
                U,
                V,
                W,
                GenericAssignClosure<__traits<T, U, V>, Self, W>,
                *mut __assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
            >,
    {
        __assignment::<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>::__generic_assign(
            this as *mut __assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
            __that,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_2<_Traits, T> {
    pub base: __move_assignment_2<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy, T: Copy> __copy_assignment_2<_Traits, T> {
    #[inline]
    pub unsafe fn new<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        __base<T>: NewInPlaceIndexT<N, U, V>,
    {
        Self { base: __move_assignment_2::<_Traits, T>::new::<N, U, V>(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CopyAssignmentBinaryOperationHint = __copy_assignment_2<
    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
    UnionMonostateTriviallyAvailable,
>;

pub type CopyAssignmentBool = __copy_assignment_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

impl<T: Copy, U: Copy>
    __copy_assignment_2<__traits_2<T, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_move(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __move_assignment_2::<
                __traits_2<T, U>,
                UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, T>,
            >::new_in_place_index_t_move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type CopyAssignmentF64 = __copy_assignment_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type CopyAssignmentIsize = __copy_assignment_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type CopyAssignmentI8I8 = __copy_assignment_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type CopyAssignmentTimeZone = __copy_assignment_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

impl<_Traits: Copy, T: Copy, U: Copy> __copy_assignment_2<_Traits, UnionTriviallyAvailable<T, 0, U>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_move_2(p1: in_place_index_t<0>, p2: *mut U) -> Self {
        Self {
            base: __move_assignment_2::<_Traits, UnionTriviallyAvailable<T, 0, U>>::new_in_place_index_t_move_2(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type CopyAssignmentWasmModuleObject =
    __copy_assignment_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type CopyAssignmentStatsCounterUpdate = __copy_assignment_2<
    __traits<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

impl CopyAssignmentStatsCounterUpdate {
    #[inline]
    pub unsafe fn new_histogram_update(p1: in_place_index_t<1>, p2: *mut TimedHistogramUpdate) -> Self {
        Self { base: MoveAssignmentStatsCounterUpdate::new_histogram_update(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CopyAssignmentChangeOpAssumption = __copy_assignment_2<
    __traits<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, *mut ChangeOpAssumption>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type CopyAssignmentChangeOpKind = __copy_assignment_2<
    __traits<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type CopyAssignmentRegisterRepresentation = __copy_assignment_2<
    __traits<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, *mut RegisterRepresentation>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type CopyAssignmentWordBinopOpKind = __copy_assignment_2<
    __traits<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, *mut WordBinopOpKind>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type CopyAssignmentWordRepresentation = __copy_assignment_2<
    __traits<OptionMatchWildcard<WordRepresentation>, WordRepresentation, *mut WordRepresentation>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type CopyAssignmentOpIndexF32 =
    __copy_assignment_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type CopyAssignmentOpIndex =
    __copy_assignment_2<__traits<ValueMatchWildcardWord, OpIndex, *mut OpIndex>, UnionValueMatchWildcard>;

impl CopyAssignmentOpIndex {
    #[inline]
    pub unsafe fn new_value_match_wildcard(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self { base: MoveAssignmentOpIndex::new_value_match_wildcard(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type CopyAssignmentOpIndexU32 =
    __copy_assignment_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type CopyAssignmentOpIndexUsize =
    __copy_assignment_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

impl<T: Copy> __copy_assignment_2<__traits_2<WasmValue, T>, __union<0, WasmValue, T, 1, 2>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_wasm_value(p1: in_place_index_t<0>, p2: *mut WasmValue) -> Self {
        Self { base: __move_assignment_2::<__traits_2<WasmValue, T>, __union<0, WasmValue, T, 1, 2>>::new_in_place_index_t_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8_2<N, U, V>
    for __copy_assignment_2<_Traits, T>
where
    __base<T>: NewInPlaceIndexT<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self { __copy_assignment_2::<_Traits, T>::new::<N, U, V>(p1, p2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment<_Traits, T> {
    pub base: __move_assignment<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

#[cfg(feature = "unittests")]
pub type CopyAssignmentCopyableAny =
    __copy_assignment<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyConstructorCopyableAny>;

impl<_Traits: Copy, T: Copy> __copy_assignment<_Traits, T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: NewInPlaceIndexTI8<N, U, V>,
    {
        Self { base: __move_assignment::<_Traits, T>::with_::<N, U, V>(p1, p2), _of: std::marker::PhantomData }
    }
}

impl<_Traits: Copy, T: Copy> __copy_assignment<_Traits, __copy_constructor<_Traits, T>> {
    #[inline]
    pub unsafe fn construct<const N: usize, U: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: *mut U)
    where
        __base<T>: Construct<N, U>,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::construct::<N, U>(
            this as *mut __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        T: NewWithZone<in_place_index_t<0>, (), false, (), (), false>,
    {
        Self {
            base: __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::new(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAtCopyConstructor<
                _Traits,
                T,
                GenericConstructClosure<_Traits, *const __copy_constructor<_Traits, T>, T>,
            >,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_copy(
            this as *mut __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
            other as *const __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        T: New,
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>
            + VisitAltAt<_Traits, T, GenericConstructClosure<_Traits, __move_constructor<_Traits, T>, T>>,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::construct_move(
            this as *mut __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
            other as *mut __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
        T: Destroy,
    {
        __move_assignment::<_Traits, __copy_constructor<_Traits, T>>::destroy(
            this as *mut __move_assignment<_Traits, __copy_constructor<_Traits, T>>,
        );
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
    __traits_2<tuple_1_4, tuple::TupleElementOfImplCorpusTypeVariant>,
    __copy_constructor_2<
        __traits_2<tuple_1_4, tuple::TupleElementOfImplCorpusTypeVariant>,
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
    __traits_2<TupleElementOfImplCorpusTypeVariant, TupleTuple<tuple_1_4>>,
    CopyConstructorElementOfImplCorpusTypeVariant,
>;

pub type CopyAssignmentString =
    __copy_assignment<__traits_2<Ok<string>, Err<TemporalError>>, CopyConstructorStringBasicString>;

#[cfg(feature = "unittests")]
pub type CopyAssignmentArrayType =
    __copy_assignment<__traits<FunctionType, StructType, ArrayType>, CopyConstructorArrayType>;

impl<const N: usize, U: Copy, _Traits: Copy, T: Copy, V: Copy> NewInPlaceIndexTI8_2<N, U, V>
    for __copy_assignment<_Traits, T>
where
    T: NewInPlaceIndexTI8<N, U, V>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: U) -> Self { __copy_assignment::<_Traits, T>::with_::<N, U, V>(p1, p2) }
}

impl<_Traits: Copy, T: Copy> Destroy_3 for __copy_assignment<_Traits, __copy_constructor<_Traits, T>>
where
    VisitationBase: VisitAlt<_Traits, T, DestroyClosure<_Traits>, *mut __dtor<_Traits, T>>,
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __copy_assignment::<_Traits, __copy_constructor<_Traits, T>>::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __copy_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self
    where
        VisitationBase: VisitAlt<__traits<T, U, V>, W, DestroyClosure<__traits<T, U, V>>, *mut __dtor<__traits<T, U, V>, W>>
            + VisitAltAtGenericAssignClosure<
                T,
                U,
                V,
                W,
                GenericAssignClosure<
                    __traits<T, U, V>,
                    __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
                    W,
                >,
                *mut __assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
            >,
    {
        __move_assignment::<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>::assign_move(
            this as *mut __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
            other as *mut __move_assignment<__traits<T, U, V>, __copy_constructor<__traits<T, U, V>, W>>,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyAssignmentOkTraits<_Traits, T> {
    pub base: __move_assignment<_Traits, CopyConstructorOkTraits<_Traits, T>>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<T: Copy, U: Copy, V: Copy> CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V> {
    #[inline]
    pub unsafe fn new<const N: usize, W: Copy, X: Copy>(p1: in_place_index_t<N>, p2: W) -> Self
    where
        __base<V>: NewInPlaceIndexT<N, W, X>,
    {
        Self { base: __move_assignment::<__traits_2<Ok<T>, Err<U>>, CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V>>::with_::<N, W, X>(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<
                __traits_2<Ok<T>, Err<U>>,
                V,
                DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
                *mut __dtor<__traits_2<Ok<T>, Err<U>>, V>,
            >,
        V: Destroy,
    {
        __move_assignment::<__traits_2<Ok<T>, Err<U>>, CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V>>::destroy(
            this as *mut __move_assignment<
                __traits_2<Ok<T>, Err<U>>,
                CopyConstructorOkTraits<__traits_2<Ok<T>, Err<U>>, V>,
            >,
        );
    }
}

pub type CopyAssignmentOwnedRelativeTo = CopyAssignmentOkTraits<
    __traits_2<Ok<OwnedRelativeTo>, Err<TemporalError>>,
    UnionAvailable_3<4, 0, Ok<OwnedRelativeTo>>,
>;

impl<const N: usize, W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> NewInPlaceIndexTI8_2<N, W, X>
    for CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>
where
    __base<V>: NewInPlaceIndexT<N, W, X>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<N>, p2: W) -> Self {
        CopyAssignmentOkTraits::<__traits_2<Ok<T>, Err<U>>, V>::new::<N, W, X>(p1, p2)
    }
}

impl<T: Copy, U: Copy, V: Copy> Destroy_3 for CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>
where
    VisitationBase: VisitAlt<
            __traits_2<Ok<T>, Err<U>>,
            V,
            DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
            *mut __dtor<__traits_2<Ok<T>, Err<U>>, V>,
        >,
    V: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CopyAssignmentOkTraits::<__traits_2<Ok<T>, Err<U>>, V>::destroy(this) }
}

pub trait NewInPlaceIndexTI8_2<const N: usize, T, U>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, p2: T) -> Self;
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl<T> {
    pub base: T,
}

pub type ImplElementOfImplCorpusType = __impl<__copy_assignment_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

impl<T: Copy> __impl<T> {
    #[inline]
    pub unsafe fn with_<const N: usize, U: Copy, V: Copy>(p1: in_place_index_t<N>, p2: U) -> Self
    where
        T: NewInPlaceIndexTI8_2<N, U, V>,
    {
        Self { base: <T as NewInPlaceIndexTI8_2<N, U, V>>::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_3,
    {
        <T as Destroy_3>::destroy(this as *mut T);
    }
}

impl<T: Copy, U: Copy> __impl<__copy_assignment<T, __copy_constructor<T, U>>> {
    #[inline]
    pub unsafe fn construct<const N: usize, V: Copy>(this: *mut Self, p1: in_place_index_t<N>, p2: *mut V)
    where
        __base<U>: Construct<N, V>,
    {
        __copy_assignment::<T, __copy_constructor<T, U>>::construct::<N, V>(
            this as *mut __copy_assignment<T, __copy_constructor<T, U>>,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self
    where
        U: NewWithZone<in_place_index_t<0>, (), false, (), (), false>,
    {
        Self { base: __copy_assignment::<T, __copy_constructor<T, U>>::new(p1) }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        U: New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>
            + VisitAltAtCopyConstructor<T, U, GenericConstructClosure<T, *const __copy_constructor<T, U>, U>>,
    {
        __copy_assignment::<T, __copy_constructor<T, U>>::construct_copy(
            this as *mut __copy_assignment<T, __copy_constructor<T, U>>,
            other as *const __copy_assignment<T, __copy_constructor<T, U>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        U: New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>
            + VisitAltAt<T, U, GenericConstructClosure<T, __move_constructor<T, U>, U>>,
    {
        __copy_assignment::<T, __copy_constructor<T, U>>::construct_move(
            this as *mut __copy_assignment<T, __copy_constructor<T, U>>,
            other as *mut __copy_assignment<T, __copy_constructor<T, U>>,
        );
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
            UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, _Types1, 2>, 0, _Types0>,
        >,
    >
{
    #[inline]
    pub unsafe fn with__move(p1: in_place_index_t<1>, p2: *mut _Types1) -> Self {
        Self {
            base: __copy_assignment_2::<
                __traits_2<_Types0, _Types1>,
                UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, _Types1, 2>, 0, _Types0>,
            >::new_in_place_index_t_move(p1, p2),
        }
    }
}

impl<T: Copy, U: Copy, _Types0: Copy> __impl<__copy_assignment_2<T, UnionTriviallyAvailable<U, 0, _Types0>>> {
    #[inline]
    pub unsafe fn with__move_2(p1: in_place_index_t<0>, p2: *mut _Types0) -> Self {
        Self {
            base: __copy_assignment_2::<T, UnionTriviallyAvailable<U, 0, _Types0>>::new_in_place_index_t_move_2(p1, p2),
        }
    }
}

impl __impl<CopyAssignmentStatsCounterUpdate> {
    #[inline]
    pub unsafe fn with_timed_histogram_update(p1: in_place_index_t<1>, p2: *mut TimedHistogramUpdate) -> Self {
        Self { base: CopyAssignmentStatsCounterUpdate::new_histogram_update(p1, p2) }
    }
}

pub type ImplLargePageIterator =
    __impl<__copy_assignment_2<__traits_2<PageIterator, LargePageIterator>, UnionPageIterator>>;

pub type ImplAccountingAllocator =
    __impl<__copy_assignment_2<__traits_2<*mut Zone, *mut AccountingAllocator>, UnionZone>>;

impl __impl<CopyAssignmentOpIndex> {
    #[inline]
    pub unsafe fn with_op_index(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self { base: CopyAssignmentOpIndex::new_value_match_wildcard(p1, p2) }
    }
}

pub type ImplFlag = __impl<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>>;

pub type ImplU32GenericKind = __impl<__copy_assignment_2<__traits_2<GenericKind, u32>, UnionGenericKind>>;

#[cfg(feature = "testing")]
pub type ImplPrintSymbol = __impl<__copy_assignment_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>;

impl<_Types1: Copy> __impl<__copy_assignment_2<__traits_2<WasmValue, _Types1>, __union<0, WasmValue, _Types1, 1, 2>>> {
    #[inline]
    pub unsafe fn with_wasm_value(p1: in_place_index_t<0>, p2: *mut WasmValue) -> Self {
        Self { base: __copy_assignment_2::<__traits_2<WasmValue, _Types1>, __union<0, WasmValue, _Types1, 1, 2>>::new_in_place_index_t_wasm_value(p1, p2) }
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
            __traits<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
        >,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self
    where
        VisitationBase: VisitAlt<
                __traits<_Types0, _Types1, _Types2>,
                T,
                DestroyClosure<__traits<_Types0, _Types1, _Types2>>,
                *mut __dtor<__traits<_Types0, _Types1, _Types2>, T>,
            > + VisitAltAtGenericAssignClosure<
                _Types0,
                _Types1,
                _Types2,
                T,
                GenericAssignClosure<
                    __traits<_Types0, _Types1, _Types2>,
                    __move_assignment<
                        __traits<_Types0, _Types1, _Types2>,
                        __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
                    >,
                    T,
                >,
                *mut __assignment<
                    __traits<_Types0, _Types1, _Types2>,
                    __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
                >,
            >,
    {
        __copy_assignment::<
            __traits<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
        >::assign_move(
            this as *mut __copy_assignment<
                __traits<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
            >,
            other
                as *mut __copy_assignment<
                    __traits<_Types0, _Types1, _Types2>,
                    __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
                >,
        );
        this
    }
}

impl<_Types0: Copy, _Types1: Copy>
    __impl<__copy_assignment_2<__traits_2<_Types0, _Types1>, __union<0, _Types0, _Types1, 1, 2>>>
{
    #[inline]
    pub unsafe fn __assign<_Arg: Copy>(this: *mut Self, __arg: *mut _Types0) {
        __assignment::<
            __traits_2<_Types0, _Types1>,
            __copy_constructor_2<__traits_2<_Types0, _Types1>, __union<0, _Types0, _Types1, 1, 2>>,
        >::__assign_alt::<0, _Types0, _Arg>(
            &raw mut (*this).base.base.base,
            AccessBase::__get_alt_impl_ref_0::<_Types0, _Types1, __union<0, _Types0, _Types1, 1, 2>>(this),
            __arg,
        );
    }
}

impl ImplLargePageIterator {
    #[inline]
    pub unsafe fn __assign_large_page_iterator(this: *mut Self, __arg: *mut LargePageIterator) {
        AssignmentLargePageIterator::__assign_alt::<1, LargePageIterator, LargePageIterator>(
            &raw mut (*this).base.base.base,
            AccessBase::__get_alt_impl_ref_1::<
                __traits_2<PageIterator, LargePageIterator>,
                UnionPageIterator,
                LargePageIterator,
                (),
            >(this),
            __arg,
        );
    }
}

#[cfg(feature = "fuzzers")]
rt::forward!(__impl<CopyAssignmentI8I32> as Assign<*mut i32, 0>: __assign(this: *mut Self, __arg: *mut i32) = __impl::<CopyAssignmentI8I32>::__assign);
#[cfg(feature = "fuzzers")]
rt::forward!(__impl<CopyAssignmentI8I32> as Assign<*const i8, 1>: __assign(this: *mut Self, __arg: *const i8) = __impl::<CopyAssignmentI8I32>::__assign_str);

impl<_Types0: Copy, _Arg: Copy, _Types1: Copy> AssignPageIterator<_Types0, 0, _Arg>
    for __impl<__copy_assignment_2<__traits_2<_Types0, _Types1>, __union<0, _Types0, _Types1, 1, 2>>>
{
    #[inline(always)]
    unsafe fn __assign(this: *mut Self, __arg: *mut _Types0) {
        __impl::<__copy_assignment_2<__traits_2<_Types0, _Types1>, __union<0, _Types0, _Types1, 1, 2>>>::__assign::<_Arg>(
            this, __arg,
        )
    }
}

rt::forward!(ImplLargePageIterator as AssignPageIterator<LargePageIterator, 1, LargePageIterator>: __assign(this: *mut Self, __arg: *mut LargePageIterator) = Self::__assign_large_page_iterator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_2<T, U> {
    pub __impl: __impl<__copy_assignment_2<T, U>>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant<T, U> {
    pub __impl: __impl<__copy_assignment<T, U>>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type VariantCopyableAny =
    variant<__traits_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyConstructorCopyableAny>;

#[cfg(feature = "unittests")]
pub type VariantI8TupleU8 = variant<TraitsI8U8, __copy_constructor<TraitsI8U8, UnionAvailable<UnionI8VariantU8, 0>>>;

#[cfg(feature = "unittests")]
pub type VariantI8TupleU16 =
    variant<TraitsI8U16, __copy_constructor<TraitsI8U16, UnionAvailable<UnionI8VariantU16, 0>>>;

pub type VariantRegister = variant<__traits_2<i32, pair<Register, ValueKind>>, CopyConstructorRegister>;

pub type VariantI8I32 =
    variant<__traits_2<i32, string>, __copy_constructor<__traits_2<i32, string>, UnionI32Available>>;

pub type VariantBinaryOperationHint =
    variant_2<__traits<monostate, CompareOperationHint, BinaryOperationHint>, UnionMonostateTriviallyAvailable>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_3<const N: usize, T> {
    pub _empty: [u8; N],
    pub __impl: __impl<T>,
}

#[cfg(feature = "unittests")]
pub type VariantElementOfImplCorpusType = variant_3<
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

pub type VariantBool = variant_2<__traits_2<Ok<bool>, Err<TemporalError>>, UnionBool>;

pub type VariantF64 = variant_2<__traits_2<Ok<f64>, Err<TemporalError>>, UnionOk<Ok<f64>>>;

pub type VariantIsize = variant_2<__traits_2<Ok<isize>, Err<TemporalError>>, UnionOk<Ok<isize>>>;

pub type VariantI8I8 = variant_2<__traits_2<Ok<i8>, Err<TemporalError>>, UnionI8Ok>;

pub type VariantString = variant<__traits_2<Ok<string>, Err<TemporalError>>, CopyConstructorStringBasicString>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOk<_Types0, _Types1, T = UnionAvailable_3<4, 0, _Types0, UnionAvailable_4<1, _Types1, 2>>> {
    pub __impl: __impl<CopyAssignmentOkTraits<__traits_2<_Types0, _Types1>, T>>,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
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

pub type VariantTimeZone = variant_2<__traits_2<Ok<TimeZone>, Err<TemporalError>>, UnionTimeZone>;

pub type VariantWasmModuleObject = variant_2<__traits_2<Local<WasmModuleObject>, Local<Value>>, UnionWasmModuleObject>;

pub type VariantStatsCounterUpdate = variant_2<
    __traits<HistogramUpdate, TimedHistogramUpdate, StatsCounterUpdate>,
    UnionTriviallyAvailable<UnionTimedHistogramUpdate, 0, HistogramUpdate>,
>;

pub type VariantChangeOpAssumption = variant_2<
    __traits<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, *mut ChangeOpAssumption>,
    UnionOptionMatchWildcardChangeOpAssumption,
>;

pub type VariantChangeOpKind = variant_2<
    __traits<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, *mut ChangeOpKind>,
    UnionOptionMatchWildcardChangeOpKind,
>;

pub type VariantRegisterRepresentation = variant_2<
    __traits<OptionMatchWildcard<RegisterRepresentation>, RegisterRepresentation, *mut RegisterRepresentation>,
    UnionOptionMatchWildcardRegisterRepresentation,
>;

pub type VariantWordBinopOpKind = variant_2<
    __traits<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, *mut WordBinopOpKind>,
    UnionOptionMatchWildcardWordBinopOpKind,
>;

pub type VariantWordRepresentation = variant_2<
    __traits<OptionMatchWildcard<WordRepresentation>, WordRepresentation, *mut WordRepresentation>,
    UnionOptionMatchWildcardWordRepresentation,
>;

pub type VariantOpIndexF32 =
    variant_2<TraitsOpIndexF32, __union_0<UnionOpIndexPtrF32, OpIndex, ValueMatchWildcard<Float32>>>;

pub type VariantOpIndex = variant_2<__traits<ValueMatchWildcardWord, OpIndex, *mut OpIndex>, UnionValueMatchWildcard>;

pub type VariantOpIndexU32 =
    variant_2<TraitsOpIndexU32, __union_0<UnionOpIndexPtrU32, OpIndex, ValueMatchWildcard<Word32>>>;

pub type VariantOpIndexUsize =
    variant_2<TraitsOpIndexUsize, __union_0<UnionOpIndexPtrUsize, OpIndex, ValueMatchWildcard<Word64>>>;

#[cfg(feature = "unittests")]
pub type VariantNumType = variant_3<4, __copy_assignment_2<__traits_2<NumType, RefType>, UnionNumType>>;

impl<T: Copy, U: Copy> variant<T, __copy_constructor<T, U>> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        U: NewWithZone<in_place_index_t<0>, (), false, (), (), false>,
    {
        Self {
            __impl: __impl::<__copy_assignment<T, __copy_constructor<T, U>>>::new(IN_PLACE_INDEX_0),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        U: New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>
            + VisitAltAtCopyConstructor<T, U, GenericConstructClosure<T, *const __copy_constructor<T, U>, U>>,
    {
        __impl::<__copy_assignment<T, __copy_constructor<T, U>>>::construct_copy(
            &raw mut (*this).__impl,
            &raw const (*other).__impl,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        U: New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>
            + VisitAltAt<T, U, GenericConstructClosure<T, __move_constructor<T, U>, U>>,
    {
        __impl::<__copy_assignment<T, __copy_constructor<T, U>>>::construct_move(
            &raw mut (*this).__impl,
            &raw mut (*other).__impl,
        );
    }

    #[inline]
    pub unsafe fn construct<_Types1: Copy>(this: *mut Self, p1: in_place_index_t<1>, __args: *mut _Types1)
    where
        U: ConstructWithInPlaceIndexT<1, *mut _Types1, _Types1>,
    {
        __impl::<__copy_assignment<T, __copy_constructor<T, U>>>::construct::<1, _Types1>(
            &raw mut (*this).__impl,
            IN_PLACE_INDEX_1,
            __args,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>,
        U: Destroy,
    {
        __impl::<__copy_assignment<T, __copy_constructor<T, U>>>::destroy(&raw mut (*this).__impl);
    }

    #[inline]
    pub unsafe fn emplace_with_args_1<_Types1: Copy, V: Copy>(this: *mut Self, __args: *mut _Types1) -> *mut _Types1
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>,
        U: ConstructWithInPlaceIndexT<1, *mut _Types1, _Types1>,
        AccessUnion: GetAltUnionMut_2<U, 1, _Types1, *mut U, V>,
    {
        __assignment::<T, __copy_constructor<T, U>>::__emplace_1_2::<_Types1, V>(
            &raw mut (*this).__impl.base.base.base,
            __args,
        )
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base::<U>::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base::<U>::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    variant_3<
        8,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        T: New,
        VisitationBase: VisitAlt<
                __traits<_Types0, _Types1, _Types2>,
                T,
                DestroyClosure<__traits<_Types0, _Types1, _Types2>>,
                *mut __dtor<__traits<_Types0, _Types1, _Types2>, T>,
            > + VisitAltAt<
                __traits<_Types0, _Types1, _Types2>,
                T,
                GenericConstructClosure<
                    __traits<_Types0, _Types1, _Types2>,
                    __move_constructor<__traits<_Types0, _Types1, _Types2>, T>,
                    T,
                >,
            >,
    {
        __impl::<
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
            >,
        >::construct_move(&raw mut (*this).__impl, &raw mut (*other).__impl);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<2>, __args: *mut _Types2) -> Self
    where
        T: NewWithInPlaceIndexTAndArgs<2, *mut _Types2, _Types2>,
    {
        Self {
            _empty: [0; 8],
            __impl: __impl::<
                __copy_assignment<
                    __traits<_Types0, _Types1, _Types2>,
                    __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
                >,
            >::with_::<2, *mut _Types2, _Types2>(IN_PLACE_INDEX_2, __args),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<
                __traits<_Types0, _Types1, _Types2>,
                T,
                DestroyClosure<__traits<_Types0, _Types1, _Types2>>,
                *mut __dtor<__traits<_Types0, _Types1, _Types2>, T>,
            >,
        T: Destroy,
    {
        __impl::<
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
            >,
        >::destroy(&raw mut (*this).__impl);
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base::<T>::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base::<T>::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl<T: Copy, U: Copy> variant_2<T, U> {
    #[inline]
    pub unsafe fn from_0<_Types0: Copy, V: Copy>(__arg: _Types0) -> Self
    where
        U: NewWithIsolate<in_place_index_t<0>, _Types0, V>,
    {
        Self {
            __impl: __impl::<__copy_assignment_2<T, U>>::with_::<0, _Types0, V>(IN_PLACE_INDEX_0, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new<V: Copy, W: Copy>(__arg: V) -> Self
    where
        U: NewWithInPlaceIndexTAndArgs<1, V, W>,
    {
        Self {
            __impl: __impl::<__copy_assignment_2<T, U>>::with_::<1, V, W>(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_2<V: Copy, W: Copy>(__arg: V) -> Self
    where
        U: NewWithInPlaceIndexTAndArgs<2, V, W>,
    {
        Self {
            __impl: __impl::<__copy_assignment_2<T, U>>::with_::<2, V, W>(IN_PLACE_INDEX_2, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl.base.base.base.base.base.base.base.base.valueless_by_exception_2()
    }

    #[inline]
    pub unsafe fn valueless_by_exception_2(this: *const Self) -> bool {
        __base::<U>::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl.base.base.base.base.base.base.base.base.index_2() }

    #[inline]
    pub unsafe fn index_2(this: *const Self) -> usize {
        __base::<U>::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl<T: Copy, U: Copy> variant<T, U> {
    #[inline]
    pub unsafe fn from_arg_0<V: Copy, W: Copy>(__arg: V) -> Self
    where
        U: NewInPlaceIndexTI8<0, V, W>,
    {
        Self {
            __impl: __impl::<__copy_assignment<T, U>>::with_::<0, V, W>(IN_PLACE_INDEX_0, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_arg<V: Copy, _Types1: Copy>(__arg: V) -> Self
    where
        U: NewInPlaceIndexTI8<1, V, _Types1>,
    {
        Self {
            __impl: __impl::<__copy_assignment<T, U>>::with_::<1, V, _Types1>(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_index_t<V: Copy, _Types0: Copy>(p1: in_place_index_t<0>, __args: V) -> Self
    where
        U: NewInPlaceIndexTI8<0, V, _Types0>,
    {
        Self {
            __impl: __impl::<__copy_assignment<T, U>>::with_::<0, V, _Types0>(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_index_t_1<V: Copy, _Types0: Copy>(p1: in_place_index_t<1>, __args: V) -> Self
    where
        U: NewInPlaceIndexTI8<1, V, _Types0>,
    {
        Self {
            __impl: __impl::<__copy_assignment<T, U>>::with_::<1, V, _Types0>(IN_PLACE_INDEX_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_index_t_2<_Types2: Copy>(p1: in_place_index_t<2>, __args: *mut _Types2) -> Self
    where
        U: NewInPlaceIndexTI8<2, *mut _Types2, _Types2>,
    {
        Self {
            __impl: __impl::<__copy_assignment<T, U>>::with_::<2, *mut _Types2, _Types2>(IN_PLACE_INDEX_2, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace_with_args<V: Copy, const N: usize>(this: *mut Self, __args: *mut V) -> *mut V
    where
        __assignment<T, U>: Emplace<V, N, ()>,
    {
        <__assignment<T, U> as Emplace<V, N, ()>>::__emplace(&raw mut (*this).__impl.base.base.base, __args)
    }
}

#[cfg(feature = "unittests")]
impl variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> {
    #[inline]
    pub unsafe fn from_arg_string<T: Copy, _Arg: Copy>(__arg: T) -> Self
    where
        string: NewWithZone<T, (), false, (), (), false>,
    {
        Self { __impl: ImplUsize::with_::<3, T, _Arg>(IN_PLACE_INDEX_3, __arg), _of: std::marker::PhantomData }
    }
}

impl<T: Copy>
    variant_2<
        __traits_2<Ok<T>, Err<TemporalError>>,
        UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, Err<TemporalError>, 2>, 0, Ok<T>>,
    >
{
    #[inline]
    pub unsafe fn from_temporal_error(__arg: *mut Err<TemporalError>) -> Self {
        Self {
            __impl: __impl::<
                __copy_assignment_2<
                    __traits_2<Ok<T>, Err<TemporalError>>,
                    UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, Err<TemporalError>, 2>, 0, Ok<T>>,
                >,
            >::with__move(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy, V: Copy> VariantOk<Ok<T>, Err<U>, V> {
    #[inline]
    pub unsafe fn new<W: Copy>(__arg: W) -> Self
    where
        V: NewWithInPlaceIndexTAndArgs<1, W, Err<U>>,
    {
        Self {
            __impl: __impl::<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>::with_::<1, W, Err<U>>(
                IN_PLACE_INDEX_1,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_ok(__arg: *mut Ok<T>) -> Self
    where
        V: NewWithIsolate<in_place_index_t<0>, *mut Ok<T>, Ok<T>>,
    {
        Self {
            __impl: __impl::<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>::with_::<0, *mut Ok<T>, Ok<T>>(
                IN_PLACE_INDEX_0,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VisitationBase: VisitAlt<
                __traits_2<Ok<T>, Err<U>>,
                V,
                DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
                *mut __dtor<__traits_2<Ok<T>, Err<U>>, V>,
            >,
        V: Destroy,
    {
        __impl::<CopyAssignmentOkTraits<__traits_2<Ok<T>, Err<U>>, V>>::destroy(&raw mut (*this).__impl);
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base::<V>::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base::<V>::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl<T: Copy, U: Copy, _Types0: Copy> variant_2<T, UnionTriviallyAvailable<U, 0, _Types0>> {
    #[inline]
    pub unsafe fn from_move(__arg: *mut _Types0) -> Self {
        Self {
            __impl: __impl::<__copy_assignment_2<T, UnionTriviallyAvailable<U, 0, _Types0>>>::with__move_2(
                IN_PLACE_INDEX_0,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl VariantStatsCounterUpdate {
    #[inline]
    pub unsafe fn from_histogram_update(__arg: *mut TimedHistogramUpdate) -> Self {
        Self {
            __impl: __impl::<CopyAssignmentStatsCounterUpdate>::with_timed_histogram_update(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl VariantOpIndex {
    #[inline]
    pub unsafe fn from_value_match_wildcard(__arg: *mut V<Word>) -> Self {
        Self {
            __impl: __impl::<CopyAssignmentOpIndex>::with_op_index(IN_PLACE_INDEX_2, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl VariantOpIndexU32 {
    #[inline]
    pub unsafe fn from_value_match_wildcard(__arg: u32) -> Self {
        Self {
            __impl: __impl::<CopyAssignmentOpIndexU32>::with_::<3, u32, *mut u32>(IN_PLACE_INDEX_3, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types1: Copy> variant_2<__traits_2<WasmValue, _Types1>, __union<0, WasmValue, _Types1, 1, 2>> {
    #[inline]
    pub unsafe fn from_wasm_value_move(__arg: *mut WasmValue) -> Self {
        Self { __impl: __impl::<__copy_assignment_2<__traits_2<WasmValue, _Types1>, __union<0, WasmValue, _Types1, 1, 2>>>::with_wasm_value(IN_PLACE_INDEX_0, __arg), _of: std::marker::PhantomData }
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> variant_2<__traits_2<_Types0, _Types1>, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t(p1: in_place_index_t<0>, __args: _Types0) -> Self
    where
        T: NewWithIsolate<in_place_index_t<0>, _Types0, _Types0>,
    {
        Self {
            __impl: __impl::<__copy_assignment_2<__traits_2<_Types0, _Types1>, T>>::with_::<0, _Types0, _Types0>(
                IN_PLACE_INDEX_0,
                __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: _Types1) -> Self
    where
        T: NewWithInPlaceIndexTAndArgs<1, _Types1, _Types1>,
    {
        Self {
            __impl: __impl::<__copy_assignment_2<__traits_2<_Types0, _Types1>, T>>::with_::<1, _Types1, _Types1>(
                IN_PLACE_INDEX_1,
                __args,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy, const IP: usize, U: Copy>(this: *mut Self, __args: *mut _Args0) -> *mut _Args0
    where
        __assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>:
            EmplaceI8<_Args0, IP, _Args0, U>,
    {
        <__assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>> as EmplaceI8<_Args0, IP, _Args0, U>>::__emplace(&raw mut (*this).__impl.base.base.base, __args)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    variant<
        __traits_4<_Types0, _Types1, _Types2, _Types3>,
        __copy_constructor<__traits_4<_Types0, _Types1, _Types2, _Types3>, T>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_index_t_3(p1: in_place_index_t<3>, __args: *mut _Types3) -> Self
    where
        T: NewWithInPlaceIndexTAndArgs<3, *mut _Types3, _Types3>,
    {
        Self {
            __impl: __impl::<
                __copy_assignment<
                    __traits_4<_Types0, _Types1, _Types2, _Types3>,
                    __copy_constructor<__traits_4<_Types0, _Types1, _Types2, _Types3>, T>,
                >,
            >::with_::<3, *mut _Types3, _Types3>(IN_PLACE_INDEX_3, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy, _Types0: Copy> variant<T, __copy_constructor<T, UnionAvailable<U, 0, _Types0>>> {
    #[inline]
    pub unsafe fn construct_2<_Types2: Copy>(this: *mut Self, p1: in_place_index_t<2>, __args: *mut _Types2)
    where
        U: ConstructWithInPlaceIndexT<1, *mut _Types2, _Types2>,
    {
        __impl::<__copy_assignment<T, __copy_constructor<T, UnionAvailable<U, 0, _Types0>>>>::construct::<2, _Types2>(
            &raw mut (*this).__impl,
            IN_PLACE_INDEX_2,
            __args,
        );
    }

    #[inline]
    pub unsafe fn emplace_with_args_2<_Types2: Copy>(this: *mut Self, __args: *mut _Types2) -> *mut _Types2
    where
        VisitationBase: VisitAlt<T, UnionAvailable<U, 0, _Types0>, DestroyClosure<T>, *mut __dtor<T, UnionAvailable<U, 0, _Types0>>>,
        U: ConstructWithInPlaceIndexT<1, *mut _Types2, _Types2>,
        AccessUnion: GetAltUnionMut_2<U, 2, _Types2, *mut U, ()>,
    {
        __assignment::<T, __copy_constructor<T, UnionAvailable<U, 0, _Types0>>>::__emplace_2_2::<_Types2>(
            &raw mut (*this).__impl.base.base.base,
            __args,
        )
    }
}

impl<const N: usize, T: Copy> variant_3<N, T> {
    #[inline]
    pub unsafe fn new_in_place_index_t<U: Copy, _Types0: Copy>(p1: in_place_index_t<0>, __args: U) -> Self
    where
        T: NewInPlaceIndexTI8_2<0, U, _Types0>,
    {
        Self { _empty: [0; N], __impl: __impl::<T>::with_::<0, U, _Types0>(IN_PLACE_INDEX_0, __args) }
    }
}

impl<T: Copy, U: Copy> variant_3<8, __copy_assignment<T, U>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_1<V: Copy, _Types1: Copy>(p1: in_place_index_t<1>, __args: V) -> Self
    where
        U: NewInPlaceIndexTI8<1, V, _Types1>,
    {
        Self {
            _empty: [0; 8],
            __impl: __impl::<__copy_assignment<T, U>>::with_::<1, V, _Types1>(IN_PLACE_INDEX_1, __args),
        }
    }
}

impl VariantI8I32 {
    #[inline]
    pub unsafe fn assign_arg<_Arg: Copy, const IP: usize>(this: *mut Self, __arg: _Arg) -> *mut Self
    where
        __impl<CopyAssignmentI8I32>: Assign<_Arg, IP>,
    {
        <__impl<CopyAssignmentI8I32> as Assign<_Arg, IP>>::__assign(&raw mut (*this).__impl, __arg);
        this
    }
}

impl<_Types0: Copy, _Types1: Copy> variant_2<__traits_2<_Types0, _Types1>, __union<0, _Types0, _Types1, 1, 2>> {
    #[inline]
    pub unsafe fn assign<_Tp: Copy, const IP: usize, _Arg: Copy>(this: *mut Self, __arg: *mut _Tp) -> *mut Self
    where
        __impl<__copy_assignment_2<__traits_2<_Types0, _Types1>, __union<0, _Types0, _Types1, 1, 2>>>:
            AssignPageIterator<_Tp, IP, _Arg>,
    {
        <__impl<__copy_assignment_2<__traits_2<_Types0, _Types1>, __union<0, _Types0, _Types1, 1, 2>>> as AssignPageIterator<_Tp, IP, _Arg>>::__assign(&raw mut (*this).__impl, __arg);
        this
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    variant<
        __traits_4<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits_4<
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
{
    #[inline]
    pub unsafe fn emplace_with_args_0(
        this: *mut Self,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut ElementOfImplCorpusType
    where
        VisitationBase: VisitAlt<
                __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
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
    {
        __assignment::<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        >::__emplace_0::<ElementOfImplCorpusType>(&raw mut (*this).__impl.base.base.base, __args)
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
    variant_3<8, __copy_assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>>
{
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base::<T>::valueless_by_exception(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base::<T>::index(&raw const (*this).__impl.base.base.base.base.base.base.base.base)
    }
}

impl<T: Copy, U: Copy> rt::Destroy for variant<T, __copy_constructor<T, U>>
where
    VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>,
    U: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut variant<T, __copy_constructor<T, U>>) {
        variant::<T, __copy_constructor<T, U>>::destroy(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> rt::Destroy
    for variant_3<
        8,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
        >,
    >
where
    VisitationBase: VisitAlt<
            __traits<_Types0, _Types1, _Types2>,
            T,
            DestroyClosure<__traits<_Types0, _Types1, _Types2>>,
            *mut __dtor<__traits<_Types0, _Types1, _Types2>, T>,
        >,
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut variant_3<
            8,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
            >,
        >,
    ) {
        variant_3::<
            8,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
            >,
        >::destroy(this)
    }
}

impl<T: Copy, U: Copy>
    ConstructMove<*const variant<T, __copy_constructor<T, U>>, 0, (), (), (), (), (), (), (), (), (), ()>
    for variant<T, __copy_constructor<T, U>>
where
    U: New,
    VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>
        + VisitAltAtCopyConstructor<T, U, GenericConstructClosure<T, *const __copy_constructor<T, U>, U>>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        variant::<T, __copy_constructor<T, U>>::construct_copy(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantElementOfImplCorpusType as ConstructMove<*const VariantElementOfImplCorpusType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);

impl<T: Copy, U: Copy>
    ConstructMove<*mut variant<T, __copy_constructor<T, U>>, 0, (), (), (), (), (), (), (), (), (), ()>
    for variant<T, __copy_constructor<T, U>>
where
    U: New,
    VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>
        + VisitAltAt<T, U, GenericConstructClosure<T, __move_constructor<T, U>, U>>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        variant::<T, __copy_constructor<T, U>>::construct_move(this, other)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    ConstructMove<
        *mut variant_3<
            8,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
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
    >
    for variant_3<
        8,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
        >,
    >
where
    T: New,
    VisitationBase: VisitAlt<
            __traits<_Types0, _Types1, _Types2>,
            T,
            DestroyClosure<__traits<_Types0, _Types1, _Types2>>,
            *mut __dtor<__traits<_Types0, _Types1, _Types2>, T>,
        > + VisitAltAt<
            __traits<_Types0, _Types1, _Types2>,
            T,
            GenericConstructClosure<
                __traits<_Types0, _Types1, _Types2>,
                __move_constructor<__traits<_Types0, _Types1, _Types2>, T>,
                T,
            >,
        >,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        variant_3::<
            8,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
            >,
        >::construct_move(this, other)
    }
}

impl<V: Copy, W: Copy, T: Copy, T_2: Copy, U: Copy> diplomat_runtime::New<V, W, T> for variant_2<T_2, U>
where
    U: NewWithInPlaceIndexTAndArgs<1, V, W>,
{
    #[inline(always)]
    unsafe fn new(__arg: V) -> Self { variant_2::<T_2, U>::new::<V, W>(__arg) }
}

impl<V: Copy, W: Copy, T: Copy, T_2: Copy, U: Copy> NewWithArg<V, W, T, 0> for variant<T_2, U>
where
    U: NewInPlaceIndexTI8<0, V, W>,
{
    #[inline(always)]
    unsafe fn new(__arg: V) -> Self { variant::<T_2, U>::from_arg_0::<V, W>(__arg) }
}

impl<V: Copy, _Types1: Copy, T: Copy, U: Copy> diplomat_runtime::New<V, _Types1, _Types1> for variant<T, U>
where
    U: NewInPlaceIndexTI8<1, V, _Types1>,
{
    #[inline(always)]
    unsafe fn new(__arg: V) -> Self { variant::<T, U>::from_arg::<V, _Types1>(__arg) }
}

#[cfg(feature = "fuzzers")]
rt::forward!(VariantI8I32 as NewWithArg<*const i8, *const i8, string, 1>: new(__arg: *const i8) -> Self = Self::from_arg_str);

impl<W: Copy, U: Copy, T: Copy, V: Copy> diplomat_runtime::New<W, Err<U>, Err<U>> for VariantOk<Ok<T>, Err<U>, V>
where
    V: NewWithInPlaceIndexTAndArgs<1, W, Err<U>>,
{
    #[inline(always)]
    unsafe fn new(__arg: W) -> Self { VariantOk::<Ok<T>, Err<U>, V>::new::<W>(__arg) }
}

impl<T: Copy, U: Copy, V: Copy> NewWithArg<*mut Ok<T>, Ok<T>, Ok<T>, 0> for VariantOk<Ok<T>, Err<U>, V>
where
    V: NewWithIsolate<in_place_index_t<0>, *mut Ok<T>, Ok<T>>,
{
    #[inline(always)]
    unsafe fn new(__arg: *mut Ok<T>) -> Self { VariantOk::<Ok<T>, Err<U>, V>::from_ok(__arg) }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> NewWithInPlaceIndexTAndArgsI8<0, _Types0, _Types0>
    for variant_2<__traits_2<_Types0, _Types1>, T>
where
    T: NewWithIsolate<in_place_index_t<0>, _Types0, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        variant_2::<__traits_2<_Types0, _Types1>, T>::new_in_place_index_t(p1, __args)
    }
}

impl<_Types1: Copy, _Types0: Copy, T: Copy> NewWithInPlaceIndexTAndArgsI8<1, _Types1, _Types1>
    for variant_2<__traits_2<_Types0, _Types1>, T>
where
    T: NewWithInPlaceIndexTAndArgs<1, _Types1, _Types1>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        variant_2::<__traits_2<_Types0, _Types1>, T>::new_in_place_index_t_1(p1, __args)
    }
}

impl<V: Copy, _Types0: Copy, T: Copy, U: Copy> NewWithInPlaceIndexTAndArgsI8<0, V, _Types0> for variant<T, U>
where
    U: NewInPlaceIndexTI8<0, V, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: V) -> Self {
        variant::<T, U>::with_in_place_index_t::<V, _Types0>(p1, __args)
    }
}

impl<V: Copy, _Types0: Copy, T: Copy, U: Copy> NewWithInPlaceIndexTAndArgsI8<1, V, _Types0> for variant<T, U>
where
    U: NewInPlaceIndexTI8<1, V, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: V) -> Self {
        variant::<T, U>::with_in_place_index_t_1::<V, _Types0>(p1, __args)
    }
}

impl<_Types2: Copy, T: Copy, U: Copy> NewWithInPlaceIndexTAndArgsI8<2, *mut _Types2, _Types2> for variant<T, U>
where
    U: NewInPlaceIndexTI8<2, *mut _Types2, _Types2>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<2>, __args: *mut _Types2) -> Self {
        variant::<T, U>::with_in_place_index_t_2::<_Types2>(p1, __args)
    }
}

impl<_Types3: Copy, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    NewWithInPlaceIndexTAndArgsI8<3, *mut _Types3, _Types3>
    for variant<
        __traits_4<_Types0, _Types1, _Types2, _Types3>,
        __copy_constructor<__traits_4<_Types0, _Types1, _Types2, _Types3>, T>,
    >
where
    T: NewWithInPlaceIndexTAndArgs<3, *mut _Types3, _Types3>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<3>, __args: *mut _Types3) -> Self {
        variant::<
            __traits_4<_Types0, _Types1, _Types2, _Types3>,
            __copy_constructor<__traits_4<_Types0, _Types1, _Types2, _Types3>, T>,
        >::with_in_place_index_t_3(p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<_Types1: Copy, T: Copy, U: Copy> serialization_helpers::Construct<1, _Types1>
    for variant<T, __copy_constructor<T, U>>
where
    U: ConstructWithInPlaceIndexT<1, *mut _Types1, _Types1>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut _Types1) {
        variant::<T, __copy_constructor<T, U>>::construct::<_Types1>(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<_Types2: Copy, T: Copy, U: Copy, _Types0: Copy> serialization_helpers::Construct<2, _Types2>
    for variant<T, __copy_constructor<T, UnionAvailable<U, 0, _Types0>>>
where
    U: ConstructWithInPlaceIndexT<1, *mut _Types2, _Types2>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: *mut _Types2) {
        variant::<T, __copy_constructor<T, UnionAvailable<U, 0, _Types0>>>::construct_2::<_Types2>(this, p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantElementOfImplCorpusType as serialization_helpers::Construct<1, TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>>: construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>) = Self::construct_1);
#[cfg(feature = "unittests")]
rt::forward!(VariantVariant as serialization_helpers::Construct<0, TupleVariant>: construct(this: *mut Self, p1: in_place_index_t<0>, __args: *mut TupleVariant) = Self::construct_0);
#[cfg(feature = "unittests")]
rt::forward!(variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> as NewWithInPlaceIndexTAndArgsI8<0, *mut TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariant>: new(p1: in_place_index_t<0>, __args: *mut TupleElementOfImplCorpusTypeVariant) -> Self = variant_3::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::new_in_place_index_t_element_of_impl_corpus_type_tuple);

impl<V: Copy, _Types1: Copy, T: Copy, U: Copy> NewWithInPlaceIndexTAndArgsI8<1, V, _Types1>
    for variant_3<8, __copy_assignment<T, U>>
where
    U: NewInPlaceIndexTI8<1, V, _Types1>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<1>, __args: V) -> Self {
        variant_3::<8, __copy_assignment<T, U>>::new_in_place_index_t_1::<V, _Types1>(p1, __args)
    }
}

impl<T: Copy, U: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for variant<T, __copy_constructor<T, U>>
where
    VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>,
    U: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { variant::<T, __copy_constructor<T, U>>::destroy(this) }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0>
    for variant_3<
        8,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
        >,
    >
where
    VisitationBase: VisitAlt<
            __traits<_Types0, _Types1, _Types2>,
            T,
            DestroyClosure<__traits<_Types0, _Types1, _Types2>>,
            *mut __dtor<__traits<_Types0, _Types1, _Types2>, T>,
        >,
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        variant_3::<
            8,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
            >,
        >::destroy(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for VariantOk<Ok<T>, Err<U>, V>
where
    VisitationBase: VisitAlt<
            __traits_2<Ok<T>, Err<U>>,
            V,
            DestroyClosure<__traits_2<Ok<T>, Err<U>>>,
            *mut __dtor<__traits_2<Ok<T>, Err<U>>, V>,
        >,
    V: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VariantOk::<Ok<T>, Err<U>, V>::destroy(this) }
}

pub trait Assign<_Arg, const IP: usize>: Sized {
    unsafe fn __assign(this: *mut __impl<CopyAssignmentI8I32>, __arg: _Arg);
}

pub trait AssignPageIterator<T, const IP: usize, _Arg>: Sized {
    unsafe fn __assign(this: *mut Self, __arg: *mut T);
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy, U: Copy> one_of_impl::Emplace<CopyableAny, N> for variant<T, __copy_constructor<T, U>>
where
    __assignment<T, __copy_constructor<T, U>>: Emplace<CopyableAny, N, ()>,
{
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        variant::<T, __copy_constructor<T, U>>::emplace_with_args::<CopyableAny, N>(this, __args)
    }
}

impl<const N: usize> one_of_impl::Emplace<ElementOfImplCorpusType, N>
    for variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>
where
    __assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>:
        Emplace<ElementOfImplCorpusType, N, ()>,
{
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut ElementOfImplCorpusType) -> *mut ElementOfImplCorpusType {
        variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::emplace_with_args::<
            ElementOfImplCorpusType,
            N,
        >(this, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as one_of_impl::Emplace<tuple_13<ElementOfImplCorpusType, u8, bool>, 2>: emplace(this: *mut Self, __args: *mut tuple_13<ElementOfImplCorpusType, u8, bool>) -> *mut tuple_13<ElementOfImplCorpusType, u8, bool> = Self::emplace_with_args::<tuple_13<ElementOfImplCorpusType, u8, bool>, 2>);

#[cfg(feature = "unittests")]
impl<T: Copy> one_of_impl::Emplace<vector<T, allocator<T>>, 3>
    for variant<
        __traits_4<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits_4<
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
            __traits_4<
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits_4<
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
{
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut vector<T, allocator<T>>) -> *mut vector<T, allocator<T>> {
        variant::<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        >::emplace_with_args::<vector<T, allocator<T>>, 3>(this, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantVariant as one_of_impl::Emplace<TupleVariant, 0>: emplace(this: *mut Self, __args: *mut TupleVariant) -> *mut TupleVariant = Self::emplace_with_args::<TupleVariant, 0>);
#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsString, CopyConstructorStringTuple> as one_of_impl::Emplace<TupleList<list<CopyableAny, allocator<CopyableAny>>>, 1>: emplace(this: *mut Self, __args: *mut TupleList<list<CopyableAny, allocator<CopyableAny>>>) -> *mut TupleList<list<CopyableAny, allocator<CopyableAny>>> = Self::emplace_with_args_1::<TupleList<list<CopyableAny, allocator<CopyableAny>>>, *mut UnionCopyableAnyList>);

#[cfg(feature = "unittests")]
impl<T: Copy> one_of_impl::Emplace<list<TupleI8Variant, allocator<TupleI8Variant>>, 1>
    for variant<
        __traits_4<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits_4<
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
            __traits_4<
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits_4<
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
{
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut list<TupleI8Variant, allocator<TupleI8Variant>>,
    ) -> *mut list<TupleI8Variant, allocator<TupleI8Variant>> {
        variant::<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
            *mut __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
        >(this, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantVariant as one_of_impl::Emplace<TupleVariant, 1>: emplace(this: *mut Self, __args: *mut TupleVariant) -> *mut TupleVariant = Self::emplace_with_args_1::<TupleVariant, ()>);
#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsString, CopyConstructorStringTuple> as one_of_impl::Emplace<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, 2>: emplace(this: *mut Self, __args: *mut TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>) -> *mut TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>> = Self::emplace_with_args_2::<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>);

#[cfg(feature = "unittests")]
impl<T: Copy> one_of_impl::Emplace<list<TupleI8, allocator<TupleI8>>, 2>
    for variant<
        __traits_4<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits_4<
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
            __traits_4<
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits_4<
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
{
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut list<TupleI8, allocator<TupleI8>>,
    ) -> *mut list<TupleI8, allocator<TupleI8>> {
        variant::<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        >::emplace_with_args_2::<list<TupleI8, allocator<TupleI8>>>(this, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> as EmplaceElementOfImplCorpusType<TupleElementOfImplCorpusTypeVariant, 0>: emplace(this: *mut Self, __args: *mut TupleElementOfImplCorpusTypeVariant) -> *mut TupleElementOfImplCorpusTypeVariant = variant_3::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::emplace_0);
#[cfg(feature = "unittests")]
rt::forward!(variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> as EmplaceElementOfImplCorpusType<TupleTuple<tuple_1_4>, 1>: emplace(this: *mut Self, __args: *mut TupleTuple<tuple_1_4>) -> *mut TupleTuple<tuple_1_4> = variant_3::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::emplace_1);
#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> as serialization::Emplace<f64, 2>: emplace(this: *mut Self) -> *mut f64 = variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::emplace_f64);
#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> as serialization::Emplace<string, 3>: emplace(this: *mut Self) -> *mut string = variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::emplace_string);

impl<T: Copy, U: Copy> ValuelessByException for variant<T, __copy_constructor<T, U>> {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        variant::<T, __copy_constructor<T, U>>::valueless_by_exception(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as ValuelessByException: valueless_by_exception(this: *const Self) -> bool = variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::valueless_by_exception);

impl<_Types0: Copy, _Types1: Copy, T: Copy> ValuelessByException
    for variant_3<
        8,
        __copy_assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>,
    >
{
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        variant_3::<
            8,
            __copy_assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>,
        >::valueless_by_exception(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> ValuelessByException
    for variant_3<
        8,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
        >,
    >
{
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        variant_3::<
            8,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
            >,
        >::valueless_by_exception(this)
    }
}

impl<T: Copy, U: Copy> ValuelessByException for variant_2<T, U> {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool { variant_2::<T, U>::valueless_by_exception_2(this) }
}

impl<T: Copy, U: Copy, V: Copy> ValuelessByException for VariantOk<Ok<T>, Err<U>, V> {
    #[inline(always)]
    unsafe fn valueless_by_exception(this: *const Self) -> bool {
        VariantOk::<Ok<T>, Err<U>, V>::valueless_by_exception(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantNumType as ValuelessByException: valueless_by_exception(this: *const Self) -> bool = Self::valueless_by_exception);

impl<T: Copy, U: Copy> Index for variant<T, __copy_constructor<T, U>> {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { variant::<T, __copy_constructor<T, U>>::index(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> as Index: index(this: *const Self) -> usize = variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::index);

impl<_Types0: Copy, _Types1: Copy, T: Copy> Index
    for variant_3<
        8,
        __copy_assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>,
    >
{
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize {
        variant_3::<
            8,
            __copy_assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>,
        >::index(this)
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> Index
    for variant_3<
        8,
        __copy_assignment<
            __traits<_Types0, _Types1, _Types2>,
            __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
        >,
    >
{
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize {
        variant_3::<
            8,
            __copy_assignment<
                __traits<_Types0, _Types1, _Types2>,
                __copy_constructor<__traits<_Types0, _Types1, _Types2>, T>,
            >,
        >::index(this)
    }
}

impl<T: Copy, U: Copy> Index for variant_2<T, U> {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { variant_2::<T, U>::index_2(this) }
}

impl<T: Copy, U: Copy, V: Copy> Index for VariantOk<Ok<T>, Err<U>, V> {
    #[inline(always)]
    unsafe fn index(this: *const Self) -> usize { VariantOk::<Ok<T>, Err<U>, V>::index(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(VariantNumType as Index: index(this: *const Self) -> usize = Self::index);

#[inline]
pub unsafe fn __holds_alternative_2<T: Copy, U: Copy, const IP: usize>(__v: variant_2<T, U>) -> bool {
    __v.index() == IP
}

#[inline]
pub unsafe fn __holds_alternative<T: Copy, const IP: usize>(__v: *const T) -> bool
where
    T: Index,
{
    <T as Index>::index(__v) == IP
}

#[inline]
pub unsafe fn __holds_alternative_i32<const IP: usize>(__v: VariantRegister) -> bool { __v.index() == IP }

impl<T: Copy, U: Copy, const IP: usize> HoldsAlternative<IP> for variant_2<T, U> {
    #[inline(always)]
    unsafe fn __holds_alternative(__v: Self) -> bool { __holds_alternative_2::<T, U, IP>(__v) }
}

impl<T: Copy, const IP: usize> HoldsAlternative<IP> for *const T
where
    T: Index,
{
    #[inline(always)]
    unsafe fn __holds_alternative(__v: Self) -> bool { __holds_alternative::<T, IP>(__v) }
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

pub trait GetAltVariant<T, const IP: usize, U, _Vp>: Sized {
    unsafe fn __get_alt(__v: _Vp) -> *const __alt<IP, U>;
}

pub trait GetAltDuration<T, const IP: usize, U, _Vp, V, W, X, Y>: Sized {
    unsafe fn __get_alt(__v: *mut T) -> *mut __alt<IP, U>;
}

pub trait ValuelessByException: Sized {
    unsafe fn valueless_by_exception(this: *const Self) -> bool;
}

#[inline]
pub unsafe fn __generic_get_3<T: Copy, U: Copy, V: Copy, const IP: usize>(__v: *const variant_2<T, U>) -> *const V
where
    AccessBase: GetAlt<__copy_assignment_2<T, U>, IP, V, *const __impl<__copy_assignment_2<T, U>>>,
{
    if !__holds_alternative_2::<T, U, IP>(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__variant::__get_alt_variant_2::<T, U, IP, V>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2<T: Copy, U: Copy, const IP: usize>(__v: *const T) -> *const U
where
    T: Index + ValuelessByException,
    __variant: GetAltVariant<T, IP, U, *const T>,
{
    if !__holds_alternative::<T, IP>(__v) {
        if <T as ValuelessByException>::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*<__variant as GetAltVariant<T, IP, U, *const T>>::__get_alt(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_ref_0<T: Copy, U: Copy, V: Copy>(__v: *mut variant_2<__traits_2<T, U>, V>) -> *mut T
where
    AccessUnion: GetAltUnionMut<V, 0, T, *mut V>,
{
    if !__holds_alternative_2::<__traits_2<T, U>, V, 0>(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_variant_ref_0::<T, U, V>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_ref_0_2<T: Copy, U: Copy, V: Copy>(__v: *mut variant<T, __copy_constructor<T, U>>) -> *mut V
where
    AccessUnion: GetAltUnionMut<U, 0, V, *mut U>,
{
    if !__holds_alternative::<variant<T, __copy_constructor<T, U>>, 0>(__v) {
        if variant::<T, __copy_constructor<T, U>>::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_variant_ref_0_2::<T, U, V>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get<T: Copy, U: Copy, const IP: usize, _Vp: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    __v: *mut T,
) -> *mut U
where
    T: Index + ValuelessByException,
    __variant: GetAltDuration<T, IP, U, _Vp, V, W, X, Y>,
{
    if !__holds_alternative::<T, IP>(__v) {
        if <T as ValuelessByException>::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*<__variant as GetAltDuration<T, IP, U, _Vp, V, W, X, Y>>::__get_alt(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_wasm_value_0<T: Copy>(
    __v: *mut variant_2<__traits_2<WasmValue, T>, __union<0, WasmValue, T, 1, 2>>,
) -> *mut WasmValue {
    if !__holds_alternative::<variant_2<__traits_2<WasmValue, T>, __union<0, WasmValue, T, 1, 2>>, 0>(__v) {
        if variant_2::<__traits_2<WasmValue, T>, __union<0, WasmValue, T, 1, 2>>::valueless_by_exception_2(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_variant_ref_0::<WasmValue, T, __union<0, WasmValue, T, 1, 2>>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_ref_1<T: Copy, U: Copy, V: Copy, W: Copy>(__v: *mut variant_2<T, U>) -> *mut V
where
    AccessUnion: GetAltUnionMut_2<U, 1, V, *mut U, W>,
{
    if !__holds_alternative_2::<T, U, 1>(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_variant_ref_1::<T, U, V, W>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_ref_1_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    __v: *mut variant<T, __copy_constructor<T, U>>,
) -> *mut V
where
    AccessUnion: GetAltUnionMut_2<U, 1, V, *mut U, W>,
{
    if !__holds_alternative::<variant<T, __copy_constructor<T, U>>, 1>(__v) {
        if variant::<T, __copy_constructor<T, U>>::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_variant_ref_1_2::<T, U, V, W>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_i32(__v: *mut VariantRegister) -> *mut pair<Register, ValueKind> {
    if !__holds_alternative_i32::<1>(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_i32_1(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_wasm_value_1(
    __v: *mut variant_2<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>,
) -> *mut MessageTemplate {
    if !__holds_alternative::<variant_2<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>, 1>(__v)
    {
        if variant_2::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::valueless_by_exception_2(
            __v,
        ) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt_variant_ref_1::<
        __traits_2<WasmValue, MessageTemplate>,
        UnionWasmValueMessageTemplate,
        MessageTemplate,
        (),
    >(__v))
    .__value
}

#[inline]
pub unsafe fn __generic_get_ref<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const IP: usize>(
    __v: *mut variant_2<T, __union_0<U, V, W>>,
) -> *mut X
where
    AccessBase: GetAltElementOfImplCorpusType<
            __impl<__copy_assignment_2<T, __union_0<U, V, W>>>,
            IP,
            X,
            *mut __impl<__copy_assignment_2<T, __union_0<U, V, W>>>,
            (),
            (),
            (),
        >,
{
    if !__holds_alternative_2::<T, __union_0<U, V, W>, IP>(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__variant::__get_alt::<
        T,
        __union_0<U, V, W>,
        IP,
        X,
        *mut __impl<__copy_assignment_2<T, __union_0<U, V, W>>>,
        (),
        (),
    >(__v))
    .__value
}

#[inline]
pub unsafe fn get_mut_variant_0<_Types0: Copy, _Types1: Copy, T: Copy>(
    __v: *mut variant_2<__traits_2<_Types0, _Types1>, T>,
) -> *mut _Types0
where
    AccessUnion: GetAltUnionMut<T, 0, _Types0, *mut T>,
{
    __generic_get_ref_0::<_Types0, _Types1, T>(__v)
}

#[inline]
pub unsafe fn get_mut_variant_0_2<T: Copy, U: Copy, _Types0: Copy>(
    __v: *mut variant<T, __copy_constructor<T, U>>,
) -> *mut _Types0
where
    AccessUnion: GetAltUnionMut<U, 0, _Types0, *mut U>,
{
    __generic_get_ref_0_2::<T, U, _Types0>(__v)
}

#[inline]
pub unsafe fn get_mut<T: Copy, U: Copy, const IP: usize, V: Copy, W: Copy, X: Copy>(__v: *mut T) -> *mut U
where
    T: Index + ValuelessByException,
    __variant: GetAltDuration<T, IP, U, *mut T, V, W, X, ()>,
{
    __generic_get::<T, U, IP, *mut T, V, W, X, ()>(__v)
}

#[inline]
pub unsafe fn get_mut_wasm_value_0<_Types1: Copy>(
    __v: *mut variant_2<__traits_2<WasmValue, _Types1>, __union<0, WasmValue, _Types1, 1, 2>>,
) -> *mut WasmValue {
    __generic_get_wasm_value_0::<_Types1>(__v)
}

#[inline]
pub unsafe fn get_mut_variant_1<T: Copy, U: Copy, _Types1: Copy, V: Copy>(__v: *mut variant_2<T, U>) -> *mut _Types1
where
    AccessUnion: GetAltUnionMut_2<U, 1, _Types1, *mut U, V>,
{
    __generic_get_ref_1::<T, U, _Types1, V>(__v)
}

#[inline]
pub unsafe fn get_mut_variant_1_2<T: Copy, U: Copy, _Types1: Copy, V: Copy>(
    __v: *mut variant<T, __copy_constructor<T, U>>,
) -> *mut _Types1
where
    AccessUnion: GetAltUnionMut_2<U, 1, _Types1, *mut U, V>,
{
    __generic_get_ref_1_2::<T, U, _Types1, V>(__v)
}

#[inline]
pub unsafe fn get_mut_i32(__v: *mut VariantRegister) -> *mut pair<Register, ValueKind> { __generic_get_i32(__v) }

#[inline]
pub unsafe fn get_mut_wasm_value_1(
    __v: *mut variant_2<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>,
) -> *mut MessageTemplate {
    __generic_get_wasm_value_1(__v)
}

#[inline]
pub unsafe fn get_mut_ptr<T: Copy, U: Copy, _Types1: Copy, _Types0: Copy, V: Copy, const IP: usize>(
    __v: *mut variant_2<T, __union_0<U, _Types1, _Types0>>,
) -> *mut V
where
    AccessBase: GetAltElementOfImplCorpusType<
            __impl<__copy_assignment_2<T, __union_0<U, _Types1, _Types0>>>,
            IP,
            V,
            *mut __impl<__copy_assignment_2<T, __union_0<U, _Types1, _Types0>>>,
            (),
            (),
            (),
        >,
{
    __generic_get_ref::<T, U, _Types1, _Types0, V, IP>(__v)
}

#[inline]
pub unsafe fn get_ok<T: Copy, U: Copy, const IP: usize, V: Copy, W: Copy, X: Copy, Y: Copy>(__v: *mut T) -> *mut U
where
    T: Index + ValuelessByException,
    __variant: GetAltDuration<T, IP, U, T, V, W, X, Y>,
{
    __generic_get::<T, U, IP, T, V, W, X, Y>(__v)
}

#[inline]
pub unsafe fn get_2<T: Copy, U: Copy, V: Copy, const IP: usize>(__v: *const variant_2<T, U>) -> *const V
where
    AccessBase: GetAlt<__copy_assignment_2<T, U>, IP, V, *const __impl<__copy_assignment_2<T, U>>>,
{
    __generic_get_3::<T, U, V, IP>(__v)
}

#[inline]
pub unsafe fn get<T: Copy, U: Copy, const IP: usize>(__v: *const T) -> *const U
where
    T: Index + ValuelessByException,
    __variant: GetAltVariant<T, IP, U, *const T>,
{
    __generic_get_2::<T, U, IP>(__v)
}

#[inline]
pub unsafe fn get_mut_2<T: Copy, _Tp: Copy, const N: usize, U: Copy, V: Copy>(__v: *mut T) -> *mut _Tp
where
    T: Index + ValuelessByException,
    __variant: GetAltDuration<T, N, _Tp, *mut T, U, V, (), ()>,
{
    get_mut::<T, _Tp, N, U, V, ()>(__v)
}

#[inline]
pub unsafe fn get_mut_register(__v: *mut VariantRegister) -> *mut pair<Register, ValueKind> { get_mut_i32(__v) }

#[inline]
pub unsafe fn get_mut_monostate<T: Copy, U: Copy, _Tp: Copy, V: Copy>(
    __v: *mut variant<T, __copy_constructor<T, U>>,
) -> *mut _Tp
where
    AccessUnion: GetAltUnionMut_2<U, 1, _Tp, *mut U, V>,
{
    get_mut_variant_1_2::<T, U, _Tp, V>(__v)
}

#[inline]
pub unsafe fn get_mut_4<_Types0: Copy, _Tp: Copy>(
    __v: *mut variant_2<__traits_2<_Types0, _Tp>, __union<0, _Types0, _Tp, 1, 2>>,
) -> *mut _Tp {
    get_mut_variant_1::<__traits_2<_Types0, _Tp>, __union<0, _Types0, _Tp, 1, 2>, _Tp, ()>(__v)
}

#[inline]
pub unsafe fn get_mut_3<_Tp: Copy, _Types1: Copy>(
    __v: *mut variant_2<__traits_2<_Tp, _Types1>, __union<0, _Tp, _Types1, 1, 2>>,
) -> *mut _Tp {
    get_mut_variant_0::<_Tp, _Types1, __union<0, _Tp, _Types1, 1, 2>>(__v)
}

#[inline]
pub unsafe fn get_mut_message_template(
    __v: *mut variant_2<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>,
) -> *mut MessageTemplate {
    get_mut_wasm_value_1(__v)
}

#[inline]
pub unsafe fn get_mut_wasm_value<_Types1: Copy>(
    __v: *mut variant_2<__traits_2<WasmValue, _Types1>, __union<0, WasmValue, _Types1, 1, 2>>,
) -> *mut WasmValue {
    get_mut_wasm_value_0::<_Types1>(__v)
}

#[inline]
pub unsafe fn get_ok_2<T: Copy, _Tp: Copy, const N: usize, U: Copy, V: Copy, W: Copy, X: Copy>(__v: *mut T) -> *mut _Tp
where
    T: Index + ValuelessByException,
    __variant: GetAltDuration<T, N, _Tp, T, U, V, W, X>,
{
    get_ok::<T, _Tp, N, U, V, W, X>(__v)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_3<T: Copy, _Tp: Copy, const N: usize>(__v: *const T) -> *const _Tp
where
    T: Index + ValuelessByException,
    __variant: GetAltVariant<T, N, _Tp, *const T>,
{
    get::<T, _Tp, N>(__v)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_variant<T: Copy, U: Copy, _Tp: Copy, const N: usize>(__v: *const variant_2<T, U>) -> *const _Tp
where
    AccessBase: GetAlt<__copy_assignment_2<T, U>, N, _Tp, *const __impl<__copy_assignment_2<T, U>>>,
{
    get_2::<T, U, _Tp, N>(__v)
}

#[inline]
pub unsafe fn __generic_get_if<_Vp: Copy, T: Copy, const IP: usize>(__v: *const _Vp) -> *const T
where
    _Vp: Index,
    __variant: GetAltVariant<_Vp, IP, T, *const _Vp>,
{
    if !__v.is_null() && __holds_alternative::<_Vp, IP>(__v) {
        &raw const (*<__variant as GetAltVariant<_Vp, IP, T, *const _Vp>>::__get_alt(__v)).__value
    } else {
        std::ptr::null::<T>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_0(__v: *mut VariantRegister) -> *mut i32 {
    if !__v.is_null() && __holds_alternative_i32::<0>(*__v) {
        &raw mut (*__variant::__get_alt_i32_0(__v)).__value
    } else {
        std::ptr::null_mut::<i32>()
    }
}

rt::forward!(*mut VariantRegister as GenericGetIf<i32, 0>: __generic_get_if(__v: Self) -> *mut i32 = __generic_get_if_0);
#[cfg(feature = "testing")]
rt::forward!(*mut variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol> as GenericGetIf<PrintSymbol, 1>: __generic_get_if(__v: Self) -> *mut PrintSymbol = crate::test_::common::copies::lib::variant::__generic_get_if);
#[cfg(feature = "unittests")]
rt::forward!(*mut VariantNumType as GenericGetIf<RefType, 1>: __generic_get_if(__v: Self) -> *mut RefType = __generic_get_if_num_type);

pub trait GenericGetIf<T, const IP: usize>: Sized {
    unsafe fn __generic_get_if(__v: Self) -> *mut T;
}

#[inline]
pub unsafe fn get_if_mut<T: Copy, U: Copy, const IP: usize>(__v: *mut T) -> *mut U
where
    *mut T: GenericGetIf<U, IP>,
{
    <*mut T as GenericGetIf<U, IP>>::__generic_get_if(__v)
}

#[inline]
pub unsafe fn get_if<T: Copy, U: Copy, const IP: usize>(__v: *const T) -> *const U
where
    T: Index,
    __variant: GetAltVariant<T, IP, U, *const T>,
{
    __generic_get_if::<T, U, IP>(__v)
}

#[inline]
pub unsafe fn get_if_mut_2<T: Copy, _Tp: Copy, const N: usize>(__v: *mut T) -> *mut _Tp
where
    *mut T: GenericGetIf<_Tp, N>,
{
    get_if_mut::<T, _Tp, N>(__v)
}

#[inline]
pub unsafe fn get_if_2<T: Copy, _Tp: Copy, const N: usize>(__v: *const T) -> *const _Tp
where
    T: Index,
    __variant: GetAltVariant<T, N, _Tp, *const T>,
{
    get_if::<T, _Tp, N>(__v)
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
        EqualToVoid { _empty: 0 }.call_monostate(__t1, __t2)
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
pub unsafe fn eq_variant(__lhs: *const VariantBinaryOperationHint, __rhs: *const VariantBinaryOperationHint) -> bool {
    if (*__lhs).index() != (*__rhs).index() {
        return false;
    }
    if (*__lhs).valueless_by_exception() {
        return true;
    }
    VisitationVariant::__visit_value_at::<EqualToVoid, VariantBinaryOperationHint>(
        (*__lhs).index(),
        &mut __convert_to_bool::<EqualToVoid> { _empty: 0, _of: std::marker::PhantomData },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn visit_monostate<_Visitor: Copy, T: Copy>(
    __visitor: *mut _Visitor,
    __vs: *const VariantBinaryOperationHint,
) -> T
where
    _Visitor: CallWithArgsAndArgs<monostate, T, monostate, (), 0, 0, 0>
        + CallWithArgsAndArgs<CompareOperationHint, T, CompareOperationHint, (), 0, 0, 0>
        + CallWithArgsAndArgs<BinaryOperationHint, T, BinaryOperationHint, (), 0, 0, 0>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = (*__vs).index();
    match on {
        0 => {
            // New line required
            __invoke_17::<_Visitor, monostate, T, monostate, (), 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_2::<
                    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
                    UnionMonostateTriviallyAvailable,
                    0,
                    monostate,
                >(__vs))
                .__value,
            )
        }
        1 => {
            // New line required
            __invoke_17::<_Visitor, CompareOperationHint, T, CompareOperationHint, (), 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_2::<
                    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
                    UnionMonostateTriviallyAvailable,
                    1,
                    CompareOperationHint,
                >(__vs))
                .__value,
            )
        }
        2 => {
            // New line required
            __invoke_17::<_Visitor, BinaryOperationHint, T, BinaryOperationHint, (), 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_2::<
                    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
                    UnionMonostateTriviallyAvailable,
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

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn visit_monostate_print_embedded_hint_parameter_closure(
    __visitor: *mut PrintEmbeddedHintParameterClosure,
    __vs: *const VariantBinaryOperationHint,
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
                (*__variant::__get_alt_variant_2::<
                    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
                    UnionMonostateTriviallyAvailable,
                    0,
                    monostate,
                >(__vs))
                .__value,
            );
        }
        1 => {
            // New line required
            __invoke::<PrintEmbeddedHintParameterClosure, CompareOperationHint, CompareOperationHint, 0, (), 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_2::<
                    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
                    UnionMonostateTriviallyAvailable,
                    1,
                    CompareOperationHint,
                >(__vs))
                .__value,
            );
        }
        2 => {
            // New line required
            __invoke::<PrintEmbeddedHintParameterClosure, BinaryOperationHint, BinaryOperationHint, 0, (), 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_2::<
                    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
                    UnionMonostateTriviallyAvailable,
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
    _Visitor: CallWithAlt<*const NumType, NumType, 0, (), 0, 0> + CallWithAlt<*const RefType, RefType, 0, (), 0, 0>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantNumType::index(&raw const (*__vs).base);
    match on {
        0 => {
            // New line required
            __invoke::<_Visitor, *const NumType, NumType, 0, (), 0, 0, 0>(
                __visitor,
                &raw const (*__variant::__get_alt_val_type::<0, NumType>(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __invoke::<_Visitor, *const RefType, RefType, 0, (), 0, 0, 0>(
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
pub unsafe fn visit_function_type<_Visitor: Copy>(
    __visitor: *mut _Visitor,
    __vs: *const variant_3<8, CopyAssignmentArrayType>,
) where
    _Visitor: CallWithAlt<*const FunctionType, FunctionType, 0, (), 0, 0>
        + CallWithAlt<*const StructType, StructType, 0, (), 0, 0>
        + CallWithAlt<*const ArrayType, ArrayType, 0, (), 0, 0>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = variant_3::<8, CopyAssignmentArrayType>::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke::<_Visitor, *const FunctionType, FunctionType, 0, (), 0, 0, 0>(
                __visitor,
                &raw const (*__variant::__get_alt_variant_3::<8, CopyAssignmentArrayType, 0, FunctionType>(__vs))
                    .__value,
            );
        }
        1 => {
            // New line required
            __invoke::<_Visitor, *const StructType, StructType, 0, (), 0, 0, 0>(
                __visitor,
                &raw const (*__variant::__get_alt_variant_3::<8, CopyAssignmentArrayType, 1, StructType>(__vs)).__value,
            );
        }
        2 => {
            // New line required
            __invoke::<_Visitor, *const ArrayType, ArrayType, 0, (), 0, 0, 0>(
                __visitor,
                &raw const (*__variant::__get_alt_variant_3::<8, CopyAssignmentArrayType, 2, ArrayType>(__vs)).__value,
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
    __vs: *mut variant_3<8, CopyAssignmentArrayType>,
) where
    _Visitor: CallWithAlt<*mut FunctionType, FunctionType, 0, (), 0, 0>
        + CallWithAlt<*mut StructType, StructType, 0, (), 0, N>
        + CallWithAlt<*mut ArrayType, ArrayType, 0, (), 0, M>,
{
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = variant_3::<8, CopyAssignmentArrayType>::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke::<_Visitor, *mut FunctionType, FunctionType, 0, (), 0, 0, 0>(
                __visitor,
                &raw mut (*__variant::__get_alt_function_type_0(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __invoke::<_Visitor, *mut StructType, StructType, 0, (), 0, N, N>(
                __visitor,
                &raw mut (*__variant::__get_alt_function_type_1(__vs)).__value,
            );
        }
        2 => {
            // New line required
            __invoke::<_Visitor, *mut ArrayType, ArrayType, 0, (), 0, M, M>(
                __visitor,
                &raw mut (*__variant::__get_alt_variant_ref::<
                    FunctionType,
                    StructType,
                    ArrayType,
                    UnionFunctionType,
                    2,
                    ArrayType,
                    *mut UnionAvailable_4<2, ArrayType, 3>,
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
rt::forward!(*mut BinaryOutputVisitor as Visit: visit(__visitor: Self, __vs: *const variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>) = visit_binary_output_visitor);
#[cfg(feature = "unittests")]
rt::forward!(*mut OutputVisitor as Visit: visit(__visitor: Self, __vs: *const variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>) = visit_output_visitor);

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/variant.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
