// Copyright 2020 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/status/internal/statusor_internal.h

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::array::array;
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string::string;
use crate::lib::tuple::{TupleListList, tuple, tuple_4};
use crate::lib::utility::in_place_t;
use crate::lib::vector::vector;
use crate::src::heap::memory_pool::ConstructMove;
use crate::third_party::abseil_cpp::absl::status::statusor;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::{
    Construct, ConstructInPlaceT, StatusOr, throw_bad_status_or_access,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::Deref;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleI8Variant, TupleU8ListU8};
#[cfg(feature = "unittests")]
use crate::lib::variant::{CopyAssignmentElementOfImplCorpusTypeTuple, VariantVariant};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleI8, TupleStringBasicStringCopyableAny,
    TupleU8ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::TupleList;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::statusor::ConstructWithOther;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, __traits_2, variant_2,
    variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_flags::Flag;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Helper {
    pub _empty: u8,
}

/// Construct an instance of T in `p` through placement new, passing Args... to
/// the constructor.
/// This abstraction is here mostly for the gcc performance fix.
pub unsafe fn placement_new<T: Copy>(p: *mut rt::c_void, value: T) { rt::new_at(p as *mut T, value); }

/// Helper base class to hold the data and all operations.
/// We move all this to a base class to allow mixing with the appropriate
/// TraitsBase specialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData<T> {
    pub status: Status,
    pub data: T,
}

impl<T: Copy> StatusOrData<T> {
    /// When T is const, we need some non-const object we can cast to void* for
    /// the placement new. dummy is that object.
    #[inline(always)]
    pub unsafe fn dummy(&self) -> *mut StatusOrDataDummy<T> { &raw const self.data as *mut StatusOrDataDummy<T> }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_2<T> {
    pub status: Status,
    /// When T is const, we need some non-const object we can cast to void* for
    /// the placement new. dummy is that object.
    pub dummy: StatusOrDataDummy<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> StatusOrData_2<T> {
    #[inline(always)]
    pub unsafe fn data(&self) -> *mut T { &raw const self.dummy as *mut T }
}

#[cfg(feature = "unittests")]
pub type StatusOrDataCopyableAnyTuple = StatusOrData<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataElementOfImplCorpusTypeTupleCopyableAny =
    StatusOrData<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

pub type StatusOrDataElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    StatusOrData<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataCopyableAnyList = StatusOrData<TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type StatusOrDataI32 = StatusOrData<TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataString =
    StatusOrData<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataElementOfImplCorpusTypeTupleVariant = StatusOrData<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type StatusOrDataTuple = StatusOrData<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type StatusOrDataVariant = StatusOrData<TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataI8 = StatusOrData<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataElementOfImplCorpusTypeVariantI32 =
    StatusOrData<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataElementOfImplCorpusTypeVariantU32 =
    StatusOrData<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataFlag = StatusOrData<variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

/// data is active iff status.ok()==true
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrDataDummy<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> StatusOrData<T> {
    #[inline]
    pub unsafe fn maybe_move_data(this: *mut Self) -> *mut T { &raw mut (*this).data }

    #[inline]
    pub unsafe fn construct_in_place_t_2(this: *mut Self, p1: in_place_t, args: T) {
        (*this).data = args;
        Self::make_status(this);
    }

    #[inline]
    pub unsafe fn construct_in_place_t(this: *mut Self, p1: in_place_t, args: *mut T)
    where
        T: ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <T as ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).data,
            args,
        );
        Self::make_status(this);
    }

    #[inline]
    pub unsafe fn construct_in_place_t_3<U: Copy>(this: *mut Self, p1: in_place_t, args: U)
    where
        T: NewWithZone<U, (), false, (), (), false>,
    {
        (*this).data = <T as NewWithZone<U, (), false, (), (), false>>::new(args);
        Self::make_status(this);
    }

    #[inline]
    pub unsafe fn construct_in_place_t_move(this: *mut Self, p1: in_place_t, args: *mut T) {
        (*this).data = *args;
        Self::make_status(this);
    }

    #[inline]
    pub unsafe fn construct_from_status<U: Copy>(this: *mut Self, v: U)
    where
        Status: NewCopy<U>,
    {
        (*this).status = <Status as NewCopy<U>>::new_copy(v);
        Self::ensure_not_ok(this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            <T as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status) }

    #[inline]
    pub unsafe fn ensure_ok(this: *const Self) {
        if !Self::ok(this) {
            Helper::crash(&raw const (*this).status);
        }
    }

    #[inline]
    pub unsafe fn ensure_not_ok(this: *mut Self) {
        if Self::ok(this) {
            Helper::handle_invalid_status_ctor_arg(&raw mut (*this).status);
        }
    }

    /// Construct the status (ie. status) through placement new with the passed
    /// argument.
    #[inline]
    pub unsafe fn make_status(this: *mut Self) {
        placement_new::<Status>(&raw mut (*this).status as *mut rt::c_void, Status::new());
    }

    #[inline]
    pub unsafe fn make_status_status(this: *mut Self, args: *mut Status) {
        placement_new::<Status>(&raw mut (*this).status as *mut rt::c_void, Status::new_move(args));
    }
}

