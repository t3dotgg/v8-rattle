// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/wasm-api-test.h

use crate::lib::memory::{default_delete, make_unique_2, unique_ptr};
use crate::lib::string_view::string_view;
use crate::src::base::vector::{ConstVector, Vector, vector_of_ref};
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::value_type::{ValueType, WASM_I32};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::EXPR_END;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::wasm_api_tests::copies::lib::memory::make_unique;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, Extern, Func, FuncType, Global, Instance, Memory, Module, Name, Store, Table, Trap, ValKind,
    ValType, destroyer, vec,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest {
    pub base: Test,
    pub engine: unique_ptr<Engine, destroyer>,
    pub allocator: unique_ptr<AccountingAllocator, default_delete<AccountingAllocator>>,
    pub zone: unique_ptr<Zone, default_delete<Zone>>,
    pub wire_bytes: ZoneBuffer,
    pub builder: *mut WasmModuleBuilder,
    pub store: unique_ptr<Store, destroyer>,
    pub module: unique_ptr<Module, destroyer>,
    pub instance: unique_ptr<Instance, destroyer>,
    pub exports: vec<unique_ptr<Extern, destroyer>>,
    pub binary: Name,
    pub cpp_i_i_sig: unique_ptr<FuncType, destroyer>,
    pub wasm_i_i_sig_types: [ValueType; 2],
    pub wasm_i_i_sig: FunctionSig,
}

