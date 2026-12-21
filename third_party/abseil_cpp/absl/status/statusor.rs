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
// -----------------------------------------------------------------------------
// File: statusor.h
// -----------------------------------------------------------------------------
//
// An `absl::StatusOr<T>` represents a union of an `absl::Status` object
// and an object of type `T`. The `absl::StatusOr<T>` will either contain an
// object of type `T` (indicating a successful operation), or an error (of type
// `absl::Status`) explaining why such a value is not present.
//
// In general, check the success of an operation returning an
// `absl::StatusOr<T>` like you would an `absl::Status` by using the `ok()`
// member function.
//
// Example:
//
//   StatusOr<Foo> result = Calculation();
//   if (result.ok()) {
//     result->DoSomethingCool();
//   } else {
//     LOG(ERROR) << result.status();
//   }
//
// From third_party/abseil-cpp/absl/status/statusor.cc, third_party/abseil-cpp/absl/status/statusor.h

use crate::imports::{dispose_36, internal_log_function, str_cat};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::base::call_once::{call_once_once_flag, once_flag};
use crate::lib::absl::base::log_severity::log_severity;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::exception::exception;
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    ConstructMoveUsize, NewMoveUsize, TupleImplUsize_2, TupleList, TupleListList, __tuple_impl_3, tuple, tuple_4,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{Helper, StatusOrData, StatusOrData_2};
use crate::third_party::abseil_cpp::absl::status::status::{Status, internal_error, ok_status, status_to_string_mode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::Ok;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleU8ListU8,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{VariantElementOfImplCorpusType, VariantVariant};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant, TupleI32VectorI32,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString, TupleU8Tuple,
    TupleVariant,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::ConstructWithValue;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::TupleTuple;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    DestroyClosure, GenericConstructClosure, New, UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32,
    UnionFlag, UnionI8, VisitAlt, VisitAltAt, VisitationBase, __copy_constructor, __dtor, __move_constructor,
    __traits_2, variant, variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_flags::Flag;

/// BadStatusOrAccess
///
/// This class defines the type of object to throw (if exceptions are enabled),
/// when accessing the value of an `absl::StatusOr<T>` object that does not
/// contain a value. This behavior is analogous to that of
/// `std::bad_optional_access` in the case of accessing an invalid
/// `std::optional` value.
///
/// Example:
///
/// try {
///   absl::StatusOr<int> v = FetchInt();
///   DoWork(v.value());  // Accessing value() when not "OK" may throw
/// } catch (absl::BadStatusOrAccess& ex) {
///   LOG(ERROR) << ex.status();
/// }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BadStatusOrAccess {
    pub base: exception,
    pub status: Status,
    pub init_what: once_flag,
    pub what: string,
}

rt::derives!(BadStatusOrAccess, base: exception);

impl BadStatusOrAccess {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BAD_STATUS_OR_ACCESS_VTABLE));
        self.what.destroy();
        self.status.destroy();
        dispose_36(self.p().raw() as *mut exception);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BadStatusOrAccessVtable {
    pub destroy: unsafe extern "C" fn(*mut BadStatusOrAccess),
    pub delete: unsafe extern "C" fn(*mut BadStatusOrAccess),
    pub what: unsafe extern "C" fn(*const BadStatusOrAccess) -> *const i8,
}

unsafe extern "C" fn bad_status_or_access_vtable_destroy(p0: *mut BadStatusOrAccess) { (*p0).destroy() }
unsafe extern "C" fn bad_status_or_access_vtable_delete(p0: *mut BadStatusOrAccess) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn bad_status_or_access_vtable_what(p0: *const BadStatusOrAccess) -> *const i8 { (*p0).what().raw() }
pub static BAD_STATUS_OR_ACCESS_VTABLE: rt::Const<(rt::VTable<BadStatusOrAccessVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BadStatusOrAccessVtable {
            destroy: bad_status_or_access_vtable_destroy,
            delete: bad_status_or_access_vtable_delete,
            what: bad_status_or_access_vtable_what,
        },
    },));