impl<T: Copy> StatusOrData_2<T> {
    #[inline]
    pub unsafe fn construct_in_place_t(this: *mut Self, p1: in_place_t, args: T) {
        *(*this).data() = args;
        Self::make_status(this);
    }

    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self, v: U)
    where
        Status: NewCopy<U>,
    {
        (*this).status = <Status as NewCopy<U>>::new_copy(v);
        Self::ensure_not_ok(this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status) }

    #[inline]
    pub unsafe fn ensure_ok(this: *const Self) {
        if !Self::ok(this) {
            Helper::crash(&raw const (*this).status);
        }
    }

    #[inline]
    pub unsafe fn ensure_not_ok(this: *mut Self) {
        if Self::ok(this) {
            Helper::handle_invalid_status_ctor_arg(&raw mut (*this).status);
        }
    }

    #[inline]
    pub unsafe fn make_status(this: *mut Self) {
        placement_new::<Status>(&raw mut (*this).status as *mut rt::c_void, Status::new());
    }
}

impl<T: Copy> StatusOrData<list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            list::<T, allocator<T>>::destroy(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<*mut RemoteFile> as ConstructWithOther<*mut LocalRemoteFile>: construct(this: *mut Self, other: *mut StatusOrData<*mut LocalRemoteFile>) = StatusOrData::<*mut RemoteFile>::construct);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<OptionalStringBasicString> as ConstructWithOther<string>: construct(this: *mut Self, other: *mut StatusOrData<string>) = StatusOrData::<OptionalStringBasicString>::construct);

impl<T: Copy> ConstructInPlaceT<T, T> for StatusOrData_2<T> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, args: T) {
        StatusOrData_2::<T>::construct_in_place_t(this, p1, args)
    }
}

impl<T: Copy> ConstructInPlaceT<*mut T, T> for StatusOrData<T>
where
    T: ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, args: *mut T) {
        StatusOrData::<T>::construct_in_place_t(this, p1, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<string_view> as ConstructInPlaceT<*const [i8; 12], *const [i8; 12]>: construct(this: *mut Self, p1: in_place_t, args: *const [i8; 12]) = StatusOrData::<string_view>::construct_in_place_t_i8);

pub trait NewCopy<T>: Sized {
    unsafe fn new_copy(x: T) -> Status;
}

impl<U: Copy, T: Copy> Construct<U> for StatusOrData<T>
where
    Status: NewCopy<U>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, v: U) { StatusOrData::<T>::construct_from_status::<U>(this, v) }
}

impl<U: Copy, T: Copy> Construct<U> for StatusOrData_2<T>
where
    Status: NewCopy<U>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, v: U) { StatusOrData_2::<T>::construct::<U>(this, v) }
}

impl<T: Copy> statusor::Destroy for StatusOrData_2<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StatusOrData_2::<T>::destroy(this) }
}