impl WasmCapiTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(WASM_CAPI_TEST_VTABLE);
        unique_ptr::<FuncType, destroyer>::destroy::<(), (), ()>(&raw mut (*this).cpp_i_i_sig);
        Name::destroy_2(&raw mut (*this).binary);
        vec::<unique_ptr<Extern, destroyer>>::destroy(&raw mut (*this).exports);
        unique_ptr::<Instance, destroyer>::destroy::<(), (), ()>(&raw mut (*this).instance);
        unique_ptr::<Module, destroyer>::destroy::<(), (), ()>(&raw mut (*this).module);
        unique_ptr::<Store, destroyer>::destroy::<(), (), ()>(&raw mut (*this).store);
        unique_ptr::<Zone, default_delete<Zone>>::destroy_2::<()>(&raw mut (*this).zone);
        unique_ptr::<AccountingAllocator, default_delete<AccountingAllocator>>::destroy::<(), (), ()>(
            &raw mut (*this).allocator,
        );
        unique_ptr::<Engine, destroyer>::destroy::<(), (), ()>(&raw mut (*this).engine);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WASM_CAPI_TEST_VTABLE);
        (*this).engine = { Engine::make(&mut rt::scoped(Config::make()).0) };
        (*this).allocator = make_unique_2::<AccountingAllocator>();
        (*this).zone = make_unique((*this).allocator.get(), c"WasmCapiTest".as_ptr());
        (*this).wire_bytes = ZoneBuffer::new((*this).zone.get(), ZoneBuffer::INITIAL_SIZE);
        (*this).builder = Zone::make_zone::<WasmModuleBuilder>((*this).zone.arrow(), (*this).zone.get());
        (*this).store = unique_ptr::<Store, destroyer>::new();
        (*this).module = unique_ptr::<Module, destroyer>::new();
        (*this).instance = unique_ptr::<Instance, destroyer>::new();
        vec::<unique_ptr<Extern, destroyer>>::make(&raw mut (*this).exports);
        Name::make(&raw mut (*this).binary);
        (*this).cpp_i_i_sig = unique_ptr::<FuncType, destroyer>::new();
        (*this).wasm_i_i_sig_types = [WASM_I32.to_value_type(), WASM_I32.to_value_type()];
        (*this).wasm_i_i_sig = FunctionSig::new(1, 1, &raw mut (*this).wasm_i_i_sig_types as *const ValueType);
        unique_ptr::<Store, destroyer>::assign_move::<(), (), ()>(
            &raw mut (*this).store,
            &mut rt::scoped(Store::make((*this).engine.get())).0,
        );
        {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            rt::temp!(t_3, vec<unique_ptr<ValType, destroyer>>);
            rt::temp!(t_4, unique_ptr<ValType, destroyer>);
            rt::temp!(t_2, vec<unique_ptr<ValType, destroyer>>);
            rt::temp!(t_5, unique_ptr<FuncType, destroyer>);
            vec::<unique_ptr<ValType, destroyer>>::make_with_args(t_3.p(), {
                *t.p() = ValType::make(ValKind::I32);
                t.live()
            });
            *t_5.p() = FuncType::make(t_3.live(), {
                vec::<unique_ptr<ValType, destroyer>>::make_with_args(t_2.p(), {
                    *t_4.p() = ValType::make(ValKind::I32);
                    t_4.live()
                });
                t_2.live()
            });
            unique_ptr::<FuncType, destroyer>::assign_move::<(), (), ()>(&raw mut (*this).cpp_i_i_sig, t_5.live());
        }
    }

    #[inline]
    pub unsafe fn validate(this: *mut Self) -> bool {
        if Name::size(&raw const (*this).binary) == 0 {
            WasmModuleBuilder::write_to((*this).builder, &raw mut (*this).wire_bytes);
            let size = rt::ptr_diff(
                ZoneBuffer::end(&raw const (*this).wire_bytes),
                ZoneBuffer::begin(&raw const (*this).wire_bytes),
            ) as usize;
            {
                rt::temp!(t, Name);
                Name::make_with_size(t.p(), size, ZoneBuffer::begin(&raw const (*this).wire_bytes) as *mut i8);
                Name::assign_move(&raw mut (*this).binary, t.live());
            }
        }
        Module::validate((*this).store.get(), &raw const (*this).binary)
    }

    #[inline]
    pub unsafe fn compile(this: *mut Self) {
        if Name::size(&raw const (*this).binary) == 0 {
            WasmModuleBuilder::write_to((*this).builder, &raw mut (*this).wire_bytes);
            let size = rt::ptr_diff(
                ZoneBuffer::end(&raw const (*this).wire_bytes),
                ZoneBuffer::begin(&raw const (*this).wire_bytes),
            ) as usize;
            {
                rt::temp!(t, Name);
                Name::make_with_size(t.p(), size, ZoneBuffer::begin(&raw const (*this).wire_bytes) as *mut i8);
                Name::assign_move(&raw mut (*this).binary, t.live());
            }
        }
        unique_ptr::<Module, destroyer>::assign_move::<(), (), ()>(
            &raw mut (*this).module,
            &mut rt::scoped(Module::make((*this).store.get(), &raw const (*this).binary)).0,
        );
    }

    #[inline]
    pub unsafe fn instantiate(this: *mut Self, imports: *mut vec<*mut Extern>) {
        Self::compile(this);
        unique_ptr::<Instance, destroyer>::assign_move::<(), (), ()>(
            &raw mut (*this).instance,
            &mut rt::scoped(Instance::make(
                (*this).store.get(),
                (*this).module.get(),
                imports,
                std::ptr::null_mut::<unique_ptr<Trap, destroyer>>(),
            ))
            .0,
        );
        {
            rt::temp!(t, vec<unique_ptr<Extern, destroyer>>);
            Instance::exports(t.p(), (*this).instance.arrow());
            vec::<unique_ptr<Extern, destroyer>>::assign_move(&raw mut (*this).exports, t.live());
        }
    }

    #[inline]
    pub unsafe fn add_exported_function(
        this: *mut Self,
        name: string_view,
        code: *mut u8,
        code_size: usize,
        sig: *mut FunctionSig,
    ) {
        let fun = WasmModuleBuilder::add_function(Self::builder(this), sig);
        WasmFunctionBuilder::emit_code_str(fun, code, code_size as u32);
        WasmFunctionBuilder::emit(fun, EXPR_END);
        WasmModuleBuilder::add_export(Self::builder(this), name, fun);
    }

    #[inline]
    pub unsafe fn add_function(this: *mut Self, code: *mut u8, code_size: usize, sig: *mut FunctionSig) {
        let fun = WasmModuleBuilder::add_function(Self::builder(this), sig);
        WasmFunctionBuilder::emit_code_str(fun, code, code_size as u32);
        WasmFunctionBuilder::emit(fun, EXPR_END);
    }

    #[inline]
    pub unsafe fn get_exported_function(this: *mut Self, index: usize) -> *mut Func {
        let exported = (*vec::<unique_ptr<Extern, destroyer>>::index_mut(&raw mut (*this).exports, index)).get();
        let func = Extern::func_mut(exported);
        func
    }

    #[inline]
    pub unsafe fn get_exported_global(this: *mut Self, index: usize) -> *mut Global {
        let exported = (*vec::<unique_ptr<Extern, destroyer>>::index_mut(&raw mut (*this).exports, index)).get();
        let global = Extern::global_mut(exported);
        global
    }

    #[inline]
    pub unsafe fn get_exported_memory(this: *mut Self, index: usize) -> *mut Memory {
        let exported = (*vec::<unique_ptr<Extern, destroyer>>::index_mut(&raw mut (*this).exports, index)).get();
        let memory = Extern::memory_mut(exported);
        memory
    }

    #[inline]
    pub unsafe fn get_exported_table(this: *mut Self, index: usize) -> *mut Table {
        let exported = (*vec::<unique_ptr<Extern, destroyer>>::index_mut(&raw mut (*this).exports, index)).get();
        let table = Extern::table_mut(exported);
        table
    }

    #[inline]
    pub unsafe fn reset_module(this: *mut Self) {
        unique_ptr::<Module, destroyer>::reset(&raw mut (*this).module, std::ptr::null_mut::<Module>());
    }

    #[inline]
    pub unsafe fn shutdown(this: *mut Self) {
        vec::<unique_ptr<Extern, destroyer>>::reset(&raw mut (*this).exports);
        unique_ptr::<Instance, destroyer>::reset(&raw mut (*this).instance, std::ptr::null_mut::<Instance>());
        unique_ptr::<Module, destroyer>::reset(&raw mut (*this).module, std::ptr::null_mut::<Module>());
        unique_ptr::<Store, destroyer>::reset(&raw mut (*this).store, std::ptr::null_mut::<Store>());
        (*this).builder = std::ptr::null_mut::<WasmModuleBuilder>();
        unique_ptr::<Zone, default_delete<Zone>>::reset::<()>(&raw mut (*this).zone, std::ptr::null_mut::<Zone>());
        unique_ptr::<AccountingAllocator, default_delete<AccountingAllocator>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).allocator,
            std::ptr::null_mut::<AccountingAllocator>(),
        );
        unique_ptr::<Engine, destroyer>::reset(&raw mut (*this).engine, std::ptr::null_mut::<Engine>());
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut WasmModuleBuilder { (*this).builder }

    #[inline]
    pub unsafe fn engine(this: *mut Self) -> *mut Engine { (*this).engine.get() }

    #[inline]
    pub unsafe fn store(this: *mut Self) -> *mut Store { (*this).store.get() }

    #[inline]
    pub unsafe fn module(this: *mut Self) -> *mut Module { (*this).module.get() }

    #[inline]
    pub unsafe fn instance(this: *mut Self) -> *mut Instance { (*this).instance.get() }

    #[inline]
    pub unsafe fn exports(this: *mut Self) -> *const vec<unique_ptr<Extern, destroyer>> { &raw const (*this).exports }

    #[inline]
    pub unsafe fn wire_bytes(this: *mut Self) -> ConstVector<u8> {
        vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut (*this).wire_bytes).to_u8_vector()
    }

    #[inline]
    pub unsafe fn wasm_i_i_sig(this: *mut Self) -> *mut FunctionSig { &raw mut (*this).wasm_i_i_sig }

    #[inline]
    pub unsafe fn cpp_i_i_sig(this: *mut Self) -> *mut FuncType { (*this).cpp_i_i_sig.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTest),
    pub delete: unsafe fn(*mut WasmCapiTest),
    pub set_up: unsafe fn(*mut WasmCapiTest),
    pub tear_down: unsafe fn(*mut WasmCapiTest),
    pub test_body: unsafe fn(*mut WasmCapiTest),
    pub setup: unsafe fn(*mut WasmCapiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTestVtable {
        destroy: WasmCapiTest::destroy,
        delete: |p0| unsafe {
            WasmCapiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
