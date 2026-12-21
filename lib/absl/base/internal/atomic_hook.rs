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

use crate::lib::absl::base::log_severity::LogSeverity;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL};
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use rt::{Place as _, Ptr, Text as _};

// To workaround AtomicHook not being constant-initializable on some platforms,
// prefer to annotate instances with `ABSL_INTERNAL_ATOMIC_HOOK_ATTRIBUTES`
// instead of `ABSL_CONST_INIT`.

#[cfg(not(feature = "libv8.so"))]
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
///     my_hook(default_action);
///
/// and then changed at runtime via a call to `Store()`.
///
/// Reads and writes guarantee memory_order_acquire/memory_order_release
/// semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicHook<T> {
    pub hook: AtomicPtr<T>,
    pub default_fn: T,
}

impl AtomicHook<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>> {
    /// Stores the provided function pointer as the value for this hook.
    ///
    /// This is intended to be called once.  Multiple calls are legal only if the
    /// same function pointer is provided for each call.  The store is implemented
    /// as a memory_order_release operation, and read accesses are implemented as
    /// memory_order_acquire.
    #[inline]
    pub unsafe fn store(&self, fn_: Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>) {
        self.do_store(fn_);
    }

    /// Returns the registered callback, or nullptr if none has been registered.
    /// Useful if client code needs to conditionalize behavior based on whether a
    /// callback was registered.
    ///
    /// Note that atomic_hook.load()() and atomic_hook() have different semantics:
    /// operator()() will perform a no-op if no callback was registered, while
    /// load()() will dereference a null function pointer.  Prefer operator()() to
    /// load()() unless you must conditionalize behavior on whether a hook was
    /// registered.
    #[inline]
    pub unsafe fn load(&self) -> Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)> {
        let ptr = self.do_load();
        if rt::fn_address(ptr)
            == rt::fn_address(
                Self::dummy_function_plain as unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord),
            )
        {
            None
        } else {
            ptr
        }
    }

    #[inline]
    pub unsafe fn dummy_function(ret: Ptr<OptionalStringBasicString>, p1: string_view, p2: Ptr<Cord>) {
        *ret.m() = OptionalStringBasicString::new();
    }

    pub unsafe fn dummy_function_plain(p0: *mut OptionalStringBasicString, p1: string_view, p2: *const Cord) {
        Self::dummy_function(Ptr::new(p0), p1, Ptr::new(p2))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Store the given value.  Returns false if a different value was already
    /// stored to this object.
    #[inline]
    pub unsafe fn do_store(
        &self,
        fn_: Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>,
    ) -> bool {
        let mut expected = self.default_fn;
        let store_succeeded = self.hook.compare_exchange_strong_with_memory_order(
            expected.p(),
            fn_,
            MEMORY_ORDER_ACQ_REL,
            MEMORY_ORDER_ACQUIRE,
        );
        let same_value_already_stored = rt::fn_address(expected) == rt::fn_address(fn_);
        store_succeeded || same_value_already_stored
    }
}

impl AtomicHook<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>> {
    /// Invokes the registered callback.  If no callback has yet been registered, a
    /// default-constructed object of the appropriate type is returned instead.
    #[inline]
    pub unsafe fn call_str(
        &self,
        args: Ptr<LogSeverity>,
        args_2: Ptr<Ptr<i8>>,
        args_3: Ptr<i32>,
        args_4: Ptr<Ptr<i8>>,
    ) {
        rt::known(self.do_load())(
            *args,
            (*args_2).raw(),
            *args_3,
            Ptr::to(&mut rt::scoped(string::with_value(*args_4, rt::zeroed!(allocator<i8>))).0).raw(),
        );
    }

    #[inline]
    pub unsafe fn call(&self, args: Ptr<LogSeverity>, args_2: Ptr<Ptr<i8>>, args_3: Ptr<i32>, args_4: Ptr<string>) {
        rt::known(self.do_load())(*args, (*args_2).raw(), *args_3, args_4.raw());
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

    /// Return the stored value, or dummy_function if no value has been stored.
    #[inline]
    pub unsafe fn do_load(&self) -> Option<T> { self.hook.load(MEMORY_ORDER_ACQUIRE) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/lib/absl/base/internal/atomic_hook.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
