// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/unique_ptr.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports::__get_deleter;
use crate::lib::memory::{
    AllocationGuardFuncData, AllocationGuardManagedData, SharedPtrEmplaceVtable, __shared_ptr_emplace,
    __shared_weak_count, allocator, allocator_traits, unique_ptr,
};
use crate::lib::typeinfo::type_info;
use crate::src::wasm::c_api::{
    FuncData, FuncDataKind, ManagedData, StoreImpl, wasm_config_t, wasm_exporttype_t, wasm_extern_t, wasm_externtype_t,
    wasm_frame_t, wasm_functype_t, wasm_globaltype_t, wasm_importtype_t, wasm_memorytype_t, wasm_ref_t,
    wasm_tabletype_t, wasm_trap_t, wasm_valtype_t,
};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, ExportType, Extern, ExternType, Foreign, Frame, Func, FuncType, Global, GlobalType, ImportType,
    Instance, Memory, MemoryType, Module, Ref, Shared, Store, Table, TableType, Trap, ValType, destroyer,
};
use rt::{Place as _, Ptr, Text as _};

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
impl rt::Destroy for AllocationGuardFuncData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardFuncData) { AllocationGuardFuncData::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardManagedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardManagedData) { AllocationGuardManagedData::destroy(&*this) }
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_func_data(__loc: Ptr<FuncData>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_managed_data(__loc: Ptr<ManagedData>) { __loc.destroy(); }

impl __shared_ptr_emplace<FuncData> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<FuncData>,
        __args: Ptr<Store>,
        __args_2: Ptr<FuncType>,
        __args_3: FuncDataKind,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_FUNC_DATA_VTABLE));
        allocator_traits::<allocator<FuncData>>::construct_with_3_args(
            allocator::<FuncData> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
            __args_3,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __shared_ptr_emplace<ManagedData> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<ManagedData>,
        __args: Ptr<rt::c_void>,
        __args_2: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_MANAGED_DATA_VTABLE));
        allocator_traits::<allocator<ManagedData>>::construct_with_2_args_ref::<
            _,
            _,
            _,
            Option<unsafe fn(*mut rt::c_void)>,
        >(allocator::<ManagedData> { _empty: 0, _of: PhantomData }, self.__get_elem(), __args, __args_2);
    }
}

unsafe extern "C" fn shared_ptr_emplace_func_data_vtable_destroy(p0: *mut __shared_ptr_emplace<FuncData>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_func_data_vtable_delete(p0: *mut __shared_ptr_emplace<FuncData>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_func_data_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<FuncData>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_func_data_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<FuncData>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_func_data_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<FuncData>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_FUNC_DATA_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<FuncData>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<FuncData> {
            destroy: shared_ptr_emplace_func_data_vtable_destroy,
            delete: shared_ptr_emplace_func_data_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_func_data_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_func_data_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_func_data_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_managed_data_vtable_destroy(p0: *mut __shared_ptr_emplace<ManagedData>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_managed_data_vtable_delete(p0: *mut __shared_ptr_emplace<ManagedData>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_managed_data_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<ManagedData>,
) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_managed_data_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<ManagedData>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_managed_data_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<ManagedData>,
) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_MANAGED_DATA_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<ManagedData>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<ManagedData> {
            destroy: shared_ptr_emplace_managed_data_vtable_destroy,
            delete: shared_ptr_emplace_managed_data_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_managed_data_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_managed_data_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_managed_data_vtable___on_zero_shared_weak,
        },
    },));

impl rt::Destroy for unique_ptr<Config, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Config, destroyer>) {
        unique_ptr::<Config, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Engine, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Engine, destroyer>) {
        unique_ptr::<Engine, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExportType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExportType, destroyer>) {
        unique_ptr::<ExportType, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Extern, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Extern, destroyer>) {
        unique_ptr::<Extern, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExternType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternType, destroyer>) {
        unique_ptr::<ExternType, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Foreign, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Foreign, destroyer>) {
        unique_ptr::<Foreign, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Frame, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Frame, destroyer>) {
        unique_ptr::<Frame, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Func, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Func, destroyer>) {
        unique_ptr::<Func, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FuncType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FuncType, destroyer>) {
        unique_ptr::<FuncType, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Global, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Global, destroyer>) {
        unique_ptr::<Global, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<GlobalType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GlobalType, destroyer>) {
        unique_ptr::<GlobalType, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ImportType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ImportType, destroyer>) {
        unique_ptr::<ImportType, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Instance, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Instance, destroyer>) {
        unique_ptr::<Instance, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Memory, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Memory, destroyer>) {
        unique_ptr::<Memory, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MemoryType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryType, destroyer>) {
        unique_ptr::<MemoryType, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Module, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Module, destroyer>) {
        unique_ptr::<Module, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Ref, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Ref, destroyer>) {
        unique_ptr::<Ref, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Shared, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Shared, destroyer>) {
        unique_ptr::<Shared, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Store, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Store, destroyer>) {
        unique_ptr::<Store, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StoreImpl, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StoreImpl, destroyer>) {
        unique_ptr::<StoreImpl, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Table, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Table, destroyer>) {
        unique_ptr::<Table, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TableType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TableType, destroyer>) {
        unique_ptr::<TableType, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Trap, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Trap, destroyer>) {
        unique_ptr::<Trap, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ValType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ValType, destroyer>) {
        unique_ptr::<ValType, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_config_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_config_t, destroyer>) {
        unique_ptr::<wasm_config_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_exporttype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_exporttype_t, destroyer>) {
        unique_ptr::<wasm_exporttype_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_extern_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_extern_t, destroyer>) {
        unique_ptr::<wasm_extern_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_externtype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_externtype_t, destroyer>) {
        unique_ptr::<wasm_externtype_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_frame_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_frame_t, destroyer>) {
        unique_ptr::<wasm_frame_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_functype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_functype_t, destroyer>) {
        unique_ptr::<wasm_functype_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_globaltype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_globaltype_t, destroyer>) {
        unique_ptr::<wasm_globaltype_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_importtype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_importtype_t, destroyer>) {
        unique_ptr::<wasm_importtype_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_memorytype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_memorytype_t, destroyer>) {
        unique_ptr::<wasm_memorytype_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_ref_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_ref_t, destroyer>) {
        unique_ptr::<wasm_ref_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_tabletype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_tabletype_t, destroyer>) {
        unique_ptr::<wasm_tabletype_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_trap_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_trap_t, destroyer>) {
        unique_ptr::<wasm_trap_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<wasm_valtype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_valtype_t, destroyer>) {
        unique_ptr::<wasm_valtype_t, destroyer>::destroy::<(), (), (), ()>(&*this)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/src/wasm/copies/lib/memory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
