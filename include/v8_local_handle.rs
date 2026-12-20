// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_container::Array;
use crate::include::v8_data::Data;
use crate::include::v8_handle_base::{IndirectHandleBase, StackAllocated_0, StackAllocated_0_no_checking_tag};
use crate::include::v8_internal::{HandleHelper, Internals, ValueHelper, WrappedIterator};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_traced_handle::BasicTracedReference;
use crate::include::v8_value::Value;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_LocalUnchecked_Array, vector_LocalUnchecked_Value, vector__ConstructTransaction,
};
use crate::src::api::api::ToLocalEmpty;

/// *
/// A stack-allocated class that governs a number of local handles.
/// After a handle scope has been created, all local handles will be
/// allocated within that handle scope until either the handle scope is
/// deleted or another handle scope is created.  If there is already a
/// handle scope and a new one is created, all allocations will take
/// place in the new handle scope until it is deleted.  After that,
/// new handles will again be allocated in the original handle scope.
///
/// After the handle scope of a local handle has been deleted the
/// garbage collector will no longer track the object stored in the
/// handle and may deallocate it.  The behavior of accessing a handle
/// for which the handle scope has been deleted is undefined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleScope {
    pub isolate_: *mut Isolate,
    pub prev_next_: *mut usize,
    pub prev_limit_: *mut usize,
}

impl rt::Destroy for HandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HandleScope) { HandleScope::dtor(this) }
}

impl HandleScope {
    #[inline(always)]
    pub unsafe fn new(v8_isolate: *mut Isolate) -> Self {
        let mut this = Self {
            isolate_: std::ptr::null_mut::<Isolate>(),
            prev_next_: std::ptr::null_mut::<usize>(),
            prev_limit_: std::ptr::null_mut::<usize>(),
        };
        Self::Initialize(&raw mut this, v8_isolate);
        this
    }