pub trait Destroy<T>: Sized {
    unsafe fn destroy(&self);
}

/// absl::StatusOr<T>
///
/// The `absl::StatusOr<T>` class template is a union of an `absl::Status` object
/// and an object of type `T`. The `absl::StatusOr<T>` models an object that is
/// either a usable object, or an error (of type `absl::Status`) explaining why
/// such an object is not present. An `absl::StatusOr<T>` is typically the return
/// value of a function which may fail.
///
/// An `absl::StatusOr<T>` can never hold an "OK" status (an
/// `absl::StatusCode::OK` value); instead, the presence of an object of type
/// `T` indicates success. Instead of checking for a `kOk` value, use the
/// `absl::StatusOr<T>::ok()` member function. (It is for this reason, and code
/// readability, that using the `ok()` function is preferred for `absl::Status`
/// as well.)
///
/// Example:
///
///   StatusOr<Foo> result = DoBigCalculationThatCouldFail();
///   if (result.ok()) {
///     result->DoSomethingCool();
///   } else {
///     LOG(ERROR) << result.status();
///   }
///
/// Accessing the object held by an `absl::StatusOr<T>` should be performed via
/// `operator*` or `operator->`, after a call to `ok()` confirms that the
/// `absl::StatusOr<T>` holds an object of type `T`:
///
/// Example:
///
///   absl::StatusOr<int> i = get_count();
///   if (i.ok()) {
///     updated_total += *i;
///   }
///
/// NOTE: using `absl::StatusOr<T>::value()` when no valid value is present will
/// throw an exception if exceptions are enabled or terminate the process when
/// exceptions are not enabled.
///
/// Example:
///
///   StatusOr<Foo> result = DoBigCalculationThatCouldFail();
///   const Foo& foo = result.value();    // Crash/exception if no value present
///   foo.DoSomethingCool();
///
/// A `absl::StatusOr<T*>` can be constructed from a null pointer like any other
/// pointer value, and the result will be that `ok()` returns `true` and
/// `value()` returns `nullptr`. Checking the value of pointer in an
/// `absl::StatusOr<T*>` generally requires a bit more care, to ensure both that
/// a value is present and that value is not null:
///
///  StatusOr<std::unique_ptr<Foo>> result = FooFactory::MakeNewFoo(arg);
///  if (!result.ok()) {
///    LOG(ERROR) << result.status();
///  } else if (*result == nullptr) {
///    LOG(ERROR) << "Unexpected null pointer";
///  } else {
///    (*result)->DoSomethingCool();
///  }
///
/// Example factory implementation returning StatusOr<T>:
///
///  StatusOr<Foo> FooFactory::MakeFoo(int arg) {
///    if (arg <= 0) {
///      return absl::Status(absl::StatusCode::INVALID_ARGUMENT,
///                          "Arg must be positive");
///    }
///    return Foo(arg);
///  }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr<T, U = StatusOrData<T>> {
    pub base: U,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy, U: Copy] StatusOr<T, U>, base: U);

