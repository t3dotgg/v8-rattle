// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/wasm-api-test.h

use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, unique_ptr_AccountingAllocator, unique_ptr_Zone};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{ValueType, kWasmI32};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::kExprEnd;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::__memory::unique_ptr::{make_unique_AccountingAllocator_0, make_unique_Zone_0};
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, Extern, Func, FuncType, Global, Instance, Memory, Module, Store, Table, Trap, ValType, destroyer,
    val_kind, vec, vec_unique_ptr_Extern_destroyer, vec_unique_ptr_ValType_destroyer,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest {
    pub base: Test,
    pub engine_: __Cr_unique_ptr_3dab3<Engine, destroyer>,
    pub allocator_: unique_ptr_AccountingAllocator,
    pub zone_: unique_ptr_Zone,
    pub wire_bytes_: ZoneBuffer,
    pub builder_: *mut WasmModuleBuilder,
    pub store_: __Cr_unique_ptr_3dab3<Store, destroyer>,
    pub module_: __Cr_unique_ptr_3dab3<Module, destroyer>,
    pub instance_: __Cr_unique_ptr_3dab3<Instance, destroyer>,
    pub exports_: vec_unique_ptr_Extern_destroyer,
    pub binary_: vec<i8>,
    pub cpp_i_i_sig_: __Cr_unique_ptr_3dab3<FuncType, destroyer>,
    pub wasm_i_i_sig_types_: [ValueType; 2],
    pub wasm_i_i_sig_: Signature<ValueType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest),
    pub delete: unsafe fn(*mut WasmCapiTest),
    pub SetUp: unsafe fn(*mut WasmCapiTest),
    pub TearDown: unsafe fn(*mut WasmCapiTest),
    pub TestBody: unsafe fn(*mut WasmCapiTest),
    pub Setup: unsafe fn(*mut WasmCapiTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTest_vtable {
        destroy: WasmCapiTest::dtor,
        delete: |p0| unsafe {
            WasmCapiTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCapiTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const WasmCapiTest_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_3dab3::<FuncType, destroyer>::__Cr_dtor_2f47f(&raw mut (*this).cpp_i_i_sig_);
        vec::<i8>::wasm_dtor_2bfef(&raw mut (*this).binary_);
        vec_unique_ptr_Extern_destroyer::wasm_dtor_19993(&raw mut (*this).exports_);
        __Cr_unique_ptr_3dab3::<Instance, destroyer>::__Cr_dtor_7e7ca(&raw mut (*this).instance_);
        __Cr_unique_ptr_3dab3::<Module, destroyer>::__Cr_dtor_3616e(&raw mut (*this).module_);
        __Cr_unique_ptr_3dab3::<Store, destroyer>::__Cr_dtor_be83e(&raw mut (*this).store_);
        unique_ptr_Zone::__Cr_dtor_d2cf9(&raw mut (*this).zone_);
        unique_ptr_AccountingAllocator::__Cr_dtor_f6c27(&raw mut (*this).allocator_);
        __Cr_unique_ptr_3dab3::<Engine, destroyer>::__Cr_dtor_ff24c(&raw mut (*this).engine_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WasmCapiTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).engine_ = { Engine::make(&mut rt::scoped(Config::make()).0) };
        (*this).allocator_ = make_unique_AccountingAllocator_0();
        (*this).zone_ = make_unique_Zone_0((*this).allocator_.get(), c"WasmCapiTest".as_ptr());
        (*this).wire_bytes_ = ZoneBuffer::new((*this).zone_.get(), ZoneBuffer::kInitialSize);
        (*this).builder_ = Zone::New_WasmModuleBuilder((*this).zone_.op_arrow(), (*this).zone_.get());
        (*this).store_ = __Cr_unique_ptr_3dab3::<Store, destroyer>::new_157();
        (*this).module_ = __Cr_unique_ptr_3dab3::<Module, destroyer>::new_157();
        (*this).instance_ = __Cr_unique_ptr_3dab3::<Instance, destroyer>::new_157();
        vec_unique_ptr_Extern_destroyer::wasm_make_096d5(&raw mut (*this).exports_);
        vec::<i8>::wasm_make_3f50f(&raw mut (*this).binary_);
        (*this).cpp_i_i_sig_ = __Cr_unique_ptr_3dab3::<FuncType, destroyer>::new_157();
        (*this).wasm_i_i_sig_types_ = [kWasmI32.to_ValueType(), kWasmI32.to_ValueType()];
        (*this).wasm_i_i_sig_ =
            Signature::<ValueType>::new(1, 1, &raw mut (*this).wasm_i_i_sig_types_ as *const ValueType);
        __Cr_unique_ptr_3dab3::<Store, destroyer>::op_assign_unique_ptr_Store_destroyer_ref(
            &raw mut (*this).store_,
            &mut rt::scoped(Store::make((*this).engine_.get())).0,
        );
        {
            rt::temp!(t_3, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_4, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_5, __Cr_unique_ptr_3dab3<FuncType, destroyer>);
            vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_1.p(), {
                *t_3.p() = ValType::make(val_kind::I32);
                t_3.live()
            });
            *t_5.p() = FuncType::make(t_1.live(), {
                vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_2.p(), {
                    *t_4.p() = ValType::make(val_kind::I32);
                    t_4.live()
                });
                t_2.live()
            });
            __Cr_unique_ptr_3dab3::<FuncType, destroyer>::op_assign_unique_ptr_FuncType_destroyer_ref(
                &raw mut (*this).cpp_i_i_sig_,
                t_5.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn Validate(this: *mut Self) -> bool {
        if vec::<i8>::size(&raw const (*this).binary_) == 0 {
            WasmModuleBuilder::WriteTo((*this).builder_, &raw mut (*this).wire_bytes_);
            let size = rt::ptr_diff(
                ZoneBuffer::end(&raw const (*this).wire_bytes_),
                ZoneBuffer::begin(&raw const (*this).wire_bytes_),
            ) as usize;
            {
                rt::temp!(t_1, vec<i8>);
                vec::<i8>::make_usize_T(t_1.p(), size, ZoneBuffer::begin(&raw const (*this).wire_bytes_) as *mut i8);
                vec::<i8>::op_assign_Name_ref(&raw mut (*this).binary_, t_1.live());
            }
        }
        Module::validate((*this).store_.get(), &raw const (*this).binary_)
    }

    #[inline]
    pub unsafe fn Compile(this: *mut Self) {
        if vec::<i8>::size(&raw const (*this).binary_) == 0 {
            WasmModuleBuilder::WriteTo((*this).builder_, &raw mut (*this).wire_bytes_);
            let size = rt::ptr_diff(
                ZoneBuffer::end(&raw const (*this).wire_bytes_),
                ZoneBuffer::begin(&raw const (*this).wire_bytes_),
            ) as usize;
            {
                rt::temp!(t_1, vec<i8>);
                vec::<i8>::make_usize_T(t_1.p(), size, ZoneBuffer::begin(&raw const (*this).wire_bytes_) as *mut i8);
                vec::<i8>::op_assign_Name_ref(&raw mut (*this).binary_, t_1.live());
            }
        }
        __Cr_unique_ptr_3dab3::<Module, destroyer>::op_assign_unique_ptr_Module_destroyer_ref(
            &raw mut (*this).module_,
            &mut rt::scoped(Module::make((*this).store_.get(), &raw const (*this).binary_)).0,
        );
    }

    #[inline]
    pub unsafe fn Instantiate(this: *mut Self, imports: *mut vec<*mut Extern>) {
        Self::Compile(this);
        __Cr_unique_ptr_3dab3::<Instance, destroyer>::op_assign_unique_ptr_Instance_destroyer_ref(
            &raw mut (*this).instance_,
            &mut rt::scoped(Instance::make(
                (*this).store_.get(),
                (*this).module_.get(),
                imports,
                std::ptr::null_mut::<__Cr_unique_ptr_3dab3<Trap, destroyer>>(),
            ))
            .0,
        );
        {
            rt::temp!(t_1, vec_unique_ptr_Extern_destroyer);
            Instance::exports(t_1.p(), (*this).instance_.op_arrow());
            vec_unique_ptr_Extern_destroyer::op_assign(&raw mut (*this).exports_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn AddExportedFunction(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        code: *mut u8,
        code_size: usize,
        sig: *mut Signature<ValueType>,
    ) {
        let fun = WasmModuleBuilder::AddFunction(Self::builder(this), sig);
        WasmFunctionBuilder::EmitCode_u8_ptr(fun, code, code_size as u32);
        WasmFunctionBuilder::Emit(fun, kExprEnd);
        WasmModuleBuilder::AddExport(Self::builder(this), name, fun);
    }

    #[inline]
    pub unsafe fn AddFunction(this: *mut Self, code: *mut u8, code_size: usize, sig: *mut Signature<ValueType>) {
        let fun = WasmModuleBuilder::AddFunction(Self::builder(this), sig);
        WasmFunctionBuilder::EmitCode_u8_ptr(fun, code, code_size as u32);
        WasmFunctionBuilder::Emit(fun, kExprEnd);
    }

    #[inline]
    pub unsafe fn GetExportedFunction(this: *mut Self, index: usize) -> *mut Func {
        let exported =
            (*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(&raw mut (*this).exports_, index)).get();
        let func = Extern::func(exported);
        func
    }

    #[inline]
    pub unsafe fn GetExportedGlobal(this: *mut Self, index: usize) -> *mut Global {
        let exported =
            (*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(&raw mut (*this).exports_, index)).get();
        let global = Extern::global(exported);
        global
    }

    #[inline]
    pub unsafe fn GetExportedMemory(this: *mut Self, index: usize) -> *mut Memory {
        let exported =
            (*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(&raw mut (*this).exports_, index)).get();
        let memory = Extern::memory(exported);
        memory
    }

    #[inline]
    pub unsafe fn GetExportedTable(this: *mut Self, index: usize) -> *mut Table {
        let exported =
            (*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(&raw mut (*this).exports_, index)).get();
        let table = Extern::table(exported);
        table
    }

    #[inline]
    pub unsafe fn ResetModule(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<Module, destroyer>::reset_Module_ptr(
            &raw mut (*this).module_,
            std::ptr::null_mut::<Module>(),
        );
    }

    #[inline]
    pub unsafe fn Shutdown(this: *mut Self) {
        vec_unique_ptr_Extern_destroyer::reset(&raw mut (*this).exports_);
        __Cr_unique_ptr_3dab3::<Instance, destroyer>::reset_Instance_ptr(
            &raw mut (*this).instance_,
            std::ptr::null_mut::<Instance>(),
        );
        __Cr_unique_ptr_3dab3::<Module, destroyer>::reset_Module_ptr(
            &raw mut (*this).module_,
            std::ptr::null_mut::<Module>(),
        );
        __Cr_unique_ptr_3dab3::<Store, destroyer>::reset_Store_ptr(
            &raw mut (*this).store_,
            std::ptr::null_mut::<Store>(),
        );
        (*this).builder_ = std::ptr::null_mut::<WasmModuleBuilder>();
        unique_ptr_Zone::reset_Zone_ptr(&raw mut (*this).zone_, std::ptr::null_mut::<Zone>());
        unique_ptr_AccountingAllocator::reset_AccountingAllocator_ptr(
            &raw mut (*this).allocator_,
            std::ptr::null_mut::<AccountingAllocator>(),
        );
        __Cr_unique_ptr_3dab3::<Engine, destroyer>::reset_Engine_ptr(
            &raw mut (*this).engine_,
            std::ptr::null_mut::<Engine>(),
        );
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut WasmModuleBuilder { (*this).builder_ }

    #[inline]
    pub unsafe fn engine(this: *mut Self) -> *mut Engine { (*this).engine_.get() }

    #[inline]
    pub unsafe fn store(this: *mut Self) -> *mut Store { (*this).store_.get() }

    #[inline]
    pub unsafe fn module(this: *mut Self) -> *mut Module { (*this).module_.get() }

    #[inline]
    pub unsafe fn instance(this: *mut Self) -> *mut Instance { (*this).instance_.get() }

    #[inline]
    pub unsafe fn exports(this: *mut Self) -> *const vec_unique_ptr_Extern_destroyer { &raw const (*this).exports_ }

    #[inline]
    pub unsafe fn wire_bytes(this: *mut Self) -> base_Vector_d161b<u8> {
        VectorOf_ZoneBuffer_ref(&raw mut (*this).wire_bytes_).to_Vector_const_u8_u8()
    }

    #[inline]
    pub unsafe fn wasm_i_i_sig(this: *mut Self) -> *mut Signature<ValueType> { &raw mut (*this).wasm_i_i_sig_ }

    #[inline]
    pub unsafe fn cpp_i_i_sig(this: *mut Self) -> *mut FuncType { (*this).cpp_i_i_sig_.get() }
}
