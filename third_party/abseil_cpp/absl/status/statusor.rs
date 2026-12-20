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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::imports::{destroy_37, internal_log_function, str_cat};
use crate::lib::absl::base::call_once::{call_once, once_flag};
use crate::lib::absl::base::internal::atomic_hook::AtomicHook_3;
use crate::lib::absl::base::log_severity::log_severity;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::array::array;
use crate::lib::exception::exception;
use crate::lib::list::{ListI32Allocator, list};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple, tuple_2};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::lib::vector::VectorI32Allocator;
use crate::third_party::abseil_cpp::absl::status::status;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    Construct_3, Destroy, Helper, StatusOrData, StatusOrData_2,
};
use crate::third_party::abseil_cpp::absl::status::status::{internal_error, ok_status, status_to_string_mode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::lib::list::{ListElementOfImplCorpusTypeTupleVariantTupleAllocator, ListVariant};
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantTupleListTupleVariantTupleListTuple;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::VariantElementOfImplCorpusTypeTupleTuple;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOrList;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;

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
    pub status: status::Status,
    pub init_what: once_flag,
    pub what: basic_string<i8>,
}

impl BadStatusOrAccess {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const BAD_STATUS_OR_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).what);
        status::Status::destroy(&raw mut (*this).status);
        destroy_37(this as *mut exception);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BadStatusOrAccessVtable {
    pub destroy: unsafe extern "C" fn(*mut BadStatusOrAccess),
    pub delete: unsafe extern "C" fn(*mut BadStatusOrAccess),
    pub what: unsafe extern "C" fn(*const BadStatusOrAccess) -> *const i8,
}

unsafe extern "C" fn bad_status_or_access_vtable_destroy(p0: *mut BadStatusOrAccess) { BadStatusOrAccess::destroy(p0) }
unsafe extern "C" fn bad_status_or_access_vtable_delete(p0: *mut BadStatusOrAccess) {
    BadStatusOrAccess::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn bad_status_or_access_vtable_what(p0: *const BadStatusOrAccess) -> *const i8 {
    BadStatusOrAccess::what(p0)
}
pub static BAD_STATUS_OR_ACCESS_VTABLE: rt::Const<(rt::VTable<BadStatusOrAccessVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BadStatusOrAccessVtable {
            destroy: bad_status_or_access_vtable_destroy,
            delete: bad_status_or_access_vtable_delete,
            what: bad_status_or_access_vtable_what,
        },
    },));

/// absl::StatusOr<T>
///
/// The `absl::StatusOr<T>` class template is a union of an `absl::Status` object
/// and an object of type `T`. The `absl::StatusOr<T>` models an object that is
/// either a usable object, or an error (of type `absl::Status`) explaining why
/// such an object is not present. An `absl::StatusOr<T>` is typically the return
/// value of a function which may fail.
///
/// An `absl::StatusOr<T>` can never hold an "OK" status (an
/// `absl::StatusCode::Ok` value); instead, the presence of an object of type
/// `T` indicates success. Instead of checking for a `Ok` value, use the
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
///      return absl::Status(absl::StatusCode::InvalidArgument,
///                          "Arg must be positive");
///    }
///    return Foo(arg);
///  }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr<T, U = StatusOrData<T>> {
    pub base: U,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> StatusOr<T> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) { StatusOrData::<T>::destroy_2(this as *mut StatusOrData<T>); }

    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self, other: *mut StatusOr<U>)
    where
        StatusOrData<T>: Construct_3<U>,
    {
        <StatusOrData<T> as Construct_3<U>>::construct(this as *mut StatusOrData<T>, other as *mut StatusOrData<U>);
    }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(U)` (direct-initialization) constructor. This constructor is only valid
    /// if `T` can be constructed from a `U`. Can accept move or copy constructors.
    ///
    /// This constructor is explicit if `U` is not convertible to `T`. To avoid
    /// ambiguity, this constructor is disabled if `U` is a `StatusOr<J>`, where
    /// `J` is convertible to `T`.
    #[inline]
    pub unsafe fn construct_from_u_2(this: *mut Self, u: T) { Self::construct_in_place_t_3(this, IN_PLACE, u); }

    #[inline]
    pub unsafe fn construct_from_u(this: *mut Self, u: *mut T)
    where
        T: New<*mut T, false, (), (), (), false>,
    {
        Self::construct_in_place_t::<*mut T>(this, IN_PLACE, u);
    }

    #[inline]
    pub unsafe fn construct_from_u_move(this: *mut Self, u: *mut T) {
        Self::construct_in_place_t_move(this, IN_PLACE, u);
    }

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
    pub unsafe fn ok(this: *const Self) -> bool { status::Status::ok(&raw const (*this).base.status) }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(args...)` constructor.
    pub unsafe fn construct_in_place_t_3(this: *mut Self, p1: in_place_t, args: T) {
        StatusOrData::<T>::construct_in_place_t_2(this as *mut StatusOrData<T>, IN_PLACE, args);
    }

    pub unsafe fn construct_in_place_t<U: Copy>(this: *mut Self, p1: in_place_t, args: U)
    where
        T: New<U, false, (), (), (), false>,
    {
        StatusOrData::<T>::construct_in_place_t_3::<U>(this as *mut StatusOrData<T>, IN_PLACE, args);
    }

    pub unsafe fn construct_in_place_t_move(this: *mut Self, p1: in_place_t, args: *mut T) {
        StatusOrData::<T>::construct_in_place_t_move(this as *mut StatusOrData<T>, IN_PLACE, args);
    }

    pub unsafe fn status(this: *const Self) -> *const status::Status { &raw const (*this).base.status }

    pub unsafe fn status_mut(ret: *mut status::Status, this: *mut Self) {
        if Self::ok(this) {
            ok_status(ret);
        } else {
            *ret = status::Status::new_move(&raw mut (*this).base.status);
        }
    }
}