    #[inline(always)]
    pub unsafe fn Initialize(this: *mut Self, v8_isolate: *mut Isolate) {
        let current = Internals::GetHandleScopeData(v8_isolate);
        (*this).isolate_ = v8_isolate;
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).isolate_.is_null() {
            return;
        }
        let current = Internals::GetHandleScopeData((*this).isolate_);
        __Cr_swap_T_T_41_4e003::<*mut usize>(&raw mut (*current).next, &raw mut (*this).prev_next_);
        (*current).level_ = (*current).level_.wrapping_sub(1);
        let mut limit = (*this).prev_next_;
        if (*current).limit != (*this).prev_limit_ {
            (*current).limit = (*this).prev_limit_;
            limit = (*this).prev_limit_;
            Self::DeleteExtensions(this, (*this).isolate_);
        }
    }

    #[inline(always)]
    pub unsafe fn CreateHandle(v8_isolate: *mut Isolate, value: usize) -> *mut usize {
        let data = Internals::GetHandleScopeData(v8_isolate);
        let mut result = (*data).next;
        if result == (*data).limit {
            result = Self::Extend(v8_isolate);
        }
        // Update the current next field, set the value in the created handle,
        // and return the result.
        (*data).next = (result as usize).wrapping_add(size_of::<usize>()) as *mut usize;
        *result = value;
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalBase<T> {
    pub base: IndirectHandleBase,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> LocalBase<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new(), _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self {
        Self { base: IndirectHandleBase::new_usize_ptr(location), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_T<S: Copy>(other: LocalBase<S>) -> Self {
        Self { base: other.base, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn New_usize(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }

    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut T) -> Self {
        if ValueHelper::IsEmpty::<T>(that) {
            return Self::new();
        }
        Self::New_usize(isolate, ValueHelper::ValueAsAddress::<T>(that))
    }

    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_usize_ptr(slot) }

    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_usize_ptr(repr) }
}

/// *
/// An object reference managed by the v8 garbage collector.
///
/// All objects returned from v8 have to be tracked by the garbage collector so
/// that it knows that the objects are still alive.  Also, because the garbage
/// collector may move objects, it is unsafe to point directly to an object.
/// Instead, all objects are stored in handles which are known by the garbage
/// collector and updated whenever an object moves.  Handles should always be
/// passed by value (except in cases like out-parameters) and they should never
/// be allocated on the heap.
///
/// There are two types of handles: local and persistent handles.
///
/// Local handles are light-weight and transient and typically used in local
/// operations.  They are managed by HandleScopes. That means that a HandleScope
/// must exist on the stack when they are created and that they are only valid
/// inside of the HandleScope active during their creation. For passing a local
/// handle to an outer HandleScope, an EscapableHandleScope and its Escape()
/// method must be used.
///
/// Persistent handles can be used when storing objects across several
/// independent operations and have to be explicitly deallocated when they're no
/// longer used.
///
/// It is safe to extract the object stored in the handle by dereferencing the
/// handle (for instance, to extract the Object* from a Local<Object>); the value
/// will still be governed by a handle behind the scenes and the same rules apply
/// to these values as to their handles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local<T> {
    pub base: LocalBase<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Local<T> {
    /// *
    /// Default constructor: Returns an empty handle.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase::<T>::new(), _of: std::marker::PhantomData } }

    /// *
    /// Constructor for handling automatic up casting.
    /// Ex. Local<Object> can be passed when Local<Value> is expected but not
    /// the other way round.
    #[inline(always)]
    pub unsafe fn new_T_373<S: Copy>(that: Local<S>) -> Self {
        Self { base: LocalBase::<T>::new_T::<S>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut T { IndirectHandleBase::value::<T>(&raw const (*this).base.base) }

    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut T { Self::op_arrow(this) }

    // *
    // Checks whether two handles are equal or different.
    // They are equal iff they are both empty or they are both non-empty and the
    // objects to which they refer are physically equal.
    //
    // If both handles refer to JS objects, this is the same as strict
    // non-equality. For primitives, such as numbers or strings, a `false` return
    // value does not indicate that the values aren't equal in the JavaScript
    // sense. Use `Value::StrictEquals()` to check primitives for equality.

    #[inline(always)]
    pub unsafe fn op_eq<S: Copy>(this: *const Self, that: *const Local<S>) -> bool {
        HandleHelper::internal_EqualHandles_T_T_1881_9e371::<T, S>(*this, that)
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn op_eq_396(this: *const Self, that: *const PersistentBase<T>) -> bool {
        HandleHelper::internal_EqualHandles_T_T_1881_adc2b::<T>(*this, that)
    }

    #[inline(always)]
    pub unsafe fn op_ne(this: *const Self, that: *const Self) -> bool { !Self::op_eq::<T>(this, that) }

    /// *
    /// Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    /// This is only valid if the handle actually refers to a value of the
    /// target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn v8_Cast_T_416_d5435<S: Copy>(that: Local<S>) -> Self {
        Self::new_T(LocalBase::<T>::new_T::<S>(that.base))
    }

    #[inline(always)]
    pub unsafe fn v8_Cast_T_416_3c565(that: Self) -> Self { Self::new_T(that.base) }

    /// *
    /// Calling this is equivalent to Local<S>::Cast().
    /// In particular, this is only valid if the handle actually refers to a value
    /// of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn v8_As_const_432_fa655<S: Copy>(self) -> Local<S> { Local::<S>::v8_Cast_T_416_d5435::<T>(self) }

    #[inline(always)]
    pub unsafe fn v8_As_const_432_aaad3(self) -> Self { Self::v8_Cast_T_416_3c565(self) }

    /// *
    /// Create a local handle for the content of another handle.
    /// The referee is kept alive by the local handle even when
    /// the original handle is destroyed/disposed.
    #[inline(always)]
    pub unsafe fn v8_New_Isolate_ptr_T_bdcdd(isolate: *mut Isolate, that: Self) -> Self {
        Self::v8_New_Isolate_ptr_T_59e63(isolate, IndirectHandleBase::value::<T>(&raw const that.base.base))
    }

    #[inline(always)]
    pub unsafe fn v8_New_Isolate_ptr_T_4951b(isolate: *mut Isolate, that: *const PersistentBase<T>) -> Self {
        Self::v8_New_Isolate_ptr_T_59e63(isolate, IndirectHandleBase::value::<T>(that as *const IndirectHandleBase))
    }

    #[inline(always)]
    pub unsafe fn v8_New_Isolate_ptr_T_92ee1(isolate: *mut Isolate, that: *const BasicTracedReference<T>) -> Self {
        Self::v8_New_Isolate_ptr_T_59e63(isolate, IndirectHandleBase::value::<T>(&raw const (*that).base.base))
    }

    #[inline]
    pub unsafe fn new_no_checking_tag(do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: LocalBase::<T>::new(), _of: std::marker::PhantomData };
        _ = StackAllocated_0::new(do_not_check);
        this
    }

    #[inline]
    pub unsafe fn new_T_no_checking_tag(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        let this = Self { base: other.base, _of: std::marker::PhantomData };
        _ = StackAllocated_0::new(do_not_check);
        this
    }

    #[inline(always)]
    pub unsafe fn new_T(other: LocalBase<T>) -> Self { Self { base: other, _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn FromRepr(repr: *mut usize) -> Self { Self::new_T(LocalBase::<T>::FromRepr(repr)) }

    #[inline(always)]
    pub unsafe fn FromSlot(slot: *mut usize) -> Self { Self::new_T(LocalBase::<T>::FromSlot(slot)) }

    #[inline(always)]
    pub unsafe fn v8_New_Isolate_ptr_T_59e63(isolate: *mut Isolate, that: *mut T) -> Self {
        Self::new_T(LocalBase::<T>::New(isolate, that))
    }

    /// Unsafe cast, should be avoided.
    #[inline(always)]
    pub unsafe fn UnsafeAs<S: Copy>(this: *const Self) -> Local<S> {
        Local::<S>::new_T(LocalBase::<S>::new_T::<T>((*this).base))
    }
}

impl Local<Data> {
    #[inline(always)]
    pub unsafe fn New_usize(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_T(LocalBase::<Data>::New_usize(isolate, value))
    }
}

/// A local variant that is suitable for off-stack allocation.
/// Used internally by LocalVector<T>. Not to be used directly!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalUnchecked<T> {
    pub base: Local<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> LocalUnchecked<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Local::<T>::new_no_checking_tag(StackAllocated_0::do_not_check), _of: std::marker::PhantomData }
    }

    /// Implicit conversion from Local.
    #[inline]
    pub unsafe fn new_T(other: Local<T>) -> Self {
        Self {
            base: Local::<T>::new_T_no_checking_tag(other, StackAllocated_0::do_not_check),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalVector<T> {
    pub backing_: __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> LocalVector<T> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_a38e9::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::__Cr_dtor_6810b(
            &raw mut (*this).backing_,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self)
    where
        vector__ConstructTransaction<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
            __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
        >: rt::Destroy,
    {
        __Cr_vector_a38e9::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::__Cr_ctor_T_b7b0f(
            &raw mut (*this).backing_,
            &raw const (*p1).backing_,
        );
    }

    #[inline]
    pub unsafe fn make_allocator(isolate: *mut Isolate) -> allocator<LocalUnchecked<T>> {
        rt::zeroed::<allocator<LocalUnchecked<T>>>()
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            backing_: __Cr_vector_a38e9::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::__Cr_new_T_2920b(
                Self::make_allocator(isolate),
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate, n: usize)
    where
        vector__ConstructTransaction<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
            __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
        >: rt::Destroy,
    {
        __Cr_vector_a38e9::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::__Cr_ctor_usize_T_7d1c3(
            &raw mut (*this).backing_,
            n,
            Self::make_allocator(isolate),
        );
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator<__wrap_iter<*mut LocalUnchecked<T>>, Local<T>> {
        WrappedIterator::<__wrap_iter<*mut LocalUnchecked<T>>, Local<T>>::new(__Cr_vector_a38e9::<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
        >::begin(
            &raw mut (*this).backing_
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator<__wrap_iter<*mut LocalUnchecked<T>>, Local<T>> {
        WrappedIterator::<__wrap_iter<*mut LocalUnchecked<T>>, Local<T>>::new(__Cr_vector_a38e9::<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
        >::end(&raw mut (*this).backing_))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr_vector_a38e9::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::size(&raw const (*this).backing_)
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize)
    where
        __Cr___split_buffer_03b59<LocalUnchecked<T>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::__Cr_reserve_usize_4df19(
            &raw mut (*this).backing_,
            n,
        );
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut Local<T> {
        __Cr_vector_a38e9::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::op_index(&raw mut (*this).backing_, n)
            as *mut Local<T>
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local<T> {
        __Cr_vector_a38e9::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::data(&raw mut (*this).backing_)
            as *mut Local<T>
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: Local<T>)
    where
        __Cr___split_buffer_03b59<LocalUnchecked<T>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::__Cr_push_back_T_780bf(
            &raw mut (*this).backing_,
            LocalUnchecked::<T>::new_T(x),
        );
    }
}

impl<T: Copy> rt::Destroy for LocalVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalVector<T>) { LocalVector::<T>::dtor(this) }
}

impl LocalVector<Value> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { vector_LocalUnchecked_Value::empty(&raw const (*this).backing_) }

    #[inline]
    pub unsafe fn resize(this: *mut Self, n: usize) {
        vector_LocalUnchecked_Value::__Cr_resize_usize_e799f(&raw mut (*this).backing_, n);
    }
}

impl LocalVector<Array> {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        vector_LocalUnchecked_Array::__Cr_pop_back_a6347(&raw mut (*this).backing_);
    }
}

/// *
/// A MaybeLocal<> is a wrapper around Local<> that enforces a check whether
/// the Local<> is empty before it can be used.
///
/// If an API method returns a MaybeLocal<>, the API method can potentially fail
/// either because an exception is thrown, or because an exception is pending,
/// e.g. because a previous API call threw an exception that hasn't been caught
/// yet, or because a TerminateExecution exception was thrown. In that case, an
/// empty MaybeLocal is returned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal<T> {
    pub local_: Local<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> MaybeLocal<T> {
    /// *
    /// Default constructor: Returns an empty handle.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local::<T>::new(), _of: std::marker::PhantomData } }

    /// *
    /// Implicitly construct MaybeLocal from Local.
    #[inline(always)]
    pub unsafe fn v8_new_T_741_65e77(that: Local<T>) -> Self { Self { local_: that, _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.local_.base.base.IsEmpty() }

    /// *
    /// Converts this MaybeLocal<> to a Local<>. If this MaybeLocal<> is empty,
    /// |false| is returned and |out| is assigned with nullptr.
    #[inline(always)]
    pub unsafe fn v8_ToLocal_T_const_756_2b9e9(this: *const Self, out: *mut Local<T>) -> bool {
        *out = (*this).local_;
        !(*this).IsEmpty()
    }

    #[inline(always)]
    pub unsafe fn v8_ToLocal_T_const_756_be117<S: Copy>(this: *const Self, out: *mut Local<S>) -> bool {
        *out = Local::<S>::new_T_373::<T>((*this).local_);
        !(*this).IsEmpty()
    }

    /// *
    /// Converts this MaybeLocal<> to a Local<>. If this MaybeLocal<> is empty,
    /// V8 will crash the process.
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local<T> {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }

    /// *
    /// Converts this MaybeLocal<> to a Local<>, using a default value if this
    /// MaybeLocal<> is empty.
    #[inline(always)]
    pub unsafe fn FromMaybe(self, default_value: Local<T>) -> Local<T> {
        if self.IsEmpty() { default_value } else { self.local_ }
    }

    /// *
    /// Cast a handle to a subclass, e.g. MaybeLocal<Value> to MaybeLocal<Object>.
    /// This is only valid if the handle actually refers to a value of the target
    /// type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn Cast(that: MaybeLocal<Value>) -> Self {
        Self::v8_new_T_741_65e77(Local::<T>::v8_Cast_T_416_d5435::<Value>(that.local_))
    }
}

impl MaybeLocal<Value> {
    #[inline(always)]
    pub unsafe fn v8_new_T_741_5ce1d<S: Copy>(that: Local<S>) -> Self {
        Self { local_: Local::<Value>::new_T_373::<S>(that), _of: std::marker::PhantomData }
    }

    /// *
    /// Implicitly up-cast MaybeLocal<S> to MaybeLocal<T> if T is a base of S.
    #[inline(always)]
    pub unsafe fn new_T_747<S: Copy>(that: MaybeLocal<S>) -> Self {
        Self { local_: Local::<Value>::new_T_373::<S>(that.local_), _of: std::marker::PhantomData }
    }

    /// *
    /// Calling this is equivalent to MaybeLocal<S>::Cast().
    /// In particular, this is only valid if the handle actually refers to a value
    /// of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn As<S: Copy>(self) -> MaybeLocal<S> { MaybeLocal::<S>::Cast(self) }
}

/// *
/// A HandleScope which first allocates a handle in the current scope
/// which will be later filled with the escape value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapableHandleScopeBase {
    pub base: HandleScope,
    pub escape_slot_: *mut usize,
}

impl EscapableHandleScopeBase {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { HandleScope::dtor(this as *mut HandleScope); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapableHandleScope {
    pub base: EscapableHandleScopeBase,
}

impl rt::Destroy for EscapableHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapableHandleScope) { EscapableHandleScope::dtor(this) }
}

impl EscapableHandleScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        EscapableHandleScopeBase::ctor(this as *mut EscapableHandleScopeBase, isolate);
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { EscapableHandleScopeBase::dtor(this as *mut EscapableHandleScopeBase); }

    #[inline(always)]
    pub unsafe fn Escape<T: Copy>(this: *mut Self, mut value: Local<T>) -> Local<T> {
        if value.base.base.IsEmpty() {
            return value;
        }
        Local::<T>::FromSlot(EscapableHandleScopeBase::EscapeSlot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot(&raw mut value.base.base),
        ))
    }
}

/// *
/// A SealHandleScope acts like a handle scope in which no handle allocations
/// are allowed. It can be useful for debugging handle leaks.
/// Handles can be allocated within inner normal HandleScopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SealHandleScope {
    pub i_isolate_: *mut crate::src::execution::isolate::Isolate,
    pub prev_limit_: *mut usize,
    pub prev_sealed_level_: i32,
}

impl rt::Destroy for SealHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SealHandleScope) { SealHandleScope::dtor(this) }
}
