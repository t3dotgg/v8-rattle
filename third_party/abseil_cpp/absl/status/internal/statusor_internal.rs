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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::array::array;
use crate::lib::list::{ListI32Allocator, list};
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, tuple, tuple_2, tuple_3, tuple_4};
use crate::lib::utility::in_place_t;
use crate::lib::vector::{VectorI32Allocator, vector};
use crate::third_party::abseil_cpp::absl::status::status::{NewCopy, Status};
use crate::third_party::abseil_cpp::absl::status::statusor::{StatusOr, throw_bad_status_or_access};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::lib::list::{ListElementOfImplCorpusTypeTupleVariantTupleAllocator, ListVariant};
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantTupleListTupleVariantTupleListTuple;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::ListTuple;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "v8")]
use crate::lib::variant::{VariantElementOfImplCorpusTypeI8, VariantI32};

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

pub type StatusOrDataI32Array = StatusOrData<array<i32, 4>>;

pub type StatusOrDataU8Array = StatusOrData<array<u8, 16>>;

pub type StatusOrDataStringView = StatusOrData<basic_string_view<i8, CharTraitsI8>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataCopyableAnyTuple = StatusOrData<tuple_2<CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataElementOfImplCorpusTypeTupleCopyableAny =
    StatusOrData<tuple_2<ElementOfImplCorpusType, CopyableAny>>;

pub type StatusOrDataElementOfImplCorpusTypeTupleU8 = StatusOrData<tuple_2<ElementOfImplCorpusType, u8>>;

pub type StatusOrDataI32ListTuple = StatusOrData<tuple_2<ListI32Allocator, ListI32Allocator>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataElementOfImplCorpusTypeTupleVariantTupleListTuple = StatusOrData<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

#[cfg(feature = "unittests")]
pub type StatusOrDataTuple = StatusOrData<tuple_2<ListVariant, ElementOfImplCorpusType>>;

pub type StatusOrDataString = StatusOrData<tuple<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataCopyableAnyTupleTuple = StatusOrData<tuple<tuple<CopyableAny>>>;

pub type StatusOrDataElementOfImplCorpusTypeTupleTuple = StatusOrData<tuple<tuple<usize>>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    StatusOrData<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type StatusOrDataI32VectorTuple = StatusOrData<tuple_2<VectorI32Allocator, i32>>;

pub type StatusOrDataU8Tuple = StatusOrData<tuple_2<u8, ElementOfImplCorpusType>>;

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
        T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <T as ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).data,
            args,
        );
        Self::make_status(this);
    }

    #[inline]
    pub unsafe fn construct_in_place_t_3<U: Copy>(this: *mut Self, p1: in_place_t, args: U)
    where
        T: New<U, false, (), (), (), false>,
    {
        (*this).data = <T as New<U, false, (), (), (), false>>::new(args);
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
    pub unsafe fn destroy_2(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            <T as modules_fuzztest::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).data);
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

impl<T: Copy> StatusOrData<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            tuple_2::<list<T, allocator<T>>, list<T, allocator<T>>>::destroy_3(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl<T: Copy, U: Copy> StatusOrData<tuple_2<T, U>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            tuple_2::<T, U>::destroy_4(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

pub trait Construct_3<U>: Sized {
    unsafe fn construct(this: *mut Self, other: *mut StatusOrData<U>);
}

#[cfg(feature = "unittests")]
impl Construct_3<*mut LocalRemoteFile> for StatusOrData<*mut RemoteFile> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, other: *mut StatusOrData<*mut LocalRemoteFile>) {
        StatusOrData::<*mut RemoteFile>::construct(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<basic_string<i8>> for StatusOrData<OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, other: *mut StatusOrData<basic_string<i8>>) {
        StatusOrData::<OptionalStringBasicString>::construct(this, other)
    }
}

pub trait Construct<T, Args0>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_t, args: T);
}

impl<T: Copy> Construct<T, T> for StatusOrData_2<T> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, args: T) {
        StatusOrData_2::<T>::construct_in_place_t(this, p1, args)
    }
}