impl<T: Copy> StatusOr<T> {
    #[inline]
    pub unsafe fn destroy<U: Copy>(&self)
    where
        StatusOrData<T>: Destroy<U>,
    {
        <StatusOrData<T> as Destroy<U>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct<U: Copy>(&self, other: Ptr<StatusOr<U>>)
    where
        StatusOrData<T>: Construct<U>,
    {
        <StatusOrData<T> as Construct<U>>::construct(self, other.cast());
    }

    /// Constructs a new `absl::StatusOr<T>` with a non-ok status. After calling
    /// this constructor, `this->ok()` will be `false` and calls to `value()` will
    /// crash, or produce an exception if exceptions are enabled.
    ///
    /// The constructor also takes any type `U` that is convertible to
    /// `absl::Status`. This constructor is explicit if an only if `U` is not of
    /// type `absl::Status` and the conversion from `U` to `Status` is explicit.
    ///
    /// REQUIRES: !Status(std::forward<U>(v)).ok(). This requirement is DCHECKed.
    /// In optimized builds, passing absl::ok_status() here will have the effect
    /// of passing absl::StatusCode::INTERNAL as a fallback.
    #[inline]
    pub unsafe fn construct_from_status(&self, v: Ptr<Status>) {
        StatusOrData::<T>::construct_from_status_status(self, v);
    }

    #[inline]
    pub unsafe fn construct_from_status_const(&self, v: Ptr<Status>) {
        StatusOrData::<T>::construct_from_status(self, v);
    }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(U)` (direct-initialization) constructor. This constructor is only valid
    /// if `T` can be constructed from a `U`. Can accept move or copy constructors.
    ///
    /// This constructor is explicit if `U` is not convertible to `T`. To avoid
    /// ambiguity, this constructor is disabled if `U` is a `StatusOr<J>`, where
    /// `J` is convertible to `T`.
    #[inline]
    pub unsafe fn construct_from_value_2(&self, u: Ptr<T>)
    where
        Self: ConstructInPlaceT<T>,
    {
        <Self as ConstructInPlaceT<T>>::construct(self, IN_PLACE, u);
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, u: Ptr<T>)
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        self.construct_in_place_t_2::<Ptr<T>>(IN_PLACE, u);
    }

    #[inline]
    pub unsafe fn construct_from_value_4(&self, u: Ptr<T>) { self.construct_in_place_t_move(IN_PLACE, u); }

    /// StatusOr<T>::ok()
    ///
    /// Returns whether or not this `absl::StatusOr<T>` holds a `T` value. This
    /// member function is analogous to `absl::Status::ok()` and should be used
    /// similarly to check the status of return values.
    ///
    /// Example:
    ///
    /// StatusOr<Foo> result = DoBigCalculationThatCouldFail();
    /// if (result.ok()) {
    ///    // Handle result
    /// else {
    ///    // Handle error
    /// }
    #[inline]
    pub unsafe fn ok(&self) -> bool { self.status.ok() }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(args...)` constructor.
    pub unsafe fn construct_in_place_t(&self, p1: in_place_t, args: T) {
        StatusOrData::<T>::construct_in_place_t(self, IN_PLACE, args);
    }

    pub unsafe fn construct_in_place_t_2<U: Copy>(&self, p1: in_place_t, args: U)
    where
        T: NewWithZone<U, false, (), (), (), false>,
    {
        StatusOrData::<T>::construct_in_place_t_2::<U>(self, IN_PLACE, args);
    }

    pub unsafe fn construct_in_place_t_move(&self, p1: in_place_t, args: Ptr<T>) {
        StatusOrData::<T>::construct_in_place_t_move(self, IN_PLACE, args);
    }

    pub unsafe fn status(&self) -> Ptr<Status> { self.status.p() }

    pub unsafe fn status_move(&self, ret: Ptr<Status>) {
        if self.ok() {
            ok_status(ret);
        } else {
            *ret.m() = Status::new_move(self.status.p());
        }
    }
}

impl<T: Copy> StatusOr<T, StatusOrData_2<T>> {
    #[inline]
    pub unsafe fn destroy(&self) { StatusOrData_2::<T>::destroy(self); }

    #[inline]
    pub unsafe fn construct_from_status(&self, v: Ptr<Status>) { StatusOrData_2::<T>::construct(self, v); }

    #[inline]
    pub unsafe fn ok(&self) -> bool { self.status.ok() }

    pub unsafe fn construct_in_place_t(&self, p1: in_place_t, args: T) {
        StatusOrData_2::<T>::construct_in_place_t(self, IN_PLACE, args);
    }

