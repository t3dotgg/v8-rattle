// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/wasm-api-test.h

use crate::lib::string_view::string_view;
use crate::src::base::vector::Vector_const_u8;
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Zone;
use crate::src::wasm::value_type::{ValueType, kWasmI32};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::kExprEnd;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    make_unique_AccountingAllocator_0, make_unique_Zone_89dc, unique_ptr_AccountingAllocator,
    unique_ptr_Engine_destroyer, unique_ptr_FuncType_destroyer, unique_ptr_Instance_destroyer,
    unique_ptr_Module_destroyer, unique_ptr_Store_destroyer, unique_ptr_Trap_destroyer, unique_ptr_ValType_destroyer,
};
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, Extern, Func, FuncType, Global, Instance, Memory, Module, Name, Store, Table, ValType, val_kind,
    vec_Extern_ptr, vec_unique_ptr_Extern_destroyer, vec_unique_ptr_ValType_destroyer,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest {
    pub base: Test,
    pub engine_: unique_ptr_Engine_destroyer,
    pub allocator_: unique_ptr_AccountingAllocator,
    pub zone_: unique_ptr_Zone,
    pub wire_bytes_: ZoneBuffer,
    pub builder_: *mut WasmModuleBuilder,
    pub store_: unique_ptr_Store_destroyer,
    pub module_: unique_ptr_Module_destroyer,
    pub instance_: unique_ptr_Instance_destroyer,
    pub exports_: vec_unique_ptr_Extern_destroyer,
    pub binary_: Name,
    pub cpp_i_i_sig_: unique_ptr_FuncType_destroyer,
    pub wasm_i_i_sig_types_: [ValueType; 2],
    pub wasm_i_i_sig_: FunctionSig,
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
        unique_ptr_FuncType_destroyer::dtor(&raw mut (*this).cpp_i_i_sig_);
        Name::dtor(&raw mut (*this).binary_);
        vec_unique_ptr_Extern_destroyer::dtor(&raw mut (*this).exports_);
        unique_ptr_Instance_destroyer::dtor(&raw mut (*this).instance_);
        unique_ptr_Module_destroyer::dtor(&raw mut (*this).module_);
        unique_ptr_Store_destroyer::dtor(&raw mut (*this).store_);
        unique_ptr_Zone::dtor(&raw mut (*this).zone_);
        unique_ptr_AccountingAllocator::dtor(&raw mut (*this).allocator_);
        unique_ptr_Engine_destroyer::dtor(&raw mut (*this).engine_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WasmCapiTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).engine_ = { Engine::make(&mut rt::scoped(Config::make()).0) };
        (*this).allocator_ = make_unique_AccountingAllocator_0();
        (*this).zone_ = make_unique_Zone_89dc((*this).allocator_.get(), c"WasmCapiTest".as_ptr() as *const [i8; 13]);
        (*this).wire_bytes_ = ZoneBuffer::new((*this).zone_.get(), ZoneBuffer::kInitialSize);
        (*this).builder_ = Zone::New_WasmModuleBuilder_Zone_ptr((*this).zone_.op_arrow(), &mut (*this).zone_.get());
        (*this).store_ = unique_ptr_Store_destroyer::new_destroyer_0();
        (*this).module_ = unique_ptr_Module_destroyer::new_destroyer_0();
        (*this).instance_ = unique_ptr_Instance_destroyer::new_destroyer_0();
        vec_unique_ptr_Extern_destroyer::make(&raw mut (*this).exports_);
        Name::make(&raw mut (*this).binary_);
        (*this).cpp_i_i_sig_ = unique_ptr_FuncType_destroyer::new_destroyer_0();
        (*this).wasm_i_i_sig_types_ = [kWasmI32.to_ValueType(), kWasmI32.to_ValueType()];
        (*this).wasm_i_i_sig_ = FunctionSig::new(1, 1, &raw mut (*this).wasm_i_i_sig_types_ as *const ValueType);
        unique_ptr_Store_destroyer::op_assign(
            &raw mut (*this).store_,
            &mut rt::scoped(Store::make((*this).engine_.get())).0,
        );
        {
            rt::temp!(t_3, unique_ptr_ValType_destroyer);
            rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_4, unique_ptr_ValType_destroyer);
            rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_5, unique_ptr_FuncType_destroyer);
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
            unique_ptr_FuncType_destroyer::op_assign(&raw mut (*this).cpp_i_i_sig_, t_5.live());
        }
    }

    #[inline]
    pub unsafe fn Validate(this: *mut Self) -> bool {
        if Name::size(&raw const (*this).binary_) == 0 {
            WasmModuleBuilder::WriteTo((*this).builder_, &raw mut (*this).wire_bytes_);
            let size = rt::ptr_diff(
                ZoneBuffer::end(&raw const (*this).wire_bytes_),
                ZoneBuffer::begin(&raw const (*this).wire_bytes_),
            ) as usize;
            {
                rt::temp!(t_1, Name);
                Name::make_usize(t_1.p(), size, ZoneBuffer::begin(&raw const (*this).wire_bytes_) as *mut i8);
                Name::op_assign(&raw mut (*this).binary_, t_1.live());
            }
        }
        Module::validate((*this).store_.get(), &raw const (*this).binary_)
    }

    #[inline]
    pub unsafe fn Compile(this: *mut Self) {
        if Name::size(&raw const (*this).binary_) == 0 {
            WasmModuleBuilder::WriteTo((*this).builder_, &raw mut (*this).wire_bytes_);
            let size = rt::ptr_diff(
                ZoneBuffer::end(&raw const (*this).wire_bytes_),
                ZoneBuffer::begin(&raw const (*this).wire_bytes_),
            ) as usize;
            {
                rt::temp!(t_1, Name);
                Name::make_usize(t_1.p(), size, ZoneBuffer::begin(&raw const (*this).wire_bytes_) as *mut i8);
                Name::op_assign(&raw mut (*this).binary_, t_1.live());
            }
        }
        unique_ptr_Module_destroyer::op_assign(
            &raw mut (*this).module_,
            &mut rt::scoped(Module::make((*this).store_.get(), &raw const (*this).binary_)).0,
        );
    }

    #[inline]
    pub unsafe fn Instantiate(this: *mut Self, imports: *mut vec_Extern_ptr) {
        Self::Compile(this);
        unique_ptr_Instance_destroyer::op_assign(
            &raw mut (*this).instance_,
            &mut rt::scoped(Instance::make(
                (*this).store_.get(),
                (*this).module_.get(),
                imports,
                std::ptr::null_mut::<unique_ptr_Trap_destroyer>(),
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
        name: string_view,
        code: *mut u8,
        code_size: usize,
        sig: *mut FunctionSig,
    ) {
        let fun = WasmModuleBuilder::AddFunction(Self::builder(this), sig);
        WasmFunctionBuilder::EmitCode_u8_ptr(fun, code, code_size as u32);
        WasmFunctionBuilder::Emit(fun, kExprEnd);
        WasmModuleBuilder::AddExport(Self::builder(this), name, fun);
    }

    #[inline]
    pub unsafe fn AddFunction(this: *mut Self, code: *mut u8, code_size: usize, sig: *mut FunctionSig) {
        let fun = WasmModuleBuilder::AddFunction(Self::builder(this), sig);
        WasmFunctionBuilder::EmitCode_u8_ptr(fun, code, code_size as u32);
        WasmFunctionBuilder::Emit(fun, kExprEnd);
    }

    #[inline]
    pub unsafe fn GetExportedFunction(this: *mut Self, index: usize) -> *mut Func {
        let exported: *mut Extern =
            (*vec_unique_ptr_Extern_destroyer::op_index(&raw mut (*this).exports_, index)).get();
        let func = Extern::func(exported);
        func
    }

    #[inline]
    pub unsafe fn GetExportedGlobal(this: *mut Self, index: usize) -> *mut Global {
        let exported: *mut Extern =
            (*vec_unique_ptr_Extern_destroyer::op_index(&raw mut (*this).exports_, index)).get();
        let global = Extern::global(exported);
        global
    }

    #[inline]
    pub unsafe fn GetExportedMemory(this: *mut Self, index: usize) -> *mut Memory {
        let exported: *mut Extern =
            (*vec_unique_ptr_Extern_destroyer::op_index(&raw mut (*this).exports_, index)).get();
        let memory = Extern::memory(exported);
        memory
    }

    #[inline]
    pub unsafe fn GetExportedTable(this: *mut Self, index: usize) -> *mut Table {
        let exported: *mut Extern =
            (*vec_unique_ptr_Extern_destroyer::op_index(&raw mut (*this).exports_, index)).get();
        let table = Extern::table(exported);
        table
    }

    #[inline]
    pub unsafe fn ResetModule(this: *mut Self) {
        unique_ptr_Module_destroyer::reset(&raw mut (*this).module_, std::ptr::null_mut::<Module>());
    }

    #[inline]
    pub unsafe fn Shutdown(this: *mut Self) {
        vec_unique_ptr_Extern_destroyer::reset(&raw mut (*this).exports_);
        unique_ptr_Instance_destroyer::reset(&raw mut (*this).instance_, std::ptr::null_mut::<Instance>());
        unique_ptr_Module_destroyer::reset(&raw mut (*this).module_, std::ptr::null_mut::<Module>());
        unique_ptr_Store_destroyer::reset(&raw mut (*this).store_, std::ptr::null_mut::<Store>());
        (*this).builder_ = std::ptr::null_mut::<WasmModuleBuilder>();
        unique_ptr_Zone::reset(&raw mut (*this).zone_, std::ptr::null_mut::<Zone>());
        unique_ptr_AccountingAllocator::reset(&raw mut (*this).allocator_, std::ptr::null_mut::<AccountingAllocator>());
        unique_ptr_Engine_destroyer::reset(&raw mut (*this).engine_, std::ptr::null_mut::<Engine>());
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
    pub unsafe fn wire_bytes(this: *mut Self) -> Vector_const_u8 {
        VectorOf_ZoneBuffer_ref(&raw mut (*this).wire_bytes_).to_Vector_const_u8_u8()
    }

    #[inline]
    pub unsafe fn wasm_i_i_sig(this: *mut Self) -> *mut FunctionSig { &raw mut (*this).wasm_i_i_sig_ }

    #[inline]
    pub unsafe fn cpp_i_i_sig(this: *mut Self) -> *mut FuncType { (*this).cpp_i_i_sig_.get() }
}