impl<T: Copy> Construct<*mut T, T> for StatusOrData<T>
where
    T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, args: *mut T) {
        StatusOrData::<T>::construct_in_place_t(this, p1, args)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const [i8; 12], *const [i8; 12]> for StatusOrDataStringView {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, args: *const [i8; 12]) {
        StatusOrDataStringView::construct_in_place_t_i8(this, p1, args)
    }
}

pub trait Construct_2<T>: Sized {
    unsafe fn construct(this: *mut Self, v: T);
}

impl<U: Copy, T: Copy> Construct_2<U> for StatusOrData<T>
where
    Status: NewCopy<U>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, v: U) { StatusOrData::<T>::construct_from_status::<U>(this, v) }
}

impl<U: Copy, T: Copy> Construct_2<U> for StatusOrData_2<T>
where
    Status: NewCopy<U>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, v: U) { StatusOrData_2::<T>::construct::<U>(this, v) }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<T: Copy> Destroy for StatusOrData_2<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StatusOrData_2::<T>::destroy(this) }
}

impl<T: Copy> Destroy for StatusOrData<T>
where
    T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StatusOrData::<T>::destroy(this) }
}

pub type StatusOrDataDummyI32Array = StatusOrDataDummy<array<i32, 4>>;

pub type StatusOrDataDummyU8Array = StatusOrDataDummy<array<u8, 16>>;

pub type StatusOrDataDummyStringView = StatusOrDataDummy<basic_string_view<i8, CharTraitsI8>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyCopyableAnyTuple = StatusOrDataDummy<tuple_2<CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyElementOfImplCorpusTypeTupleCopyableAny =
    StatusOrDataDummy<tuple_2<ElementOfImplCorpusType, CopyableAny>>;

pub type StatusOrDataDummyElementOfImplCorpusTypeTupleU8 = StatusOrDataDummy<tuple_2<ElementOfImplCorpusType, u8>>;

pub type StatusOrDataDummyI32ListTuple = StatusOrDataDummy<tuple_2<ListI32Allocator, ListI32Allocator>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyElementOfImplCorpusTypeTupleVariantTupleListTuple = StatusOrDataDummy<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyTuple = StatusOrDataDummy<tuple_2<ListVariant, ElementOfImplCorpusType>>;

pub type StatusOrDataDummyString = StatusOrDataDummy<tuple<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyCopyableAnyTupleTuple = StatusOrDataDummy<tuple<tuple<CopyableAny>>>;

pub type StatusOrDataDummyElementOfImplCorpusTypeTupleTuple = StatusOrDataDummy<tuple<tuple<usize>>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    StatusOrDataDummy<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type StatusOrDataDummyI32VectorTuple = StatusOrDataDummy<tuple_2<VectorI32Allocator, i32>>;

pub type StatusOrDataDummyU8Tuple = StatusOrDataDummy<tuple_2<u8, ElementOfImplCorpusType>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type OperatorBaseI32Array = OperatorBase<array<i32, 4>>;

pub type OperatorBaseU8Array = OperatorBase<array<u8, 16>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseCopyableAnyTuple = OperatorBase<tuple_2<CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseElementOfImplCorpusTypeTupleCopyableAny =
    OperatorBase<tuple_2<ElementOfImplCorpusType, CopyableAny>>;

pub type OperatorBaseElementOfImplCorpusTypeTupleU8 = OperatorBase<tuple_2<ElementOfImplCorpusType, u8>>;

pub type OperatorBaseI32ListTuple = OperatorBase<tuple_2<ListI32Allocator, ListI32Allocator>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseElementOfImplCorpusTypeTupleVariantTupleListTuple = OperatorBase<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

#[cfg(feature = "unittests")]
pub type OperatorBaseTuple = OperatorBase<tuple_2<ListVariant, ElementOfImplCorpusType>>;

pub type OperatorBaseString = OperatorBase<tuple<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseCopyableAnyTupleTuple = OperatorBase<tuple<tuple<CopyableAny>>>;