    pub unsafe fn status_move(&self, ret: Ptr<Status>) {
        if self.ok() {
            ok_status(ret);
        } else {
            *ret.m() = Status::new_move(self.status.p());
        }
    }
}

#[cfg(feature = "unittests")]
pub type StatusOrCopyableAnyTuple = StatusOr<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeTupleCopyableAny =
    StatusOr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

pub type StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    StatusOr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type StatusOrCopyableAnyList = StatusOr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type StatusOrI32 = StatusOr<TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrString =
    StatusOr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeTupleVariant =
    StatusOr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrTuple = StatusOr<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type StatusOrVariant = StatusOr<TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type StatusOrI8 = StatusOr<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeVariantI32 =
    StatusOr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeVariantU32 =
    StatusOr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type StatusOrFlag = StatusOr<variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

impl<T: Copy, U: Copy> StatusOr<T, U> {
    #[inline]
    pub unsafe fn construct_from_value_3(&self, u: T)
    where
        Self: ConstructInPlaceTDuration<T, T>,
    {
        <Self as ConstructInPlaceTDuration<T, T>>::construct(self, IN_PLACE, u);
    }
}

pub trait Construct<U>: Sized {
    unsafe fn construct(&self, other: Ptr<StatusOrData<U>>);
}

#[cfg(feature = "unittests")]
impl<T: Copy> ConstructWithValue for StatusOr<T, StatusOrData_2<T>> {
    #[inline(always)]
    unsafe fn construct(&self, v: Ptr<Status>) { StatusOr::<T, StatusOrData_2<T>>::construct_from_status(self, v) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ConstructWithValue for StatusOr<T> {
    #[inline(always)]
    unsafe fn construct(&self, v: Ptr<Status>) { <StatusOr<T>>::construct_from_status_const(self, v) }
}

pub trait ConstructInPlaceTDuration<T, Args0>: Sized {
    unsafe fn construct(&self, p1: in_place_t, args: T);
}

pub trait ConstructInPlaceT<T>: Sized {
    unsafe fn construct(&self, p1: in_place_t, args: Ptr<T>);
}

impl<T: Copy> Ok for StatusOr<T> {
    #[inline(always)]
    unsafe fn ok(&self) -> bool { <StatusOr<T>>::ok(self) }
}

impl<T: Copy> Ok for StatusOr<T, StatusOrData_2<T>> {
    #[inline(always)]
    unsafe fn ok(&self) -> bool { StatusOr::<T, StatusOrData_2<T>>::ok(self) }
}

impl<T: Copy> StatusOr<list<T, allocator<T>>> {
    pub unsafe fn construct_in_place_t_list(&self, p1: in_place_t, args: Ptr<list<T, allocator<T>>>) {
        StatusOrData::<list<T, allocator<T>>>::construct_in_place_t_list(self, IN_PLACE, args);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> StatusOr<tuple_4<T, U, V, W>> {
    pub unsafe fn construct_in_place_t_tuple(&self, p1: in_place_t, args: Ptr<tuple_4<T, U, V, W>>)
    where
        TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
    {
        StatusOrData::<tuple_4<T, U, V, W>>::construct_in_place_t_tuple(self, IN_PLACE, args);
    }
}

impl<T: Copy, U: Copy, V: Copy> StatusOr<tuple<T, U, V>> {
    pub unsafe fn construct_in_place_t_tuple(&self, p1: in_place_t, args: Ptr<tuple<T, U, V>>)
    where
        __tuple_impl_3<T, U, V>: ConstructMoveUsize,
    {
        StatusOrData::<tuple<T, U, V>>::construct_in_place_t_tuple(self, IN_PLACE, args);
    }
}

impl<T: Copy> StatusOr<TupleList<list<T, allocator<T>>>> {
    pub unsafe fn construct_in_place_t_list_tuple(&self, p1: in_place_t, args: Ptr<TupleList<list<T, allocator<T>>>>) {
        StatusOrData::<TupleList<list<T, allocator<T>>>>::construct_in_place_t_list_tuple(self, IN_PLACE, args);
    }
}

impl<T: Copy> StatusOr<TupleListList<list<T, allocator<T>>>> {
    pub unsafe fn construct_in_place_t_list_tuple(
        &self,
        p1: in_place_t,
        args: Ptr<TupleListList<list<T, allocator<T>>>>,
    ) {
        StatusOrData::<TupleListList<list<T, allocator<T>>>>::construct_in_place_t_list_tuple(self, IN_PLACE, args);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> StatusOr<variant<T, __copy_constructor<T, U>>> {
    #[cfg(feature = "unittests")]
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
        StatusOrData::<variant<T, __copy_constructor<T, U>>>::construct_in_place_t_variant(self, IN_PLACE, args);
    }
}

impl<T: Copy, U: Copy> ConstructInPlaceTDuration<T, U> for StatusOr<T> {
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, args: T) { <StatusOr<T>>::construct_in_place_t(self, p1, args) }
}

impl<T: Copy> ConstructInPlaceTDuration<T, T> for StatusOr<T, StatusOrData_2<T>> {
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, args: T) {
        StatusOr::<T, StatusOrData_2<T>>::construct_in_place_t(self, p1, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOr<Configuration> as ConstructInPlaceT<Configuration>: construct(&self, p1: in_place_t, args: Ptr<Configuration>) = Self::construct_in_place_t_configuration);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<ASTNode> as ConstructInPlaceT<ASTNode>: construct(&self, p1: in_place_t, args: Ptr<ASTNode>) = Self::construct_in_place_t_ast_node);

impl<T: Copy> ConstructInPlaceT<list<T, allocator<T>>> for StatusOr<list<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, args: Ptr<list<T, allocator<T>>>) {
        <StatusOr<list<T, allocator<T>>>>::construct_in_place_t_list(self, p1, args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ConstructInPlaceT<tuple_4<T, U, V, W>> for StatusOr<tuple_4<T, U, V, W>>
where
    TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, args: Ptr<tuple_4<T, U, V, W>>) {
        <StatusOr<tuple_4<T, U, V, W>>>::construct_in_place_t_tuple(self, p1, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleCopyableAnyCopyableAny> as ConstructInPlaceT<TupleCopyableAnyCopyableAny>: construct(&self, p1: in_place_t, args: Ptr<TupleCopyableAnyCopyableAny>) = Self::construct_in_place_t_copyable_any_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleCopyableAny> as ConstructInPlaceT<TupleCopyableAny>: construct(&self, p1: in_place_t, args: Ptr<TupleCopyableAny>) = Self::construct_in_place_t_copyable_any_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleElementOfImplCorpusTypeCopyableAny> as ConstructInPlaceT<TupleElementOfImplCorpusTypeCopyableAny>: construct(&self, p1: in_place_t, args: Ptr<TupleElementOfImplCorpusTypeCopyableAny>) = Self::construct_in_place_t_element_of_impl_corpus_type);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as ConstructInPlaceT<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>: construct(&self, p1: in_place_t, args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>) = Self::construct_in_place_t_element_of_impl_corpus_type);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as ConstructInPlaceT<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>: construct(&self, p1: in_place_t, args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>) = Self::construct_in_place_t_element_of_impl_corpus_type);

impl<T: Copy, U: Copy, V: Copy> ConstructInPlaceT<tuple<T, U, V>> for StatusOr<tuple<T, U, V>>
where
    __tuple_impl_3<T, U, V>: ConstructMoveUsize,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, args: Ptr<tuple<T, U, V>>) {
        <StatusOr<tuple<T, U, V>>>::construct_in_place_t_tuple(self, p1, args)
    }
}

impl<T: Copy> ConstructInPlaceT<TupleList<list<T, allocator<T>>>> for StatusOr<TupleList<list<T, allocator<T>>>> {
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, args: Ptr<TupleList<list<T, allocator<T>>>>) {
        <StatusOr<TupleList<list<T, allocator<T>>>>>::construct_in_place_t_list_tuple(self, p1, args)
    }
}

impl<T: Copy> ConstructInPlaceT<TupleListList<list<T, allocator<T>>>>
    for StatusOr<TupleListList<list<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, args: Ptr<TupleListList<list<T, allocator<T>>>>) {
        <StatusOr<TupleListList<list<T, allocator<T>>>>>::construct_in_place_t_list_tuple(self, p1, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleVariant> as ConstructInPlaceT<TupleVariant>: construct(&self, p1: in_place_t, args: Ptr<TupleVariant>) = Self::construct_in_place_t_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleU8ListU8> as ConstructInPlaceT<TupleU8ListU8>: construct(&self, p1: in_place_t, args: Ptr<TupleU8ListU8>) = Self::construct_in_place_t_u8);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleStringBasicStringCopyableAny> as ConstructInPlaceT<TupleStringBasicStringCopyableAny>: construct(&self, p1: in_place_t, args: Ptr<TupleStringBasicStringCopyableAny>) = Self::construct_in_place_t_string);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleStringBasicStringString> as ConstructInPlaceT<TupleStringBasicStringString>: construct(&self, p1: in_place_t, args: Ptr<TupleStringBasicStringString>) = Self::construct_in_place_t_string);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleStringBasicStringI8> as ConstructInPlaceT<TupleStringBasicStringI8>: construct(&self, p1: in_place_t, args: Ptr<TupleStringBasicStringI8>) = Self::construct_in_place_t_string);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleTuple<TupleCopyableAny>> as ConstructInPlaceT<TupleTuple<TupleCopyableAny>>: construct(&self, p1: in_place_t, args: Ptr<TupleTuple<TupleCopyableAny>>) = Self::construct_in_place_t_copyable_any_tuple_tuple);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleU8Tuple> as ConstructInPlaceT<TupleU8Tuple>: construct(&self, p1: in_place_t, args: Ptr<TupleU8Tuple>) = Self::construct_in_place_t_u8_list);