pub type StatusOrBool = StatusOr<bool, StatusOrData_2<bool>>;

impl<T: Copy, U: Copy> StatusOr<T, U> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        U: Destroy,
    {
        <U as Destroy>::destroy(this as *mut U);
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
    /// of passing absl::StatusCode::kInternal as a fallback.
    #[inline]
    pub unsafe fn construct_from_status(this: *mut Self, v: *mut status::Status)
    where
        U: statusor_internal::Construct_2<*mut status::Status>,
    {
        <U as statusor_internal::Construct_2<*mut status::Status>>::construct(this as *mut U, v);
    }

    #[inline]
    pub unsafe fn construct_from_status_status(this: *mut Self, v: *const status::Status)
    where
        U: statusor_internal::Construct_2<*const status::Status>,
    {
        <U as statusor_internal::Construct_2<*const status::Status>>::construct(this as *mut U, v);
    }

    #[inline]
    pub unsafe fn construct_from_u_3<V: Copy, U_2: Copy>(this: *mut Self, u: V)
    where
        U: statusor_internal::Construct<V, U_2>,
    {
        Self::construct_in_place_t_4::<V, U_2>(this, IN_PLACE, u);
    }

    pub unsafe fn construct_in_place_t_4<V: Copy, Args0: Copy>(this: *mut Self, p1: in_place_t, args: V)
    where
        U: statusor_internal::Construct<V, Args0>,
    {
        <U as statusor_internal::Construct<V, Args0>>::construct(this as *mut U, IN_PLACE, args);
    }
}

pub type StatusOrI8 = StatusOr<i8, StatusOrData_2<i8>>;

pub type StatusOrI32Array = StatusOr<array<i32, 4>>;

pub type StatusOrU8Array = StatusOr<array<u8, 16>>;

impl<T: Copy> StatusOr<list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        StatusOrData::<list<T, allocator<T>>>::destroy_3(this as *mut StatusOrData<list<T, allocator<T>>>);
    }
}

pub type StatusOrStringView = StatusOr<basic_string_view<i8, CharTraitsI8>>;

pub type StatusOrBoolTuple = StatusOr<tuple<bool>, StatusOrData_2<tuple<bool>>>;

pub type StatusOrI8Tuple = StatusOr<tuple<i8>, StatusOrData_2<tuple<i8>>>;

#[cfg(feature = "unittests")]
pub type StatusOrCopyableAnyTuple = StatusOr<tuple_2<CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeTupleCopyableAny = StatusOr<tuple_2<ElementOfImplCorpusType, CopyableAny>>;

pub type StatusOrElementOfImplCorpusTypeTupleU8 = StatusOr<tuple_2<ElementOfImplCorpusType, u8>>;

pub type StatusOrI32ListTuple = StatusOr<tuple_2<ListI32Allocator, ListI32Allocator>>;

impl<T: Copy> StatusOr<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        StatusOrData::<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>::destroy_4(
            this as *mut StatusOrData<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeTupleVariantTupleListTuple = StatusOr<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

#[cfg(feature = "unittests")]
pub type StatusOrTuple = StatusOr<tuple_2<ListVariant, ElementOfImplCorpusType>>;

impl<T: Copy, U: Copy> StatusOr<tuple_2<T, U>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        StatusOrData::<tuple_2<T, U>>::destroy_5(this as *mut StatusOrData<tuple_2<T, U>>);
    }
}

pub type StatusOrString = StatusOr<tuple<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type StatusOrCopyableAnyTupleTuple = StatusOr<tuple<tuple<CopyableAny>>>;

pub type StatusOrElementOfImplCorpusTypeTupleTuple = StatusOr<tuple<tuple<usize>>>;