pub type OperatorBaseElementOfImplCorpusTypeTupleTuple = OperatorBase<tuple<tuple<usize>>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    OperatorBase<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type OperatorBaseI32VectorTuple = OperatorBase<tuple_2<VectorI32Allocator, i32>>;

pub type OperatorBaseU8Tuple = OperatorBase<tuple_2<u8, ElementOfImplCorpusType>>;

impl<T: Copy> OperatorBase<T> {
    #[inline]
    pub unsafe fn self_mut<U: Copy>(this: *mut Self) -> *mut U { this as *mut U }

    #[inline]
    pub unsafe fn deref_mut(this: *mut Self) -> *mut T {
        StatusOrData::<T>::ensure_ok(Self::self_mut::<StatusOr<T>>(this) as *const StatusOrData<T>);
        &raw mut (*Self::self_mut::<StatusOr<T>>(this)).base.data
    }

    #[inline]
    pub unsafe fn deref_mut_3(this: *mut Self) -> *mut T {
        StatusOrData_2::<T>::ensure_ok(
            Self::self_mut::<StatusOr<T, StatusOrData_2<T>>>(this) as *const StatusOrData_2<T>
        );
        (*Self::self_mut::<StatusOr<T, StatusOrData_2<T>>>(this)).base.data()
    }

    #[inline]
    pub unsafe fn deref_mut_2(this: *mut Self) -> *mut T {
        StatusOrData::<T>::ensure_ok(Self::self_mut::<StatusOr<T>>(this) as *const StatusOrData<T>);
        &raw mut (*Self::self_mut::<StatusOr<T>>(this)).base.data
    }

    #[inline]
    pub unsafe fn value_2(this: *mut Self) -> *mut T {
        if !StatusOr::<T, StatusOrData_2<T>>::ok_2(Self::self_mut::<StatusOr<T, StatusOrData_2<T>>>(this)) {
            throw_bad_status_or_access(
                &mut rt::scoped(Status::new_move(
                    &raw mut (*Self::self_mut::<StatusOr<T, StatusOrData_2<T>>>(this)).base.status,
                ))
                .0,
            );
        }
        (*Self::self_mut::<StatusOr<T, StatusOrData_2<T>>>(this)).base.data()
    }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut T {
        if !<StatusOr<T>>::ok(Self::self_mut::<StatusOr<T>>(this)) {
            throw_bad_status_or_access(
                &mut rt::scoped(Status::new_move(&raw mut (*Self::self_mut::<StatusOr<T>>(this)).base.status)).0,
            );
        }
        &raw mut (*Self::self_mut::<StatusOr<T>>(this)).base.data
    }
}

pub trait Deref<T>: Sized {
    unsafe fn deref(this: *mut Self) -> *mut T;
}

impl Deref<bool> for OperatorBase<bool> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut bool { OperatorBase::<bool>::deref_mut_3(this) }
}

impl Deref<i8> for OperatorBase<i8> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut i8 { OperatorBase::<i8>::deref_mut_3(this) }
}

impl Deref<tuple<i8>> for OperatorBase<tuple<i8>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut tuple<i8> { OperatorBase::<tuple<i8>>::deref_mut_3(this) }
}

impl Deref<u8> for OperatorBase<u8> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut u8 { OperatorBase::<u8>::deref_mut_3(this) }
}

#[cfg(feature = "unittests")]
impl Deref<CopyableAny> for OperatorBase<CopyableAny> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut CopyableAny { OperatorBase::<CopyableAny>::deref_mut_2(this) }
}

impl Deref<ElementOfImplCorpusType> for OperatorBase<usize> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut ElementOfImplCorpusType { OperatorBase::<usize>::deref_mut_2(this) }
}

#[cfg(feature = "unittests")]
impl Deref<ASTNode> for OperatorBase<ASTNode> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut ASTNode { OperatorBase::<ASTNode>::deref_mut_2(this) }
}

impl Deref<i32> for OperatorBase<i32> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut i32 { OperatorBase::<i32>::deref_mut_2(this) }
}

impl Deref<array<u8, 16>> for OperatorBaseU8Array {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut array<u8, 16> { OperatorBaseU8Array::deref_mut_2(this) }
}

