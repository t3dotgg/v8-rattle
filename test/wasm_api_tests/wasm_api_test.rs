// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/wasm-api-test.h

use std::ptr;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::string_view::string_view;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::lib::memory::make_unique_zone;
use crate::src::wasm::value_type::{ValueType, WASM_I32};
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::EXPR_END;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::wasm_api_tests::copies::lib::memory::make_unique;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, Extern, Func, FuncType, Global, Instance, Memory, Module, Name, Store, Table, ValKind, ValType,
    destroyer, vec,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{third_party::wasm_api::wasm::ExternKind};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest {
    pub base: Test,
    pub engine: unique_ptr<Engine, destroyer>,
    pub allocator: unique_ptr<AccountingAllocator, default_delete<AccountingAllocator>>,
    pub zone: unique_ptr<Zone, default_delete<Zone>>,
    pub wire_bytes: ZoneBuffer,
    pub builder: Ptr<WasmModuleBuilder>,
    pub store: unique_ptr<Store, destroyer>,
    pub module: unique_ptr<Module, destroyer>,
    pub instance: unique_ptr<Instance, destroyer>,
    pub exports: vec<unique_ptr<Extern, destroyer>>,
    pub binary: Name,
    pub cpp_i_i_sig: unique_ptr<FuncType, destroyer>,
    pub wasm_i_i_sig_types: [ValueType; 2],
    pub wasm_i_i_sig: FunctionSig,
}

rt::derives!(WasmCapiTest, base: Test);

