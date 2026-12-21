// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/future

use std::ptr;
use crate::imports::{
    __assoc_sub_state_vtable, __execute, __libcpp_verbose_abort_2, __sub_wait, construct_copy_exception_ptr, detach,
    dispose_35, dispose_37, dispose_40, notify_all, rethrow_exception, wait,
};
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::condition_variable::condition_variable;
use crate::lib::exception::{exception_ptr, ne};
use crate::lib::memory::{__shared_count, unique_ptr};
use crate::lib::mutex::mutex;
use crate::lib::thread::thread;
use crate::lib::tuple::{TupleFn, get_mut_0, get_mut_1, get_mut_2_2};
use crate::lib::type_traits::__invoke_2;
use crate::lib::utility::{__exception_guard_noexceptions, __make_exception_guard};
use crate::src::copies::lib::utility::__integer_sequence_3;
use crate::test_::common::copies::lib::mutex::{lock_guard, unique_lock};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// enum class future_errc
pub type future_errc = i32;
pub mod future_errc_ {
    pub const FUTURE_ALREADY_RETRIEVED: i32 = 1;
    pub const PROMISE_ALREADY_SATISFIED: i32 = 2;
    pub const NO_STATE: i32 = 3;
    pub const BROKEN_PROMISE: i32 = 4;
}

/// enum class launch
pub type launch = i32;
pub mod launch_ {
    pub const ASYNC: i32 = 1;
    pub const DEFERRED: i32 = 2;
    pub const ANY: i32 = ASYNC | DEFERRED;
}