#[cfg(feature = "unittests")]
pub type StatusOrElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    StatusOr<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type StatusOrI32VectorTuple = StatusOr<tuple_2<VectorI32Allocator, i32>>;

pub type StatusOrU8Tuple = StatusOr<tuple_2<u8, ElementOfImplCorpusType>>;

pub type StatusOrU8 = StatusOr<u8, StatusOrData_2<u8>>;

impl<T: Copy> StatusOr<T, StatusOrData_2<T>> {
    #[inline]
    pub unsafe fn ok_2(this: *const Self) -> bool { status::Status::ok(&raw const (*this).base.status) }

    pub unsafe fn status_mut_2(ret: *mut status::Status, this: *mut Self) {
        if Self::ok_2(this) {
            ok_status(ret);
        } else {
            *ret = status::Status::new_move(&raw mut (*this).base.status);
        }
    }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, v: *const status::Status);
}

impl<T: Copy, U: Copy> Construct for StatusOr<T, U>
where
    U: statusor_internal::Construct_2<*const status::Status>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, v: *const status::Status) {
        StatusOr::<T, U>::construct_from_status_status(this, v)
    }
}

#[cfg(feature = "unittests")]
impl Construct for StatusOrList {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, v: *const status::Status) { StatusOrList::construct(this, v) }
}

pub trait Construct_2<T, U>: Sized {
    unsafe fn construct(this: *mut Self, u: T);
}

impl<V: Copy, U_2: Copy, T: Copy, U: Copy> Construct_2<V, U_2> for StatusOr<T, U>
where
    U: statusor_internal::Construct<V, U_2>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, u: V) { StatusOr::<T, U>::construct_from_u_3::<V, U_2>(this, u) }
}

#[cfg(feature = "unittests")]
impl Construct_2<*mut VariantTupleListTupleVariantTupleListTuple, VariantTupleListTupleVariantTupleListTuple>
    for StatusOrList
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, u: *mut VariantTupleListTupleVariantTupleListTuple) {
        StatusOrList::construct_from_tuple(this, u)
    }
}

pub trait Ok: Sized {
    unsafe fn ok(this: *const Self) -> bool;
}

impl<T: Copy> Ok for StatusOr<T> {
    #[inline(always)]
    unsafe fn ok(this: *const Self) -> bool { <StatusOr<T>>::ok(this) }
}

impl<T: Copy> Ok for StatusOr<T, StatusOrData_2<T>> {
    #[inline(always)]
    unsafe fn ok(this: *const Self) -> bool { StatusOr::<T, StatusOrData_2<T>>::ok_2(this) }
}

#[cfg(feature = "unittests")]
impl Ok for StatusOrList {
    #[inline(always)]
    unsafe fn ok(this: *const Self) -> bool { StatusOrList::ok(this) }
}

pub trait Status: Sized {
    unsafe fn status(ret: *mut status::Status, this: *mut Self);
}

impl<T: Copy> Status for StatusOr<T> {
    #[inline(always)]
    unsafe fn status(ret: *mut status::Status, this: *mut Self) { <StatusOr<T>>::status_mut(ret, this) }
}