impl<T: Copy> statusor::Destroy for StatusOrData<T>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StatusOrData::<T>::destroy_2(this) }
}

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyCopyableAnyTuple =
    StatusOrDataDummy<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyElementOfImplCorpusTypeTupleCopyableAny =
    StatusOrDataDummy<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

pub type StatusOrDataDummyElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    StatusOrDataDummy<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyCopyableAnyList = StatusOrDataDummy<TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type StatusOrDataDummyI32 = StatusOrDataDummy<TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyString =
    StatusOrDataDummy<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyElementOfImplCorpusTypeTupleVariant = StatusOrDataDummy<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyTuple = StatusOrDataDummy<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyVariant = StatusOrDataDummy<TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyI8 = StatusOrDataDummy<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyElementOfImplCorpusTypeVariantI32 =
    StatusOrDataDummy<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyElementOfImplCorpusTypeVariantU32 =
    StatusOrDataDummy<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyFlag = StatusOrDataDummy<variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type OperatorBaseCopyableAnyTuple = OperatorBase<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseElementOfImplCorpusTypeTupleCopyableAny =
    OperatorBase<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

pub type OperatorBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    OperatorBase<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseCopyableAnyList = OperatorBase<TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type OperatorBaseI32 = OperatorBase<TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseString =
    OperatorBase<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseElementOfImplCorpusTypeTupleVariant = OperatorBase<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type OperatorBaseTuple = OperatorBase<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type OperatorBaseVariant = OperatorBase<TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseI8 = OperatorBase<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseElementOfImplCorpusTypeVariantI32 =
    OperatorBase<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseElementOfImplCorpusTypeVariantU32 =
    OperatorBase<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseFlag = OperatorBase<variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

impl<T: Copy> OperatorBase<T> {
    #[inline]
    pub unsafe fn self_mut<U: Copy>(this: *mut Self) -> *mut StatusOr<T, U> { this as *mut StatusOr<T, U> }

    #[inline]
    pub unsafe fn deref_mut(this: *mut Self) -> *mut T {
        StatusOrData::<T>::ensure_ok(Self::self_mut::<StatusOrData<T>>(this) as *const StatusOrData<T>);
        &raw mut (*Self::self_mut::<StatusOrData<T>>(this)).base.data
    }

    #[inline]
    pub unsafe fn deref_move_2(this: *mut Self) -> *mut T {
        StatusOrData_2::<T>::ensure_ok(Self::self_mut::<StatusOrData_2<T>>(this) as *const StatusOrData_2<T>);
        (*Self::self_mut::<StatusOrData_2<T>>(this)).base.data()
    }

    #[inline]
    pub unsafe fn deref_move(this: *mut Self) -> *mut T {
        StatusOrData::<T>::ensure_ok(Self::self_mut::<StatusOrData<T>>(this) as *const StatusOrData<T>);
        &raw mut (*Self::self_mut::<StatusOrData<T>>(this)).base.data
    }

    #[inline]
    pub unsafe fn value_2(this: *mut Self) -> *mut T {
        if !StatusOr::<T, StatusOrData_2<T>>::ok(Self::self_mut::<StatusOrData_2<T>>(this)) {
            throw_bad_status_or_access(
                &mut rt::scoped(Status::new_move(&raw mut (*Self::self_mut::<StatusOrData_2<T>>(this)).base.status)).0,
            );
        }
        (*Self::self_mut::<StatusOrData_2<T>>(this)).base.data()
    }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut T {
        if !<StatusOr<T>>::ok(Self::self_mut::<StatusOrData<T>>(this)) {
            throw_bad_status_or_access(
                &mut rt::scoped(Status::new_move(&raw mut (*Self::self_mut::<StatusOrData<T>>(this)).base.status)).0,
            );
        }
        &raw mut (*Self::self_mut::<StatusOrData<T>>(this)).base.data
    }
}