#[cfg(feature = "unittests")]
rt::forward!(StatusOr<TupleI32VectorI32> as ConstructInPlaceT<TupleI32VectorI32>: construct(&self, p1: in_place_t, args: Ptr<TupleI32VectorI32>) = Self::construct_in_place_t_i32);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ConstructInPlaceT<variant<T, __copy_constructor<T, U>>>
    for StatusOr<variant<T, __copy_constructor<T, U>>>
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
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, args: Ptr<variant<T, __copy_constructor<T, U>>>) {
        <StatusOr<variant<T, __copy_constructor<T, U>>>>::construct_in_place_t_variant(self, p1, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StatusOr<VariantElementOfImplCorpusType> as ConstructInPlaceT<VariantElementOfImplCorpusType>: construct(&self, p1: in_place_t, args: Ptr<VariantElementOfImplCorpusType>) = Self::construct_in_place_t_element_of_impl_corpus_type_variant);

impl<T: Copy> aggregate_of_impl::Status for StatusOr<T> {
    #[inline(always)]
    unsafe fn status(&self, ret: Ptr<Status>) { <StatusOr<T>>::status_move(self, ret) }
}

impl<T: Copy> aggregate_of_impl::Status for StatusOr<T, StatusOrData_2<T>> {
    #[inline(always)]
    unsafe fn status(&self, ret: Ptr<Status>) { StatusOr::<T, StatusOrData_2<T>>::status_move(self, ret) }
}

impl BadStatusOrAccess {
    pub unsafe fn construct(&self, status: Ptr<Status>) {
        *self.p().cast::<exception>().m() = exception::new();
        self.m().vptr = Ptr::new(rt::table!(BAD_STATUS_OR_ACCESS_VTABLE));
        self.m().status = Status::new_move(status);
        self.m().init_what = once_flag::new();
        self.m().what = string::new();
    }

    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<exception>().m() = exception::new();
        self.m().vptr = Ptr::new(rt::table!(BAD_STATUS_OR_ACCESS_VTABLE));
        self.m().status = Status::new_copy(other.status.p());
        self.m().init_what = once_flag::new();
        self.m().what = string::new();
    }

    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Ensure assignment is correct regardless of whether this->init_what() has
        // already been called.
        other.init_what();
        self.status.assign(other.status.p());
        self.what.assign_str_str_2(other.what.p());
        self.p()
    }

    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Ensure assignment is correct regardless of whether this->init_what() has
        // already been called.
        other.init_what();
        self.status.assign_move(other.status.p());
        self.what.assign_move(other.what.p());
        self.p()
    }

    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<exception>().m() = exception::new();
        self.m().vptr = Ptr::new(rt::table!(BAD_STATUS_OR_ACCESS_VTABLE));
        self.m().status = Status::new_move(other.status.p());
        self.m().init_what = once_flag::new();
        self.m().what = string::new();
    }

    /// BadStatusOrAccess::what()
    ///
    /// Returns the associated explanatory string of the `absl::StatusOr<T>`
    /// object's error code. This function contains information about the failing
    /// status, but its exact formatting may change and should not be depended on.
    ///
    /// The pointer of this string is guaranteed to be valid until any non-const
    /// function is invoked on the exception object.
    pub unsafe fn what(&self) -> Ptr<i8> {
        self.init_what();
        self.what.c_str()
    }

    /// BadStatusOrAccess::status()
    ///
    /// Returns the associated `absl::Status` of the `absl::StatusOr<T>` object's
    /// error.
    pub unsafe fn status(&self) -> Ptr<Status> { self.status.p() }

    pub unsafe fn init_what(&self) {
        call_once_once_flag(self.init_what.p(), move || {
            let mut t = AlphaNum::new(c"Bad StatusOr access: ".p());
            rt::object!(string, t_2 = self.status.to_string(status_to_string_mode::DEFAULT));
            let mut t_3 = AlphaNum::from_string(t_2);
            rt::temp!(t_4, string);
            str_cat(t_4.p().raw(), t.p().raw(), t_3.p().raw());
            self.what.assign_move(t_4.live());
        });
    }
}