impl WasmCapiTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_VTABLE));
        self.cpp_i_i_sig.destroy::<(), (), (), ()>();
        self.binary.destroy();
        self.exports.destroy();
        self.instance.destroy::<(), (), (), ()>();
        self.module.destroy::<(), (), (), ()>();
        self.store.destroy::<(), (), (), ()>();
        self.zone.destroy::<(), (), (), ()>();
        self.allocator.destroy::<(), (), (), ()>();
        self.engine.destroy::<(), (), (), ()>();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_VTABLE));
        self.m().engine = { Engine::make(Ptr::to(&mut rt::scoped(Config::make()).0)) };
        self.m().allocator = make_unique();
        self.m().zone = make_unique_zone(self.allocator.get(), c"WasmCapiTest".p());
        self.m().wire_bytes = ZoneBuffer::new(self.zone.get(), ZoneBuffer::INITIAL_SIZE);
        self.m().builder = self.zone.make_wasm_module_builder(self.zone.get());
        self.m().store = unique_ptr::<Store, destroyer>::new();
        self.m().module = unique_ptr::<Module, destroyer>::new();
        self.m().instance = unique_ptr::<Instance, destroyer>::new();
        vec::make(self.exports.p());
        Name::make(self.binary.p());
        self.m().cpp_i_i_sig = unique_ptr::<FuncType, destroyer>::new();
        self.m().wasm_i_i_sig_types = [WASM_I32.to_value_type(), WASM_I32.to_value_type()];
        self.m().wasm_i_i_sig = FunctionSig::new(1, 1, self.wasm_i_i_sig_types.p().cast());
        self.store.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Store::make(self.engine.get())).0));
        rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(ValKind::I32));
        rt::object!(t_3 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t.p()));
        rt::scoped!(unique_ptr<ValType, destroyer>, t_4 = ValType::make(ValKind::I32));
        rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t_4.p()));
        rt::scoped!(unique_ptr<FuncType, destroyer>, t_5 = FuncType::make(t_3, t_2));
        self.cpp_i_i_sig.assign_move::<(), (), ()>(t_5.p());
    }

    #[inline]
    pub unsafe fn validate(&self) -> bool {
        if self.binary.size() == 0 {
            self.builder.write_to(self.wire_bytes.p());
            let size = rt::ptr_diff(self.wire_bytes.end(), self.wire_bytes.begin()) as usize;
            rt::object!(t = Name::make_with_size(size, self.wire_bytes.begin().cast()));
            self.binary.assign_move(t);
        }
        Module::validate(self.store.get(), self.binary.p())
    }

    #[inline]
    pub unsafe fn compile(&self) {
        if self.binary.size() == 0 {
            self.builder.write_to(self.wire_bytes.p());
            let size = rt::ptr_diff(self.wire_bytes.end(), self.wire_bytes.begin()) as usize;
            rt::object!(t = Name::make_with_size(size, self.wire_bytes.begin().cast()));
            self.binary.assign_move(t);
        }
        self.module
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Module::make(self.store.get(), self.binary.p())).0));
        // DCHECK_NE(module.get(), nullptr);
    }

    #[inline]
    pub unsafe fn instantiate(&self, imports: Ptr<vec<Ptr<Extern>>>) {
        self.compile();
        self.instance.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(Instance::make(self.store.get(), self.module.get(), imports, Ptr::null())).0,
        ));
        // DCHECK_NE(instance.get(), nullptr);
        rt::object!(vec<unique_ptr<Extern, destroyer>>, t = self.instance.exports());
        self.exports.assign_move(t);
    }

    #[inline]
    pub unsafe fn add_exported_function(
        &self,
        name: string_view,
        code: Ptr<u8>,
        code_size: usize,
        sig: Ptr<FunctionSig>,
    ) {
        let fun = self.builder().add_function(sig);
        fun.emit_code_str(code, code_size as u32);
        fun.emit(EXPR_END);
        self.builder().add_export(name, fun);
    }

    #[inline]
    pub unsafe fn add_function(&self, code: Ptr<u8>, code_size: usize, sig: Ptr<FunctionSig>) {
        let fun = self.builder().add_function(sig);
        fun.emit_code_str(code, code_size as u32);
        fun.emit(EXPR_END);
    }

    #[inline]
    pub unsafe fn get_exported_function(&self, index: usize) -> Ptr<Func> {
        // DCHECK_GT(exports.size(), index);
        let exported = self.exports.index_mut(index).get();
        rt::dcheck!(matches!(exported.kind(), ExternKind::FUNC));
        let func = exported.func_mut();
        rt::dcheck!(!func.is_null());
        func
    }

    #[inline]
    pub unsafe fn get_exported_global(&self, index: usize) -> Ptr<Global> {
        // DCHECK_GT(exports.size(), index);
        let exported = self.exports.index_mut(index).get();
        rt::dcheck!(matches!(exported.kind(), ExternKind::GLOBAL));
        let global = exported.global_mut();
        rt::dcheck!(!global.is_null());
        global
    }

    #[inline]
    pub unsafe fn get_exported_memory(&self, index: usize) -> Ptr<Memory> {
        // DCHECK_GT(exports.size(), index);
        let exported = self.exports.index_mut(index).get();
        rt::dcheck!(matches!(exported.kind(), ExternKind::MEMORY));
        let memory = exported.memory_mut();
        rt::dcheck!(!memory.is_null());
        memory
    }

    #[inline]
    pub unsafe fn get_exported_table(&self, index: usize) -> Ptr<Table> {
        // DCHECK_GT(exports.size(), index);
        let exported = self.exports.index_mut(index).get();
        rt::dcheck!(matches!(exported.kind(), ExternKind::TABLE));
        let table = exported.table_mut();
        rt::dcheck!(!table.is_null());
        table
    }

    #[inline]
    pub unsafe fn reset_module(&self) { self.module.reset(Ptr::null()); }

    #[inline]
    pub unsafe fn shutdown(&self) {
        self.exports.reset();
        self.instance.reset(Ptr::null());
        self.module.reset(Ptr::null());
        self.store.reset(Ptr::null());
        self.m().builder = Ptr::null();
        self.zone.reset::<(), (), (), ()>(Ptr::null());
        self.allocator.reset::<(), (), (), ()>(Ptr::null());
        self.engine.reset(Ptr::null());
    }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<WasmModuleBuilder> { self.builder }

    #[inline]
    pub unsafe fn engine(&self) -> Ptr<Engine> { self.engine.get() }

    #[inline]
    pub unsafe fn store(&self) -> Ptr<Store> { self.store.get() }

    #[inline]
    pub unsafe fn module(&self) -> Ptr<Module> { self.module.get() }

    #[inline]
    pub unsafe fn instance(&self) -> Ptr<Instance> { self.instance.get() }

    #[inline]
    pub unsafe fn exports(&self) -> Ptr<vec<unique_ptr<Extern, destroyer>>> { self.exports.p() }

    #[inline]
    pub unsafe fn wire_bytes(&self) -> Vector<u8> { vector_of(self.wire_bytes.p()).to_vector() }

    #[inline]
    pub unsafe fn wasm_i_i_sig(&self) -> Ptr<FunctionSig> { self.wasm_i_i_sig.p() }

    #[inline]
    pub unsafe fn cpp_i_i_sig(&self) -> Ptr<FuncType> { self.cpp_i_i_sig.get() }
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
    type_info: ptr::null(),
    slots: WasmCapiTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
