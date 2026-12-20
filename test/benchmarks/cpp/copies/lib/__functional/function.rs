// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h

use crate::lib::__functional::function::{__Cr___throw_bad_function_call_d0da3, __policy, __policy_storage};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::src::copies::lib::__utility::swap::{swap___policy_storage, swap_const___policy_ptr};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_ThreadRunnerBase;
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::__invoke_r_void_Lambda_ref_i32;
use crate::test_::benchmarks::cpp::copies::lib::__utility::swap::swap_fn;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Benchmark;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner_DoNIterations_Lambda;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___maybe_derive_from_unary_function_fn_9001e {
    pub _empty: u8,
}

impl __function___maybe_derive_from_unary_function_fn_9001e {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___maybe_derive_from_unary_function_fn_f8f1b {
    pub _empty: u8,
}

impl __function___maybe_derive_from_unary_function_fn_f8f1b {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

pub unsafe fn __is_null_Lambda(p1: *const BenchmarkRunner_DoNIterations_Lambda) -> bool { false }

// True if _Fun can safely be held in __policy_storage.__small.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __use_small_storage_Lambda {
    pub _empty: u8,
}

impl __policy {
    // Returns a pointer to a static policy object suitable for the functor
    // type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_19f7c() -> *const Self { __policy___create_Lambda___policy.p() }
}

pub static __policy___create_Lambda___policy: rt::Const<__policy> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_8bc50 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, i32) -> unique_ptr_ThreadRunnerBase>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_9cd21 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut Benchmark)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_2c0bc {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *const State)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_f379c {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, i32)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl __function___policy_func_fn_8bc50 {
    #[inline]
    pub unsafe fn __empty_func(p1: *const __policy_storage, p2: i32) -> unique_ptr_ThreadRunnerBase {
        __Cr___throw_bad_function_call_d0da3()
    }
}

impl __function___policy_func_fn_2c0bc {
    #[inline]
    pub unsafe fn __empty_func(p1: *const __policy_storage, p2: *const State) { __Cr___throw_bad_function_call_d0da3() }
}

impl __function___policy_func_fn_f379c {
    #[inline]
    pub unsafe fn __call_func_Lambda(__buf: *const __policy_storage, __args: i32) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut BenchmarkRunner_DoNIterations_Lambda;
        __invoke_r_void_Lambda_ref_i32(func, __args);
    }
}

impl __function___policy_func_fn_8bc50 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }
}

impl __function___policy_func_fn_2c0bc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }
}

impl __function___policy_func_fn_f379c {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut BenchmarkRunner_DoNIterations_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null_Lambda(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda);
        (*this).__policy_ = __policy::__function___create_Lambda_367_19f7c();
        if (*(&mut rt::zeroed!(__use_small_storage_Lambda) as *mut __use_small_storage_Lambda as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut BenchmarkRunner_DoNIterations_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BenchmarkRunner_DoNIterations_Lambda>())
                    as *mut BenchmarkRunner_DoNIterations_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_2c0bc {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_89c6c(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_f379c {
    #[inline]
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_2c0bc {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_e11b1(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }
}

impl __function___policy_func_fn_8bc50 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_2c0bc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_f379c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_8bc50 {
    #[inline]
    pub unsafe fn op_assign___policy_func_fn_ref(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::op_assign(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
        (*__f).__func_ = None;
        this
    }
}

impl __function___policy_func_fn_2c0bc {
    #[inline]
    pub unsafe fn op_assign___policy_func_fn_ref(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::op_assign(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
        (*__f).__func_ = None;
        this
    }
}

impl __function___policy_func_fn_8bc50 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_2c0bc {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_8bc50 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: i32) -> unique_ptr_ThreadRunnerBase {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args)
    }
}

impl __function___policy_func_fn_9cd21 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Benchmark) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args);
    }
}

impl __function___policy_func_fn_2c0bc {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const State) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args);
    }
}

impl __function___policy_func_fn_f379c {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: i32) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args);
    }
}

impl __function___policy_func_fn_2c0bc {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        swap_fn(&raw mut (*this).__func_, &raw mut (*__f).__func_);
        swap_const___policy_ptr(&raw mut (*this).__policy_, &raw mut (*__f).__policy_);
        swap___policy_storage(&raw mut (*this).__buf_, &raw mut (*__f).__buf_);
    }
}

