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

use crate::imports::__libcpp_verbose_abort_ade8d;
use crate::lib::__exception::exception::exception;
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_61473,
    __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_f5b50, __invoke_r_void_Lambda_ref,
};
use crate::lib::typeinfo::type_info;
use crate::src::base::once::CallOnce_void_ptr_Lambda;
use crate::src::base::platform::platform_linux::{
    FindEnclosingMapping_Lambda, GetSharedLibraryAddresses_Lambda, MemoryRegion,
};
#[cfg(feature = "torque_base")]
use crate::imports::{__Cr_dtor_577b3, bad_function_call_VTABLE};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::builtin::void_TYPE_INFO;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_function_call {
    pub base: exception,
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for bad_function_call {
    #[inline(always)]
    unsafe fn destroy(this: *mut bad_function_call) { __Cr_dtor_577b3(this) }
}

impl bad_function_call {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: exception::new() };
        this.base.vptr = (bad_function_call_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        this
    }
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___throw_bad_function_call_60a50() -> ! {
    let thrown_1 = rt::exception::<bad_function_call>();
    *thrown_1 = bad_function_call::new();
    rt::throw(thrown_1, &[rt::Kind(c"NSt4__Cr17bad_function_callE", 0), rt::Kind(c"St9exception", 0)]);
    rt::uncaught()
}

#[inline]
pub unsafe fn __Cr___throw_bad_function_call_d0da3() -> ! {
    __libcpp_verbose_abort_ade8d(c"bad_function_call was thrown in -fno-exceptions mode".as_ptr())
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_337ea(p1: *const CallOnce_void_ptr_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_eb828(p1: *const FindEnclosingMapping_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_276d6(p1: *const GetSharedLibraryAddresses_Lambda) -> bool {
    false
}

// Storage for a functor object, to be used with __policy to manage copy and
// destruction.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __policy_storage {
    pub __small: [i8; 16],
}

impl __policy_storage {
    #[inline(always)]
    pub unsafe fn __large(&self) -> *mut *mut rt::c_void { &raw const *self as *mut *mut rt::c_void }
}

// True if _Fun can safely be held in __policy_storage.__small.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_36f07 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_0051a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_b9750 {
    pub _empty: u8,
}

// Policy contains information about how to copy, destroy, and move the
// underlying functor. You can think of it as a vtable of sorts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __policy {
    // Used to copy or destroy __large values. null for trivial objects.
    pub __clone: Option<unsafe extern "C" fn(*const rt::c_void) -> *mut rt::c_void>,
    pub __destroy: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    // True if this is the null policy (no value).
    pub __is_null: bool,
    // The target type. May be null if RTTI is disabled.
    pub __type_info: *const type_info,
}

impl __policy {
    // Returns a pointer to a static policy object suitable for the functor
    // type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_d730e() -> *const Self {
        __function___policy___create_Lambda___policy_369_5e009.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_e77e7() -> *const Self {
        __function___policy___create_Lambda___policy_369_df86d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_7f2e1() -> *const Self {
        __function___policy___create_Lambda___policy_369_40317.p()
    }
}

pub static __function___policy___create_Lambda___policy_369_5e009: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_40317: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_df86d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

impl __policy {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __function___create_empty_3616a() -> *const Self {
        __function___policy___create_empty___policy_396_0f870.p()
    }

    #[inline]
    pub unsafe fn __function___create_empty_0c0a7() -> *const Self {
        __function___policy___create_empty___policy_396_280bc.p()
    }
}

#[cfg(feature = "torque_base")]
pub static __function___policy___create_empty___policy_396_0f870: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: true,
    __type_info: void_TYPE_INFO.p() as *const type_info,
});

pub static __function___policy___create_empty___policy_396_280bc: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: true,
    __type_info: std::ptr::null::<type_info>(),
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_d59a6 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *const MemoryRegion) -> bool>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_0d5fa {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_fc1b2 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, usize, usize)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl __function___policy_func_fn_fc1b2 {
    #[inline]
    pub unsafe fn __empty_func(p1: *const __policy_storage, p2: usize, p3: usize) {
        __Cr___throw_bad_function_call_d0da3()
    }
}