impl<T: Copy> Status for StatusOr<T, StatusOrData_2<T>> {
    #[inline(always)]
    unsafe fn status(ret: *mut status::Status, this: *mut Self) {
        StatusOr::<T, StatusOrData_2<T>>::status_mut_2(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl Status for StatusOrList {
    #[inline(always)]
    unsafe fn status(ret: *mut status::Status, this: *mut Self) { StatusOrList::status(ret, this) }
}

impl BadStatusOrAccess {
    pub unsafe fn construct(this: *mut Self, status: *mut status::Status) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = &raw const BAD_STATUS_OR_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        (*this).status = status::Status::new_move(status);
        (*this).init_what = once_flag::new();
        <basic_string<i8>>::construct(&raw mut (*this).what);
    }

    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = &raw const BAD_STATUS_OR_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        (*this).status = status::Status::new_copy(&raw const (*other).status);
        (*this).init_what = once_flag::new();
        <basic_string<i8>>::construct(&raw mut (*this).what);
    }

    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        // Ensure assignment is correct regardless of whether this->init_what() has
        // already been called.
        Self::init_what(other);
        status::Status::assign(&raw mut (*this).status, &raw const (*other).status);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).what, &raw const (*(other as *mut Self)).what);
        this
    }

    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        // Ensure assignment is correct regardless of whether this->init_what() has
        // already been called.
        Self::init_what(other);
        status::Status::assign_move(&raw mut (*this).status, &raw mut (*other).status);
        <basic_string<i8>>::assign_move(&raw mut (*this).what, &raw mut (*other).what);
        this
    }

    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut exception) = exception::new();
        (*this).base.vptr = &raw const BAD_STATUS_OR_ACCESS_VTABLE.0.0.slots as *const rt::Table;
        (*this).status = status::Status::new_move(&raw mut (*other).status);
        (*this).init_what = once_flag::new();
        <basic_string<i8>>::construct(&raw mut (*this).what);
    }

    /// BadStatusOrAccess::what()
    ///
    /// Returns the associated explanatory string of the `absl::StatusOr<T>`
    /// object's error code. This function contains information about the failing
    /// status, but its exact formatting may change and should not be depended on.
    ///
    /// The pointer of this string is guaranteed to be valid until any non-const
    /// function is invoked on the exception object.
    pub unsafe fn what(this: *const Self) -> *const i8 {
        Self::init_what(this);
        <basic_string<i8>>::c_str(&raw const (*(this as *mut Self)).what)
    }

    /// BadStatusOrAccess::status()
    ///
    /// Returns the associated `absl::Status` of the `absl::StatusOr<T>` object's
    /// error.
    pub unsafe fn status(this: *const Self) -> *const status::Status { &raw const (*this).status }

    pub unsafe fn init_what(this: *const Self) {
        call_once::<InitWhatClosure>(&raw mut (*(this as *mut Self)).init_what, &mut InitWhatClosure { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitWhatClosure {
    pub this_: *const BadStatusOrAccess,
}

impl InitWhatClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::assign_move(&raw mut (*((*this).this_ as *mut BadStatusOrAccess)).what, {
                str_cat(
                    t_4.p(),
                    {
                        t = AlphaNum::new(c"Bad StatusOr access: ".as_ptr());
                        &raw const t
                    },
                    {
                        status::Status::to_string(
                            t_2.p(),
                            &raw const (*(*this).this_).status,
                            status_to_string_mode::DEFAULT,
                        );
                        t_3 = AlphaNum::from_string(t_2.live());
                        &raw const t_3
                    },
                );
                t_4.live()
            });
        }
    }
}

impl Call for InitWhatClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { InitWhatClosure::call(this) }
}

impl Helper {
    /// Move type-agnostic error handling to the .cc.
    pub unsafe fn handle_invalid_status_ctor_arg(status: *mut status::Status) {
        let mut message: *const i8 = c"An OK status is not a valid constructor argument to StatusOr<T>".as_ptr();
        let absl_raw_log_internal_filename: *const i8 =
            c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr();
        AtomicHook_3::call_str(
            internal_log_function.p(),
            &mut log_severity::ERROR,
            &raw const absl_raw_log_internal_filename,
            &mut 77,
            &raw mut message,
        );
        // In optimized builds, we will fall back to internal_error.
        {
            rt::temp!(t, status::Status);
            internal_error(
                t.p(),
                basic_string_view::<i8, CharTraitsI8>::from_s(message),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    82,
                    c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr(),
                ),
            );
            status::Status::assign_move(status, t.live());
        }
    }

    pub unsafe fn crash(status: *const status::Status) -> ! {
        let absl_raw_log_internal_filename: *const i8 =
            c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr();
        {
            let mut t = rt::room!(AlphaNum);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            AtomicHook_3::call(
                internal_log_function.p(),
                &mut log_severity::FATAL,
                &raw const absl_raw_log_internal_filename,
                &mut 89,
                {
                    str_cat(
                        t_4.p(),
                        {
                            t = AlphaNum::new(c"Attempting to fetch value instead of handling error ".as_ptr());
                            &raw const t
                        },
                        {
                            status::Status::to_string(t_2.p(), status, status_to_string_mode::DEFAULT);
                            t_3 = AlphaNum::from_string(t_2.live());
                            &raw const t_3
                        },
                    );
                    t_4.live()
                },
            );
        }
        rt::trap();
    }
}

pub unsafe fn throw_bad_status_or_access(status: *mut status::Status) -> ! {
    let absl_raw_log_internal_filename: *const i8 = c"../../third_party/abseil-cpp/absl/status/statusor.cc".as_ptr();
    {
        let mut t = rt::room!(AlphaNum);
        rt::temp!(t_2, basic_string<i8>);
        let mut t_3 = rt::room!(AlphaNum);
        rt::temp!(t_4, basic_string<i8>);
        AtomicHook_3::call(
            internal_log_function.p(),
            &mut log_severity::FATAL,
            &raw const absl_raw_log_internal_filename,
            &mut 99,
            {
                str_cat(
                    t_4.p(),
                    {
                        t = AlphaNum::new(c"Attempting to fetch value instead of handling error ".as_ptr());
                        &raw const t
                    },
                    {
                        status::Status::to_string(t_2.p(), status, status_to_string_mode::DEFAULT);
                        t_3 = AlphaNum::from_string(t_2.live());
                        &raw const t_3
                    },
                );
                t_4.live()
            },
        );
    }
    rt::trap();
}
