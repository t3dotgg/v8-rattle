// Copyright 2017 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/base/internal/atomic_hook.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_fn_0_cc2b2, __Cr_atomic_d8969};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_acquire};
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::LogSeverity;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;

// To workaround AtomicHook not being constant-initializable on some platforms,
// prefer to annotate instances with `ABSL_INTERNAL_ATOMIC_HOOK_ATTRIBUTES`
// instead of `ABSL_CONST_INIT`.

/// `AtomicHook` is a helper class, templatized on a raw function pointer type,
/// for implementing Abseil customization hooks.  It is a callable object that
/// dispatches to the registered hook.  Objects of type `AtomicHook` must have
/// static or thread storage duration.
///
/// A default constructed object performs a no-op (and returns a default
/// constructed object) if no hook has been registered.
///
/// Hooks can be pre-registered via constant initialization, for example:
///
/// ABSL_INTERNAL_ATOMIC_HOOK_ATTRIBUTES static AtomicHook<void(*)()>
///     my_hook(DefaultAction);
///
/// and then changed at runtime via a call to `Store()`.
///
/// Reads and writes guarantee memory_order_acquire/memory_order_release
/// semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicHook<T> {
    pub hook_: __Cr_atomic_d8969<T>,
    pub default_fn_: T,
}

pub type base_internal_AtomicHook_fn_7630f = AtomicHook<
    Option<
        unsafe fn(
            *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
            basic_string_view<i8, char_traits_i8>,
            *const Cord,
        ),
    >,
>;

pub type base_internal_AtomicHook_fn_ec1d5 = AtomicHook<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>;

impl base_internal_AtomicHook_fn_7630f {
    /// Stores the provided function pointer as the value for this hook.
    ///
    /// This is intended to be called once.  Multiple calls are legal only if the
    /// same function pointer is provided for each call.  The store is implemented
    /// as a memory_order_release operation, and read accesses are implemented as
    /// memory_order_acquire.
    #[inline]
    pub unsafe fn Store(
        this: *mut Self,
        fn_: Option<
            unsafe fn(
                *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
                basic_string_view<i8, char_traits_i8>,
                *const Cord,
            ),
        >,
    ) {
        Self::DoStore(this, fn_);
    }

    /// Returns the registered callback, or nullptr if none has been registered.
    /// Useful if client code needs to conditionalize behavior based on whether a
    /// callback was registered.
    ///
    /// Note that atomic_hook.Load()() and atomic_hook() have different semantics:
    /// operator()() will perform a no-op if no callback was registered, while
    /// Load()() will dereference a null function pointer.  Prefer operator()() to
    /// Load()() unless you must conditionalize behavior on whether a hook was
    /// registered.
    #[inline]
    pub unsafe fn Load(
        this: *const Self,
    ) -> Option<
        unsafe fn(
            *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
            basic_string_view<i8, char_traits_i8>,
            *const Cord,
        ),
    > {
        let ptr = Self::DoLoad(this);
        if rt::fn_address(ptr)
            == rt::fn_address(
                Self::DummyFunction
                    as unsafe fn(
                        *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
                        basic_string_view<i8, char_traits_i8>,
                        *const Cord,
                    ),
            )
        {
            None
        } else {
            ptr
        }
    }

    #[inline]
    pub unsafe fn DummyFunction(
        ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        p1: basic_string_view<i8, char_traits_i8>,
        p2: *const Cord,
    ) {
        *ret = __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_5e35f();
    }

    /// Store the given value.  Returns false if a different value was already
    /// stored to this object.
    #[inline]
    pub unsafe fn DoStore(
        this: *mut Self,
        fn_: Option<
            unsafe fn(
                *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
                basic_string_view<i8, char_traits_i8>,
                *const Cord,
            ),
        >,
    ) -> bool {
        let mut expected = (*this).default_fn_;
        let store_succeeded = __Cr___atomic_base_fn_0_cc2b2::compare_exchange_strong_memory_order(
            &raw mut (*this).hook_.base,
            &raw mut expected,
            fn_,
            memory_order_acq_rel,
            memory_order_acquire,
        );
        let same_value_already_stored = rt::fn_address(expected) == rt::fn_address(fn_);
        store_succeeded || same_value_already_stored
    }
}

impl base_internal_AtomicHook_fn_ec1d5 {
    /// Invokes the registered callback.  If no callback has yet been registered, a
    /// default-constructed object of the appropriate type is returned instead.
    #[inline]
    pub unsafe fn call_LogSeverity_32ec(
        this: *const Self,
        args: *mut LogSeverity,
        args_2: *const *const i8,
        args_3: *mut i32,
        args_4: *mut *const i8,
    ) {
        {
            rt::temp!(t_1, string);
            rt::known(Self::DoLoad(this))(*args, *args_2, *args_3, {
                string::ctor_0(t_1.p(), *args_4, rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: *mut LogSeverity,
        args_2: *const *const i8,
        args_3: *mut i32,
        args_4: *mut string,
    ) {
        rt::known(Self::DoLoad(this))(*args, *args_2, *args_3, args_4);
    }
}

impl<T: Copy> AtomicHook<Option<T>> {
    // Current versions of MSVC (as of September 2017) have a broken
    // implementation of std::atomic<T*>:  Its constructor attempts to do the
    // equivalent of a reinterpret_cast in a constexpr context, which is not
    // allowed.
    //
    // This causes an issue when building with LLVM under Windows.  To avoid this,
    // we use a less-efficient, intptr_t-based implementation on Windows.

    /// Return the stored value, or DummyFunction if no value has been stored.
    #[inline]
    pub unsafe fn DoLoad(this: *const Self) -> Option<T> {
        __Cr___atomic_base_65f19::<Option<T>, __Cr___cxx_atomic_base_impl_4cd1b<Option<T>>>::__Cr_load_memory_order_const_a0a8f(&raw const (*this).hook_.base, memory_order_acquire)
    }
}
