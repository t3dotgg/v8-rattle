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

use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::time::time::Duration;
use crate::lib::array::array;
use crate::lib::list::{DeleteNode, __list_imp, list};
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    ConstructMoveUsize, Destroy_2, Destroy_3, NewMoveUsize, TupleArray, TupleI32I32U8, TupleImplUsize_2, TupleList,
    TupleListList, TupleTuple, __tuple_impl_3, tuple, tuple_13, tuple_1_2, tuple_1_3, tuple_1_4, tuple_4,
};
use crate::lib::utility::in_place_t;
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::status::statusor;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::{Construct, StatusOr, throw_bad_status_or_access};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::Deref_3;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleI8Variant,
    TupleU8ListTupleU8, TupleU8ListU8,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{CopyAssignmentElementOfImplCorpusTypeTuple, VariantElementOfImplCorpusType, VariantVariant};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleI32VectorI32, TupleI8,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString,
    TupleU8ElementOfImplCorpusType, TupleU8Tuple,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
#[cfg(feature = "v8")]
use crate::lib::variant::Destroy;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::TupleVariant;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    CopyConstructorElementOfImplCorpusType, DestroyClosure, GenericConstructClosure, New,
    TraitsElementOfImplCorpusType, UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag,
    UnionI8, VisitAlt, VisitAltAt, VisitationBase, __base, __copy_assignment, __copy_constructor, __copy_constructor_2,
    __dtor, __move_constructor, __traits_2, variant, variant_2, variant_3,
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
pub unsafe fn placement_new<T: Copy>(p: Ptr<rt::c_void>, value: T) { rt::new_at(p.cast::<T>(), value); }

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
    pub unsafe fn dummy(&self) -> Ptr<StatusOrDataDummy<T>> {
        Ptr::new(&raw const self.data as *mut StatusOrDataDummy<T>)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_2<T> {
    pub status: Status,
    /// When T is const, we need some non-const object we can cast to void* for
    /// the placement new. dummy is that object.
    pub dummy: StatusOrDataDummy<T>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> StatusOrData_2<T> {
    #[inline(always)]
    pub unsafe fn data(&self) -> Ptr<T> { Ptr::new(&raw const self.dummy as *mut T) }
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
pub type StatusOrDataI8 = StatusOrData<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataElementOfImplCorpusTypeVariantI32 =
    StatusOrData<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataElementOfImplCorpusTypeVariantU32 =
    StatusOrData<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataFlag = StatusOrData<variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

/// data is active iff status.ok()==true
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrDataDummy<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> StatusOrData<T> {
    #[inline]
    pub unsafe fn maybe_move_data(&self) -> Ptr<T> { self.data.p() }

    #[inline]
    pub unsafe fn construct_in_place_t(&self, p1: in_place_t, args: T) {
        self.m().data = args;
        self.make_status();
    }

    #[inline]
    pub unsafe fn construct_in_place_t_2<U: Copy>(&self, p1: in_place_t, args: U)
    where
        T: NewWithZone<U, false, (), (), (), false>,
    {
        self.m().data = <T as NewWithZone<U, false, (), (), (), false>>::new(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn construct_in_place_t_move(&self, p1: in_place_t, args: Ptr<T>) {
        self.m().data = *args;
        self.make_status();
    }

    #[inline]
    pub unsafe fn construct_from_status_status(&self, v: Ptr<Status>) {
        self.m().status = Status::new_move(v);
        self.ensure_not_ok();
    }

    #[inline]
    pub unsafe fn construct_from_status(&self, v: Ptr<Status>) {
        self.m().status = Status::new_copy(v);
        self.ensure_not_ok();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.ok() {
            self.status.destroy();
        } else {
            self.status.destroy();
        }
    }

    #[inline]
    pub unsafe fn ok(&self) -> bool { self.status.ok() }

    #[inline]
    pub unsafe fn ensure_ok(&self) {
        if !self.ok() {
            Helper::crash(self.status.p());
        }
    }

    #[inline]
    pub unsafe fn ensure_not_ok(&self) {
        if self.ok() {
            Helper::handle_invalid_status_ctor_arg(self.status.p());
        }
    }

    /// Construct the status (ie. status) through placement new with the passed
    /// argument.
    #[inline]
    pub unsafe fn make_status(&self) { placement_new(self.status.p().cast(), Status::new()); }

    #[inline]
    pub unsafe fn make_status_status(&self, args: Ptr<Status>) {
        placement_new(self.status.p().cast(), Status::new_move(args));
    }
}

impl<T: Copy> StatusOrData_2<T> {
    #[inline]
    pub unsafe fn construct_in_place_t(&self, p1: in_place_t, args: T) {
        *self.data().m() = args;
        self.make_status();
    }

    #[inline]
    pub unsafe fn construct(&self, v: Ptr<Status>) {
        self.m().status = Status::new_copy(v);
        self.ensure_not_ok();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.ok() {
            self.status.destroy();
        } else {
            self.status.destroy();
        }
    }

    #[inline]
    pub unsafe fn ok(&self) -> bool { self.status.ok() }

    #[inline]
    pub unsafe fn ensure_ok(&self) {
        if !self.ok() {
            Helper::crash(self.status.p());
        }
    }

    #[inline]
    pub unsafe fn ensure_not_ok(&self) {
        if self.ok() {
            Helper::handle_invalid_status_ctor_arg(self.status.p());
        }
    }

    #[inline]
    pub unsafe fn make_status(&self) { placement_new(self.status.p().cast(), Status::new()); }
}

impl<T: Copy> StatusOrData<list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn construct_in_place_t_list(&self, p1: in_place_t, args: Ptr<list<T, allocator<T>>>) {
        self.data.construct_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_2<U: Copy>(&self)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, U>,
    {
        if self.ok() {
            self.status.destroy();
            self.data.destroy::<U>();
        } else {
            self.status.destroy();
        }
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> StatusOrData<tuple_4<T, U, V, W>> {
    #[inline]
    pub unsafe fn construct_in_place_t_tuple(&self, p1: in_place_t, args: Ptr<tuple_4<T, U, V, W>>)
    where
        TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
    {
        self.m().data = tuple_4::<T, U, V, W>::new_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        TupleImplUsize_2<T, U, V, W>: Destroy_3,
    {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl<T: Copy, U: Copy, V: Copy> StatusOrData<tuple<T, U, V>> {
    #[inline]
    pub unsafe fn construct_in_place_t_tuple(&self, p1: in_place_t, args: Ptr<tuple<T, U, V>>)
    where
        __tuple_impl_3<T, U, V>: ConstructMoveUsize,
    {
        self.data.construct_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        __tuple_impl_3<T, U, V>: Destroy_2,
    {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl<T: Copy> StatusOrData<TupleList<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn construct_in_place_t_list_tuple(&self, p1: in_place_t, args: Ptr<TupleList<list<T, allocator<T>>>>) {
        self.data.construct_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
    {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl<T: Copy> StatusOrData<TupleListList<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn construct_in_place_t_list_tuple(
        &self,
        p1: in_place_t,
        args: Ptr<TupleListList<list<T, allocator<T>>>>,
    ) {
        self.data.construct_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
    {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> StatusOrData<variant<T, __copy_constructor<T, U>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_in_place_t_variant(&self, p1: in_place_t, args: Ptr<variant<T, __copy_constructor<T, U>>>)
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
        self.data.construct_move(args);
        self.make_status();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
        __base<U>: Destroy,
    {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl<T: Copy> StatusOrData<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_2(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<Ptr<RemoteFile>> as Construct<Ptr<LocalRemoteFile>>: construct(&self, other: Ptr<StatusOrData<Ptr<LocalRemoteFile>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<OptionalStringBasicString> as Construct<string>: construct(&self, other: Ptr<StatusOrData<string>>) = Self::construct);
rt::forward!(StatusOrData<Duration> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(StatusOrData<f64> as statusor::Destroy<()>: destroy(&self) = Self::destroy);

impl<T: Copy> statusor::Destroy<()> for StatusOrData<Ptr<T>> {
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<Ptr<T>>::destroy(self) }
}

impl statusor::Destroy<()> for StatusOrData<usize> {
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<usize>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TimeBudgetType> as statusor::Destroy<()>: destroy(&self) = Self::destroy);

impl statusor::Destroy<()> for StatusOrData<i32> {
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<i32>::destroy(self) }
}

impl<T: Copy, const N: usize> statusor::Destroy<()> for StatusOrData<array<T, N>> {
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<array<T, N>>::destroy(self) }
}

rt::forward!(StatusOrData<string_view> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleF64> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(StatusOrDataElementOfImplCorpusTypeTupleElementOfImplCorpusType as statusor::Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(StatusOrData<tuple_13<ElementOfImplCorpusType, u8, bool>> as statusor::Destroy<()>: destroy(&self) = Self::destroy);

impl<T: Copy, U: Copy> statusor::Destroy<()> for StatusOrData<tuple<T, ElementOfImplCorpusType, U>> {
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<tuple<T, ElementOfImplCorpusType, U>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleElementOfImplCorpusTypeU8> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(StatusOrData<tuple_1_3> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(StatusOrData<tuple<i32, i32, tuple_1_2>> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(StatusOrData<tuple_1_2> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(StatusOrData<TupleArray<array<i32, 4>>> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(StatusOrData<TupleTuple<tuple_1_3>> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleElementOfImplCorpusTypeTuple> as statusor::Destroy<()>: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> statusor::Destroy<()> for StatusOrData<TupleVariant<variant_3<__traits_2<T, U>, V>>> {
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<TupleVariant<variant_3<__traits_2<T, U>, V>>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleElementOfImplCorpusTypeVariant> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleElementOfImplCorpusTypeVariantVariant> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleU8ElementOfImplCorpusType> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(StatusOrData<tuple_1_4> as statusor::Destroy<()>: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> statusor::Destroy<()> for StatusOrData<variant_3<__traits_2<T, U>, V>> {
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<variant_3<__traits_2<T, U>, V>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> as statusor::Destroy<()>: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> statusor::Destroy<()>
    for StatusOrData<variant_2<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        StatusOrData::<variant_2<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>::destroy(self)
    }
}

rt::forward!(StatusOrData<u32> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(StatusOrData<u16> as statusor::Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<CopyableAny> as statusor::Destroy<()>: destroy(&self) = Self::destroy_copyable_any);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<InputFileComponents> as statusor::Destroy<()>: destroy(&self) = Self::destroy_input_file_components);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<ASTNode> as statusor::Destroy<()>: destroy(&self) = Self::destroy_ast_node);

impl<T: Copy, U: Copy> statusor::Destroy<U> for StatusOrData<list<T, allocator<T>>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T, U>,
{
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<list<T, allocator<T>>>::destroy_2::<U>(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<OptionalStringBasicString> as statusor::Destroy<()>: destroy(&self) = Self::destroy_string_optional);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<string> as statusor::Destroy<()>: destroy(&self) = Self::destroy_string_basic_string);

#[cfg(feature = "unittests")]
impl<T: Copy> statusor::Destroy<()> for StatusOrData<tuple_4<T, T, CopyableAny, CopyableAny>>
where
    TupleImplUsize_2<T, T, CopyableAny, CopyableAny>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<tuple_4<T, T, CopyableAny, CopyableAny>>::destroy_2(self) }
}

impl<T: Copy, U: Copy, V: Copy> statusor::Destroy<()> for StatusOrData<tuple_4<T, U, V, bool>>
where
    TupleImplUsize_2<T, U, V, bool>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<tuple_4<T, U, V, bool>>::destroy_2(self) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> statusor::Destroy<()> for StatusOrData<tuple<T, CopyableAny, CopyableAny>>
where
    __tuple_impl_3<T, CopyableAny, CopyableAny>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<tuple<T, CopyableAny, CopyableAny>>::destroy_2(self) }
}

rt::forward!(StatusOrData<TupleI32I32U8> as statusor::Destroy<()>: destroy(&self) = Self::destroy_2);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleU8ListTupleU8> as statusor::Destroy<()>: destroy(&self) = Self::destroy_2);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleElementOfImplCorpusTypeVariantList> as statusor::Destroy<()>: destroy(&self) = Self::destroy_2);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleCopyableAnyCopyableAny> as statusor::Destroy<()>: destroy(&self) = Self::destroy_copyable_any_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleCopyableAny> as statusor::Destroy<()>: destroy(&self) = Self::destroy_copyable_any_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleElementOfImplCorpusTypeCopyableAny> as statusor::Destroy<()>: destroy(&self) = Self::destroy_element_of_impl_corpus_type);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as statusor::Destroy<()>: destroy(&self) = Self::destroy_element_of_impl_corpus_type);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as statusor::Destroy<()>: destroy(&self) = Self::destroy_element_of_impl_corpus_type);

impl<T: Copy> statusor::Destroy<()> for StatusOrData<TupleList<list<T, allocator<T>>>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<TupleList<list<T, allocator<T>>>>::destroy_2(self) }
}

impl<T: Copy> statusor::Destroy<()> for StatusOrData<TupleListList<list<T, allocator<T>>>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<TupleListList<list<T, allocator<T>>>>::destroy_2(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<crate::test_::unittests::copies::lib::tuple::TupleVariant> as statusor::Destroy<()>: destroy(&self) = Self::destroy_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleU8ListU8> as statusor::Destroy<()>: destroy(&self) = Self::destroy_u8);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleStringBasicStringCopyableAny> as statusor::Destroy<()>: destroy(&self) = Self::destroy_string_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleStringBasicStringString> as statusor::Destroy<()>: destroy(&self) = Self::destroy_string_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleStringBasicStringI8> as statusor::Destroy<()>: destroy(&self) = Self::destroy_string_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleTuple<TupleCopyableAny>> as statusor::Destroy<()>: destroy(&self) = Self::destroy_copyable_any_tuple_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleU8Tuple> as statusor::Destroy<()>: destroy(&self) = Self::destroy_u8_list);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<TupleI32VectorI32> as statusor::Destroy<()>: destroy(&self) = Self::destroy_i32);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> statusor::Destroy<()> for StatusOrData<variant<T, __copy_constructor<T, U>>>
where
    VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
    __base<U>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { StatusOrData::<variant<T, __copy_constructor<T, U>>>::destroy_2(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<VariantElementOfImplCorpusType> as statusor::Destroy<()>: destroy(&self) = Self::destroy_element_of_impl_corpus_type_variant);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> as statusor::Destroy<()>: destroy(&self) = Self::destroy_2);
rt::forward!(StatusOrData<vector<i32, allocator<i32>>> as statusor::Destroy<()>: destroy(&self) = Self::destroy_2);
rt::forward!(StatusOrData<vector<u8, allocator<u8>>> as statusor::Destroy<()>: destroy(&self) = Self::destroy_2);
rt::forward!(StatusOrData<vector<u16, allocator<u16>>> as statusor::Destroy<()>: destroy(&self) = Self::destroy_2);
#[cfg(feature = "unittests")]
rt::forward!(StatusOrData<vector<string, allocator<string>>> as statusor::Destroy<()>: destroy(&self) = Self::destroy_string_vector);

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
pub type StatusOrDataDummyI8 = StatusOrDataDummy<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyElementOfImplCorpusTypeVariantI32 =
    StatusOrDataDummy<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyElementOfImplCorpusTypeVariantU32 =
    StatusOrDataDummy<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type StatusOrDataDummyFlag = StatusOrDataDummy<variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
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
pub type OperatorBaseI8 = OperatorBase<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseElementOfImplCorpusTypeVariantI32 =
    OperatorBase<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseElementOfImplCorpusTypeVariantU32 =
    OperatorBase<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OperatorBaseFlag = OperatorBase<variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

impl<T: Copy> OperatorBase<T> {
    #[inline]
    pub unsafe fn self_mut<U: Copy>(&self) -> Ptr<StatusOr<T, U>> { self.p().cast() }

    #[inline]
    pub unsafe fn deref_mut(&self) -> Ptr<T> {
        self.self_mut::<StatusOrData<T>>().ensure_ok();
        self.self_mut::<StatusOrData<T>>().data.p()
    }

    #[inline]
    pub unsafe fn deref_move_2(&self) -> Ptr<T> {
        self.self_mut::<StatusOrData_2<T>>().ensure_ok();
        self.self_mut::<StatusOrData_2<T>>().data()
    }

    #[inline]
    pub unsafe fn deref_move(&self) -> Ptr<T> {
        self.self_mut::<StatusOrData<T>>().ensure_ok();
        self.self_mut::<StatusOrData<T>>().data.p()
    }

    #[inline]
    pub unsafe fn value_2(&self) -> Ptr<T> {
        if !self.self_mut::<StatusOrData_2<T>>().ok() {
            throw_bad_status_or_access(Ptr::to(
                &mut rt::scoped(Status::new_move(self.self_mut::<StatusOrData_2<T>>().status.p())).0,
            ));
        }
        self.self_mut::<StatusOrData_2<T>>().data()
    }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<T> {
        if !self.self_mut::<StatusOrData<T>>().ok() {
            throw_bad_status_or_access(Ptr::to(
                &mut rt::scoped(Status::new_move(self.self_mut::<StatusOrData<T>>().status.p())).0,
            ));
        }
        self.self_mut::<StatusOrData<T>>().data.p()
    }
}

rt::forward!(OperatorBase<bool> as Deref_3<bool>: deref(&self) -> Ptr<bool> = Self::deref_move_2);
rt::forward!(OperatorBase<i8> as Deref_3<i8>: deref(&self) -> Ptr<i8> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleI8> as Deref_3<TupleI8>: deref(&self) -> Ptr<TupleI8> = Self::deref_move_2);
rt::forward!(OperatorBase<u8> as Deref_3<u8>: deref(&self) -> Ptr<u8> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<CopyableAny> as Deref_3<CopyableAny>: deref(&self) -> Ptr<CopyableAny> = Self::deref_move);
rt::forward!(OperatorBase<usize> as Deref_3<ElementOfImplCorpusType>: deref(&self) -> Ptr<ElementOfImplCorpusType> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<ASTNode> as Deref_3<ASTNode>: deref(&self) -> Ptr<ASTNode> = Self::deref_move);
rt::forward!(OperatorBase<i32> as Deref_3<i32>: deref(&self) -> Ptr<i32> = Self::deref_move);
rt::forward!(OperatorBase<array<u8, 16>> as Deref_3<array<u8, 16>>: deref(&self) -> Ptr<array<u8, 16>> = Self::deref_move);

impl<T: Copy> Deref_3<list<T, allocator<T>>> for OperatorBase<list<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<list<T, allocator<T>>> { OperatorBase::<list<T, allocator<T>>>::deref_move(self) }
}

rt::forward!(OperatorBase<OptionalStringBasicString> as Deref_3<OptionalStringBasicString>: deref(&self) -> Ptr<OptionalStringBasicString> = Self::deref_move);
rt::forward!(OperatorBase<string> as Deref_3<string>: deref(&self) -> Ptr<string> = Self::deref_move);

impl<T: Copy, U: Copy> Deref_3<tuple_4<T, T, T, U>> for OperatorBase<tuple_4<T, T, T, U>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<tuple_4<T, T, T, U>> { OperatorBase::<tuple_4<T, T, T, U>>::deref_move(self) }
}

impl<T: Copy, U: Copy, V: Copy> Deref_3<tuple<T, U, V>> for OperatorBase<tuple<T, U, V>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<tuple<T, U, V>> { OperatorBase::<tuple<T, U, V>>::deref_move(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleCopyableAnyCopyableAny> as Deref_3<TupleCopyableAnyCopyableAny>: deref(&self) -> Ptr<TupleCopyableAnyCopyableAny> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleCopyableAny> as Deref_3<TupleCopyableAny>: deref(&self) -> Ptr<TupleCopyableAny> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleElementOfImplCorpusTypeU8> as Deref_3<TupleElementOfImplCorpusTypeU8>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeU8> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleU8ListU8> as Deref_3<TupleU8ListU8>: deref(&self) -> Ptr<TupleU8ListU8> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleI8Variant> as Deref_3<TupleI8Variant>: deref(&self) -> Ptr<TupleI8Variant> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleElementOfImplCorpusTypeVariant> as Deref_3<TupleElementOfImplCorpusTypeVariant>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeVariant> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleElementOfImplCorpusTypeVariantVariant> as Deref_3<TupleElementOfImplCorpusTypeVariantVariant>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeVariantVariant> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<TupleU8ElementOfImplCorpusType> as Deref_3<TupleU8ElementOfImplCorpusType>: deref(&self) -> Ptr<TupleU8ElementOfImplCorpusType> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBaseElementOfImplCorpusTypeVariantI32 as Deref_3<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>: deref(&self) -> Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<VariantVariant> as Deref_3<VariantVariant>: deref(&self) -> Ptr<VariantVariant> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OperatorBase<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> as Deref_3<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>: deref(&self) -> Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> = Self::deref_move);

impl<T: Copy> Deref_3<vector<T, allocator<T>>> for OperatorBase<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<vector<T, allocator<T>>> { OperatorBase::<vector<T, allocator<T>>>::deref_move(self) }
}

rt::forward!(OperatorBase<u16> as Deref_3<u16>: deref(&self) -> Ptr<u16> = Self::deref_move);