rt::forward!(OperatorBase<bool> as Deref<bool>: deref(this: *mut Self) -> *mut bool = Self::deref_move_2);
rt::forward!(OperatorBase<i8> as Deref<i8>: deref(this: *mut Self) -> *mut i8 = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleI8> as Deref<TupleI8>: deref(this: *mut Self) -> *mut TupleI8 = Self::deref_move_2);
rt::forward!(OperatorBase<u8> as Deref<u8>: deref(this: *mut Self) -> *mut u8 = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<CopyableAny> as Deref<CopyableAny>: deref(this: *mut Self) -> *mut CopyableAny = Self::deref_move);
rt::forward!(OperatorBase<usize> as Deref<ElementOfImplCorpusType>: deref(this: *mut Self) -> *mut ElementOfImplCorpusType = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<ASTNode> as Deref<ASTNode>: deref(this: *mut Self) -> *mut ASTNode = Self::deref_move);
rt::forward!(OperatorBase<i32> as Deref<i32>: deref(this: *mut Self) -> *mut i32 = Self::deref_move);
rt::forward!(OperatorBase<array<u8, 16>> as Deref<array<u8, 16>>: deref(this: *mut Self) -> *mut array<u8, 16> = Self::deref_move);

impl<T: Copy> Deref<list<T, allocator<T>>> for OperatorBase<list<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut list<T, allocator<T>> {
        OperatorBase::<list<T, allocator<T>>>::deref_move(this)
    }
}

rt::forward!(OperatorBase<OptionalStringBasicString> as Deref<OptionalStringBasicString>: deref(this: *mut Self) -> *mut OptionalStringBasicString = Self::deref_move);
rt::forward!(OperatorBase<string> as Deref<string>: deref(this: *mut Self) -> *mut string = Self::deref_move);

impl<T: Copy, U: Copy> Deref<tuple_4<T, T, T, U>> for OperatorBase<tuple_4<T, T, T, U>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut tuple_4<T, T, T, U> {
        OperatorBase::<tuple_4<T, T, T, U>>::deref_move(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> Deref<tuple<T, U, V>> for OperatorBase<tuple<T, U, V>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut tuple<T, U, V> { OperatorBase::<tuple<T, U, V>>::deref_move(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleCopyableAnyCopyableAny> as Deref<TupleCopyableAnyCopyableAny>: deref(this: *mut Self) -> *mut TupleCopyableAnyCopyableAny = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleCopyableAny> as Deref<TupleCopyableAny>: deref(this: *mut Self) -> *mut TupleCopyableAny = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleElementOfImplCorpusTypeU8> as Deref<TupleElementOfImplCorpusTypeU8>: deref(this: *mut Self) -> *mut TupleElementOfImplCorpusTypeU8 = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleU8ListU8> as Deref<TupleU8ListU8>: deref(this: *mut Self) -> *mut TupleU8ListU8 = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleI8Variant> as Deref<TupleI8Variant>: deref(this: *mut Self) -> *mut TupleI8Variant = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleElementOfImplCorpusTypeVariant> as Deref<TupleElementOfImplCorpusTypeVariant>: deref(this: *mut Self) -> *mut TupleElementOfImplCorpusTypeVariant = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleElementOfImplCorpusTypeVariantVariant> as Deref<TupleElementOfImplCorpusTypeVariantVariant>: deref(this: *mut Self) -> *mut TupleElementOfImplCorpusTypeVariantVariant = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleU8ElementOfImplCorpusType> as Deref<TupleU8ElementOfImplCorpusType>: deref(this: *mut Self) -> *mut TupleU8ElementOfImplCorpusType = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBaseElementOfImplCorpusTypeVariantI32 as Deref<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>: deref(this: *mut Self) -> *mut variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<VariantVariant> as Deref<VariantVariant>: deref(this: *mut Self) -> *mut VariantVariant = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> as Deref<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>: deref(this: *mut Self) -> *mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> = Self::deref_move);

impl<T: Copy> Deref<vector<T, allocator<T>>> for OperatorBase<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut vector<T, allocator<T>> {
        OperatorBase::<vector<T, allocator<T>>>::deref_move(this)
    }
}

rt::forward!(OperatorBase<u16> as Deref<u16>: deref(this: *mut Self) -> *mut u16 = Self::deref_move);