impl __function___policy_func_fn_8bc50 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*(*this).__policy_).__is_null }
}

impl __function___policy_func_fn_2c0bc {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*(*this).__policy_).__is_null }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_2f4cc {
    pub __f_: __function___policy_func_fn_8bc50,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_273c1 {
    pub __f_: __function___policy_func_fn_9cd21,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_77202 {
    pub __f_: __function___policy_func_fn_2c0bc,
}

impl rt::Destroy for __Cr_function_fn_77202 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_77202) { __Cr_function_fn_77202::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_25211 {
    pub __f_: __function___policy_func_fn_f379c,
}

impl rt::Destroy for __Cr_function_fn_25211 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_25211) { __Cr_function_fn_25211::dtor(this) }
}

impl __Cr_function_fn_2f4cc {
    #[inline]
    pub unsafe fn new() -> Self { Self { __f_: __function___policy_func_fn_8bc50::new() } }
}

impl __Cr_function_fn_77202 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __f_: __function___policy_func_fn_2c0bc::new() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_bb931(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_2c0bc::__function_new___policy_func_fn_ref_89c6c(&raw const (*p1).__f_),
        }
    }
}

impl __Cr_function_fn_25211 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_f379c::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_77202 {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_c3ba3(p1: *mut Self) -> Self {
        Self { __f_: __function___policy_func_fn_2c0bc::__function_new___policy_func_fn_ref_e11b1(&raw mut (*p1).__f_) }
    }
}

impl __Cr_function_fn_25211 {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: BenchmarkRunner_DoNIterations_Lambda) {
        __function___policy_func_fn_f379c::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_77202 {
    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_dc471(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_bb931(__f)).0, this);
        this
    }
}

impl __Cr_function_fn_2f4cc {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __f: *mut Self) -> *mut Self {
        __function___maybe_derive_from_unary_function_fn_9001e::op_assign(
            this as *mut __function___maybe_derive_from_unary_function_fn_9001e,
            *(__f as *mut __function___maybe_derive_from_unary_function_fn_9001e),
        );
        __function___policy_func_fn_8bc50::op_assign___policy_func_fn_ref(&raw mut (*this).__f_, &raw mut (*__f).__f_);
        this
    }
}

impl __Cr_function_fn_77202 {
    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_9676b(this: *mut Self, __f: *mut Self) -> *mut Self {
        __function___maybe_derive_from_unary_function_fn_f8f1b::op_assign(
            this as *mut __function___maybe_derive_from_unary_function_fn_f8f1b,
            *(__f as *mut __function___maybe_derive_from_unary_function_fn_f8f1b),
        );
        __function___policy_func_fn_2c0bc::op_assign___policy_func_fn_ref(&raw mut (*this).__f_, &raw mut (*__f).__f_);
        this
    }
}

impl __Cr_function_fn_2f4cc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_8bc50::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_77202 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_2c0bc::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_25211 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_f379c::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_77202 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __function___policy_func_fn_2c0bc::swap(&raw mut (*this).__f_, &raw mut (*__f).__f_);
    }
}

impl __Cr_function_fn_2f4cc {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __function___policy_func_fn_8bc50::to_bool(&raw const (*this).__f_)
    }
}

impl __Cr_function_fn_77202 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __function___policy_func_fn_2c0bc::to_bool(&raw const (*this).__f_)
    }
}

impl __Cr_function_fn_2f4cc {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: i32) -> unique_ptr_ThreadRunnerBase {
        __function___policy_func_fn_8bc50::call(&raw const (*this).__f_, __args)
    }
}

impl __Cr_function_fn_273c1 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Benchmark) {
        __function___policy_func_fn_9cd21::call(&raw const (*this).__f_, __args);
    }
}

impl __Cr_function_fn_77202 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const State) {
        __function___policy_func_fn_2c0bc::call(&raw const (*this).__f_, __args);
    }
}

impl __Cr_function_fn_25211 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: i32) {
        __function___policy_func_fn_f379c::call(&raw const (*this).__f_, __args);
    }
}

#[inline]
pub unsafe fn op_eq_void_State_ref(__f: *const __Cr_function_fn_77202, p2: *mut rt::c_void) -> bool {
    !__Cr_function_fn_77202::to_bool(__f)
}