/// Declared above std::future_error
#[inline]
pub unsafe fn __throw_future_error(__ev: future_errc) -> ! {
    __libcpp_verbose_abort_2(c"future_error was thrown in -fno-exceptions mode".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assoc_sub_state {
    pub base: __shared_count,
    pub __exception: exception_ptr,
    pub __mut: mutex,
    pub __cv: condition_variable,
    pub __state: u32,
}

rt::derives!(__assoc_sub_state, base: __shared_count);

impl __assoc_sub_state {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = __assoc_sub_state_vtable.p().cast::<usize>().add(2).cast();
        dispose_35(self.__cv.p().raw());
        dispose_37(self.__exception.p().raw());
        dispose_40(self.p().raw() as *mut __shared_count);
    }
}

pub type AssocSubStateEnum = u32;
impl __assoc_sub_state {
    pub const CONSTRUCTED: AssocSubStateEnum = 1;
    pub const FUTURE_ATTACHED: AssocSubStateEnum = 2;
    pub const READY: AssocSubStateEnum = 4;
    pub const DEFERRED: AssocSubStateEnum = 8;

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: __shared_count::new(0),
            __exception: exception_ptr::new(),
            __mut: mutex::new(),
            __cv: condition_variable::new(),
            __state: 0,
        };
        this.vptr = __assoc_sub_state_vtable.p().cast::<usize>().add(2).cast();
        this
    }

    #[inline]
    pub unsafe fn __has_value(&self) -> bool {
        (self.__state & Self::CONSTRUCTED) != 0
            || ne(self.__exception.p(), Ptr::to(&mut rt::scoped(exception_ptr::from_ptrrtcvoid(Ptr::null())).0))
    }

    #[inline]
    pub unsafe fn __attach_future(&self) {
        rt::object!(lk = lock_guard::construct(self.__mut.p()));
        let has_future_attached = (self.__state & Self::FUTURE_ATTACHED) != 0;
        if has_future_attached {
            __throw_future_error(future_errc_::FUTURE_ALREADY_RETRIEVED);
        }
        self.__add_shared();
        self.m().__state |= Self::FUTURE_ATTACHED;
    }

    #[inline]
    pub unsafe fn __set_deferred(&self) { self.m().__state |= Self::DEFERRED; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assoc_state {
    pub base: __shared_count,
    pub __exception: exception_ptr,
    pub __mut: mutex,
    pub __cv: condition_variable,
    pub __state: u32,
    pub __value: rt::Room<i32>,
}

rt::derives!(__assoc_state, base: __shared_count);

impl __assoc_state {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: rt::zeroed!(__shared_count),
            __exception: rt::zeroed!(exception_ptr),
            __mut: rt::zeroed!(mutex),
            __cv: rt::zeroed!(condition_variable),
            __state: 0,
            __value: rt::zeroed!(rt::Room<i32>),
        };
        let made = __assoc_sub_state::new();
        rt::copy_bytes(
            this.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(__assoc_sub_state, __state) + size_of::<u32>(),
        );
        this.vptr = Ptr::new(rt::table!(ASSOC_STATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.p().cast::<__assoc_sub_state>().destroy(); }

    pub unsafe fn __on_zero_shared(&self) {
        if !self.p().is_null() {
            ((*self.p().cast::<Ptr<AssocStateVtable>>()).delete)(self.p().raw());
        }
    }

    pub unsafe fn set_value(&self, __arg: Ptr<i32>) {
        let _lk = rt::scoped(unique_lock::new(self.__mut.p()));
        if self.p().cast::<__assoc_sub_state>().__has_value() {
            __throw_future_error(future_errc_::PROMISE_ALREADY_SATISFIED);
        }
        rt::new_at(self.__value.p().cast::<i32>(), *__arg);
        self.m().__state |= __assoc_sub_state::CONSTRUCTED | __assoc_sub_state::READY;
        notify_all(self.__cv.p().raw());
    }

    pub unsafe fn move_(&self) -> i32 {
        rt::scoped!(unique_lock, lk = unique_lock::new(self.__mut.p()));
        __sub_wait(self.p().raw() as *mut __assoc_sub_state, lk.p().raw());
        if ne(self.__exception.p(), Ptr::to(&mut rt::scoped(exception_ptr::from_ptrrtcvoid(Ptr::null())).0)) {
            {
                rt::temp!(t, exception_ptr);
                construct_copy_exception_ptr(t.p().raw(), self.__exception.p().raw());
                rethrow_exception(t.live().raw())
            }
        }
        *self.__value.p().cast::<i32>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssocStateVtable {
    pub destroy: unsafe extern "C" fn(*mut __assoc_state),
    pub delete: unsafe extern "C" fn(*mut __assoc_state),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __assoc_state),
    pub __execute: unsafe extern "C" fn(*mut __assoc_state),
}

unsafe extern "C" fn assoc_state_vtable_destroy(p0: *mut __assoc_state) { (*p0).destroy() }
unsafe extern "C" fn assoc_state_vtable_delete(p0: *mut __assoc_state) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn assoc_state_vtable___on_zero_shared(p0: *mut __assoc_state) { (*p0).__on_zero_shared() }
unsafe extern "C" fn assoc_state_vtable___execute(p0: *mut __assoc_state) { __execute(p0 as *mut __assoc_sub_state) }
pub static ASSOC_STATE_VTABLE: rt::Const<(rt::VTable<AssocStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssocStateVtable {
        destroy: assoc_state_vtable_destroy,
        delete: assoc_state_vtable_delete,
        __on_zero_shared: assoc_state_vtable___on_zero_shared,
        __execute: assoc_state_vtable___execute,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deferred_assoc_state {
    pub base: __assoc_state,
    pub __func: __async_func,
}

rt::derives!(__deferred_assoc_state, base: __assoc_state);

impl __deferred_assoc_state {
    #[inline]
    pub unsafe fn destroy(&self) { __assoc_state::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, __f: Ptr<__async_func>) {
        *self.p().cast::<__assoc_state>().m() = __assoc_state::new();
        self.m().vptr = Ptr::new(rt::table!(DEFERRED_ASSOC_STATE_VTABLE));
        self.m().__func = __async_func::new_move(__f);
        self.p().cast::<__assoc_sub_state>().__set_deferred();
    }

    pub unsafe fn __execute(&self) { self.set_value(Ptr::to(&mut self.__func.call())); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredAssocStateVtable {
    pub destroy: unsafe extern "C" fn(*mut __deferred_assoc_state),
    pub delete: unsafe extern "C" fn(*mut __deferred_assoc_state),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __deferred_assoc_state),
    pub __execute: unsafe extern "C" fn(*mut __deferred_assoc_state),
}

unsafe extern "C" fn deferred_assoc_state_vtable_destroy(p0: *mut __deferred_assoc_state) { (*p0).destroy() }
unsafe extern "C" fn deferred_assoc_state_vtable_delete(p0: *mut __deferred_assoc_state) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn deferred_assoc_state_vtable___on_zero_shared(p0: *mut __deferred_assoc_state) {
    Ptr::new(p0 as *mut __assoc_state).__on_zero_shared()
}
unsafe extern "C" fn deferred_assoc_state_vtable___execute(p0: *mut __deferred_assoc_state) { (*p0).__execute() }
pub static DEFERRED_ASSOC_STATE_VTABLE: rt::Const<(rt::VTable<DeferredAssocStateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredAssocStateVtable {
            destroy: deferred_assoc_state_vtable_destroy,
            delete: deferred_assoc_state_vtable_delete,
            __on_zero_shared: deferred_assoc_state_vtable___on_zero_shared,
            __execute: deferred_assoc_state_vtable___execute,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __async_assoc_state {
    pub base: __assoc_state,
    pub __func: __async_func,
}

rt::derives!(__async_assoc_state, base: __assoc_state);

impl __async_assoc_state {
    #[inline]
    pub unsafe fn destroy(&self) { __assoc_state::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, __f: Ptr<__async_func>) {
        *self.p().cast::<__assoc_state>().m() = __assoc_state::new();
        self.m().vptr = Ptr::new(rt::table!(ASYNC_ASSOC_STATE_VTABLE));
        self.m().__func = __async_func::new_move(__f);
    }

    pub unsafe fn __execute(&self) { self.set_value(Ptr::to(&mut self.__func.call())); }

    pub unsafe fn __execute_by_pointer(p0: *mut Self) {
        ((*Ptr::new(p0 as *mut Ptr<AsyncAssocStateVtable>)).__execute)(p0)
    }

    pub unsafe fn __on_zero_shared(&self) {
        wait(self.p().raw() as *mut __assoc_sub_state);
        __assoc_state::__on_zero_shared(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncAssocStateVtable {
    pub destroy: unsafe extern "C" fn(*mut __async_assoc_state),
    pub delete: unsafe extern "C" fn(*mut __async_assoc_state),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __async_assoc_state),
    pub __execute: unsafe extern "C" fn(*mut __async_assoc_state),
}

unsafe extern "C" fn async_assoc_state_vtable_destroy(p0: *mut __async_assoc_state) { (*p0).destroy() }
unsafe extern "C" fn async_assoc_state_vtable_delete(p0: *mut __async_assoc_state) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn async_assoc_state_vtable___on_zero_shared(p0: *mut __async_assoc_state) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn async_assoc_state_vtable___execute(p0: *mut __async_assoc_state) { (*p0).__execute() }
pub static ASYNC_ASSOC_STATE_VTABLE: rt::Const<(rt::VTable<AsyncAssocStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AsyncAssocStateVtable {
        destroy: async_assoc_state_vtable_destroy,
        delete: async_assoc_state_vtable_delete,
        __on_zero_shared: async_assoc_state_vtable___on_zero_shared,
        __execute: async_assoc_state_vtable___execute,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct future {
    pub __state: Ptr<__assoc_state>,
}

impl future {
    #[inline]
    pub unsafe fn new() -> Self { Self { __state: Ptr::null() } }

    pub unsafe fn with_state(__state: Ptr<__assoc_state>) -> Self {
        let this = Self { __state };
        this.__state.cast::<__assoc_sub_state>().__attach_future();
        this
    }

    pub unsafe fn destroy(&self) {
        if !self.__state.is_null() {
            self.__state.__release_shared();
        }
    }

    /// retrieving the value
    pub unsafe fn get(&self) -> i32 {
        let _guard = rt::scoped(unique_ptr::<__shared_count, __release_shared_count>::with_ptr(self.__state.cast()));
        let s = self.__state;
        self.m().__state = Ptr::null();
        s.move_()
    }
}

impl rt::Destroy for future {
    #[inline(always)]
    unsafe fn destroy(this: *mut future) { future::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __release_shared_count {
    pub _empty: u8,
}

impl __release_shared_count {
    #[inline]
    pub unsafe fn call(&self, __p: Ptr<__shared_count>) { __p.__release_shared(); }
}

pub unsafe fn __make_deferred_assoc_state(ret: Ptr<future>, __f: Ptr<__async_func>) {
    let p = rt::operator_new(size_of::<__deferred_assoc_state>()).cast::<__deferred_assoc_state>();
    p.construct(__f);
    rt::scoped!(unique_ptr<__deferred_assoc_state, __release_shared_count>, h = unique_ptr::<__deferred_assoc_state, __release_shared_count>::with_ptr(p));
    *ret.m() = future::with_state(h.get().cast());
}

pub unsafe fn __make_async_assoc_state(ret: Ptr<future>, __f: Ptr<__async_func>) {
    let p = rt::operator_new(size_of::<__async_assoc_state>()).cast::<__async_assoc_state>();
    p.construct(__f);
    rt::scoped!(unique_ptr<__async_assoc_state, __release_shared_count>, h = unique_ptr::<__async_assoc_state, __release_shared_count>::with_ptr(p));
    rt::local!(__exception_guard_noexceptions<MakeAsyncAssocStateClosure>, mut guard = __make_exception_guard::<MakeAsyncAssocStateClosure, __exception_guard_noexceptions<MakeAsyncAssocStateClosure>>(MakeAsyncAssocStateClosure { __h: h.p() }));
    {
        let mut t = rt::room!(rt::MemberFn);
        let mut t_3 = rt::room!(Ptr<__async_assoc_state>);
        rt::object!(
            t_2 = thread::construct_member(
                {
                    t = rt::MemberFn::new(
                        __async_assoc_state::__execute_by_pointer as unsafe fn(*mut __async_assoc_state),
                    );
                    t.p()
                },
                {
                    t_3 = h.get();
                    t_3.p()
                }
            )
        );
        detach(t_2.raw());
    }
    guard.__complete();
    *ret.m() = future::with_state(h.get().cast());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeAsyncAssocStateClosure {
    pub __h: Ptr<unique_ptr<__async_assoc_state, __release_shared_count>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __async_func {
    pub __f: TupleFn,
}

impl __async_func {
    #[inline]
    pub unsafe fn new(
        __g: Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>,
        __bargs: i32,
        __bargs_2: FunctionRef<unsafe fn(usize) -> bool>,
    ) -> Self {
        Self { __f: TupleFn::with_3_values_0(__g, __bargs, __bargs_2) }
    }

    #[inline]
    pub unsafe fn new_move(__f: Ptr<Self>) -> Self { Self { __f: __f.__f } }

    #[inline]
    pub unsafe fn call(&self) -> i32 {
        AsyncFuncCallClosure { this_: self.p() }.call(__integer_sequence_3 { _empty: 0 })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFuncCallClosure {
    pub this_: Ptr<__async_func>,
}

impl AsyncFuncCallClosure {
    #[inline]
    pub unsafe fn call(&self, p1: __integer_sequence_3) -> i32 {
        __invoke_2(*get_mut_0(self.this_.__f.p()), *get_mut_1(self.this_.__f.p()), *get_mut_2_2(self.this_.__f.p()))
    }
}

#[inline]
pub unsafe fn __does_policy_contain(__policy: launch, __value: launch) -> bool { (__policy & __value) != 0 }

pub unsafe fn async_(
    ret: Ptr<future>,
    __policy: launch,
    __f: Ptr<Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>>,
    __args: Ptr<i32>,
    __args_2: Ptr<FunctionRef<unsafe fn(usize) -> bool>>,
) {
    if __does_policy_contain(__policy, launch_::ASYNC) {
        __make_async_assoc_state(ret, Ptr::to(&mut __async_func::new(*__f, *__args, *__args_2)));
        return;
    }
    if __does_policy_contain(__policy, launch_::DEFERRED) {
        __make_deferred_assoc_state(ret, Ptr::to(&mut __async_func::new(*__f, *__args, *__args_2)));
        return;
    }
    *ret.m() = future::new();
}