impl Helper {
    /// Move type-agnostic error handling to the .cc.
    pub unsafe fn handle_invalid_status_ctor_arg(status: Ptr<Status>) {
        let mut message = c"An OK status is not a valid constructor argument to StatusOr<T>".p();
        let absl_raw_log_internal_filename = c"../../third_party/abseil-cpp/absl/status/statusor.cc".p();
        internal_log_function.p().call_str(
            Ptr::to(&mut log_severity::ERROR),
            absl_raw_log_internal_filename.p(),
            Ptr::to(&mut 77),
            message.p(),
        );
        // In optimized builds, we will fall back to internal_error.
        rt::object!(
            Status,
            t = internal_error(
                string_view::from_value(message),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    82,
                    c"../../third_party/abseil-cpp/absl/status/statusor.cc".p()
                )
            )
        );
        status.assign_move(t);
    }

    pub unsafe fn crash(status: Ptr<Status>) -> ! {
        let absl_raw_log_internal_filename = c"../../third_party/abseil-cpp/absl/status/statusor.cc".p();
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, string);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_4, string);
            internal_log_function.p().call(
                Ptr::to(&mut log_severity::FATAL),
                absl_raw_log_internal_filename.p(),
                Ptr::to(&mut 89),
                {
                    t = AlphaNum::new(c"Attempting to fetch value instead of handling error ".p());
                    status.to_string(t_2.p(), status_to_string_mode::DEFAULT);
                    t_3 = AlphaNum::from_string(t_2.live());
                    str_cat(t_4.p().raw(), t.p().raw(), t_3.p().raw());
                    t_4.live()
                },
            );
        }
        rt::trap();
    }
}

pub unsafe fn throw_bad_status_or_access(status: Ptr<Status>) -> ! {
    let absl_raw_log_internal_filename = c"../../third_party/abseil-cpp/absl/status/statusor.cc".p();
    {
        let mut t = rt::room!(AlphaNum);
        rt::temp!(t_2, string);
        let mut t_3 = rt::room!(AlphaNum);
        rt::temp!(t_4, string);
        internal_log_function.p().call(
            Ptr::to(&mut log_severity::FATAL),
            absl_raw_log_internal_filename.p(),
            Ptr::to(&mut 99),
            {
                t = AlphaNum::new(c"Attempting to fetch value instead of handling error ".p());
                status.to_string(t_2.p(), status_to_string_mode::DEFAULT);
                t_3 = AlphaNum::from_string(t_2.live());
                str_cat(t_4.p().raw(), t.p().raw(), t_3.p().raw());
                t_4.live()
            },
        );
    }
    rt::trap();
}