impl<T: Copy> Deref<list<T, allocator<T>>> for OperatorBase<list<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut list<T, allocator<T>> {
        OperatorBase::<list<T, allocator<T>>>::deref_mut_2(this)
    }
}

#[cfg(feature = "unittests")]
impl Deref<ListTuple> for OperatorBase<ListTuple> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut ListTuple { OperatorBase::<ListTuple>::deref_mut_2(this) }
}

impl Deref<OptionalStringBasicString> for OperatorBase<OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut OptionalStringBasicString {
        OperatorBase::<OptionalStringBasicString>::deref_mut_2(this)
    }
}

impl Deref<basic_string<i8>> for OperatorBase<basic_string<i8>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut basic_string<i8> { OperatorBase::<basic_string<i8>>::deref_mut_2(this) }
}

impl<T: Copy, U: Copy> Deref<tuple_4<T, T, T, U>> for OperatorBase<tuple_4<T, T, T, U>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut tuple_4<T, T, T, U> {
        OperatorBase::<tuple_4<T, T, T, U>>::deref_mut_2(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> Deref<tuple_3<T, U, V>> for OperatorBase<tuple_3<T, U, V>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut tuple_3<T, U, V> { OperatorBase::<tuple_3<T, U, V>>::deref_mut_2(this) }
}

impl<T: Copy, U: Copy> Deref<tuple_2<T, U>> for OperatorBase<tuple_2<T, U>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut tuple_2<T, U> { OperatorBase::<tuple_2<T, U>>::deref_mut_2(this) }
}

#[cfg(feature = "unittests")]
impl Deref<tuple<CopyableAny>> for OperatorBase<tuple<CopyableAny>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut tuple<CopyableAny> {
        OperatorBase::<tuple<CopyableAny>>::deref_mut_2(this)
    }
}

impl Deref<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>
    for OperatorBase<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>
{
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8 {
        OperatorBase::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>::deref_mut_2(this)
    }
}

#[cfg(feature = "unittests")]
impl Deref<tuple<VariantElementOfImplCorpusTypeI8>> for OperatorBase<tuple<VariantElementOfImplCorpusTypeI8>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut tuple<VariantElementOfImplCorpusTypeI8> {
        OperatorBase::<tuple<VariantElementOfImplCorpusTypeI8>>::deref_mut_2(this)
    }
}

#[cfg(feature = "unittests")]
impl Deref<tuple<VariantElementOfImplCorpusTypeVariantTuple>>
    for OperatorBase<tuple<VariantElementOfImplCorpusTypeVariantTuple>>
{
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut tuple<VariantElementOfImplCorpusTypeVariantTuple> {
        OperatorBase::<tuple<VariantElementOfImplCorpusTypeVariantTuple>>::deref_mut_2(this)
    }
}

#[cfg(feature = "unittests")]
impl Deref<VariantI32> for OperatorBase<VariantI32> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut VariantI32 { OperatorBase::<VariantI32>::deref_mut_2(this) }
}

#[cfg(feature = "unittests")]
impl Deref<VariantElementOfImplCorpusTypeTupleTuple> for OperatorBase<VariantElementOfImplCorpusTypeTupleTuple> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut VariantElementOfImplCorpusTypeTupleTuple {
        OperatorBase::<VariantElementOfImplCorpusTypeTupleTuple>::deref_mut_2(this)
    }
}

impl<T: Copy> Deref<vector<T, allocator<T>>> for OperatorBase<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut vector<T, allocator<T>> {
        OperatorBase::<vector<T, allocator<T>>>::deref_mut_2(this)
    }
}

impl Deref<u16> for OperatorBase<u16> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut u16 { OperatorBase::<u16>::deref_mut_2(this) }
}

#[cfg(feature = "unittests")]
impl Deref<VariantTupleListTupleVariantTupleListTuple> for OperatorBase<VariantTupleListTupleVariantTupleListTuple> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        OperatorBase::<VariantTupleListTupleVariantTupleListTuple>::deref_mut_list(this)
    }
}