impl __function___policy_func_fn_d59a6 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_MemoryRegion_ref_450_d04ad(
        __buf: *const __policy_storage,
        __args: *const MemoryRegion,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FindEnclosingMapping_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_f5b50(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_MemoryRegion_ref_450_6bc60(
        __buf: *const __policy_storage,
        __args: *const MemoryRegion,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetSharedLibraryAddresses_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_61473(func, __args)
    }
}

impl __function___policy_func_fn_0d5fa {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_7feeb(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallOnce_void_ptr_Lambda;
        __invoke_r_void_Lambda_ref(func);
    }
}

impl __function___policy_func_fn_fc1b2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }
}

impl __function___policy_func_fn_d59a6 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b1e80(
        this: *mut Self,
        __f: *mut FindEnclosingMapping_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_eb828(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_MemoryRegion_ref_450_d04ad);
        (*this).__policy_ = __policy::__function___create_Lambda_367_e77e7();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_0051a)
            as *mut __function___use_small_storage_Lambda_0051a as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut FindEnclosingMapping_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<FindEnclosingMapping_Lambda>()) as *mut FindEnclosingMapping_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_dea15(
        this: *mut Self,
        __f: *mut GetSharedLibraryAddresses_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_276d6(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_MemoryRegion_ref_450_6bc60);
        (*this).__policy_ = __policy::__function___create_Lambda_367_7f2e1();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_b9750)
            as *mut __function___use_small_storage_Lambda_b9750 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut GetSharedLibraryAddresses_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<GetSharedLibraryAddresses_Lambda>());
        }
    }
}

impl __function___policy_func_fn_0d5fa {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6fbfc(this: *mut Self, __f: *mut CallOnce_void_ptr_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_337ea(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_7feeb);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d730e();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_36f07)
            as *mut __function___use_small_storage_Lambda_36f07 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CallOnce_void_ptr_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CallOnce_void_ptr_Lambda>()) as *mut CallOnce_void_ptr_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_d59a6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_0d5fa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_fc1b2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_d59a6 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const MemoryRegion) -> bool {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args)
    }
}

impl __function___policy_func_fn_0d5fa {
    #[inline]
    pub unsafe fn call(this: *const Self) { rt::known((*this).__func_)(&raw const (*this).__buf_); }
}

impl __function___policy_func_fn_fc1b2 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: usize, __args_2: usize) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*(*this).__policy_).__is_null }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_90b4d {
    pub __f_: __function___policy_func_fn_d59a6,
}

impl rt::Destroy for __Cr_function_fn_90b4d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_90b4d) { __Cr_function_fn_90b4d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_d0930 {
    pub __f_: __function___policy_func_fn_0d5fa,
}

impl rt::Destroy for __Cr_function_fn_d0930 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_d0930) { __Cr_function_fn_d0930::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_bc47d {
    pub __f_: __function___policy_func_fn_fc1b2,
}

impl __Cr_function_fn_bc47d {
    #[inline]
    pub unsafe fn new() -> Self { Self { __f_: __function___policy_func_fn_fc1b2::new() } }
}

impl __Cr_function_fn_90b4d {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a0c73(this: *mut Self, mut __f: FindEnclosingMapping_Lambda) {
        __function___policy_func_fn_d59a6::__function_ctor_Lambda_0_Lambda_ref_460_b1e80(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1ccdb(this: *mut Self, mut __f: GetSharedLibraryAddresses_Lambda) {
        __function___policy_func_fn_d59a6::__function_ctor_Lambda_0_Lambda_ref_460_dea15(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_22cf9(this: *mut Self, mut __f: CallOnce_void_ptr_Lambda) {
        __function___policy_func_fn_0d5fa::__function_ctor_Lambda_0_Lambda_ref_460_6fbfc(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_90b4d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_d59a6::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_0d5fa::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_bc47d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_fc1b2::dtor(&raw mut (*this).__f_); }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __function___policy_func_fn_fc1b2::to_bool(&raw const (*this).__f_)
    }
}

impl __Cr_function_fn_90b4d {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const MemoryRegion) -> bool {
        __function___policy_func_fn_d59a6::call(&raw const (*this).__f_, __args)
    }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn call(this: *const Self) { __function___policy_func_fn_0d5fa::call(&raw const (*this).__f_); }
}

impl __Cr_function_fn_bc47d {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: usize, __args_2: usize) {
        __function___policy_func_fn_fc1b2::call(&raw const (*this).__f_, __args, __args_2);
    }
}
