// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2019 Andreas Rossberg
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From src/wasm/c-api.cc, src/wasm/c-api.h
// What libv8.so has in another form than src/wasm/c_api.rs, or alone.

use super::*;
use crate::include::v8_array_buffer::ArrayBufferAllocatorVtable;
use crate::lib::memory::make_shared_void;
use crate::third_party::wasm_api::wasm::vec;

pub unsafe fn config_destroy_for_cxx(i0: usize) -> usize {
    Config::destroy(rt::this(Ptr::new(i0 as *mut Config)));
    0
}

pub unsafe fn config_make_for_cxx() -> usize {
    let r = Config::make();
    let w_r = rt::c_words::<unique_ptr<Config, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn engine_destroy_for_cxx(i0: usize) -> usize {
    Engine::destroy(rt::this(Ptr::new(i0 as *mut Engine)));
    0
}

pub unsafe fn engine_make_for_cxx(i0: usize) -> usize {
    let r = Engine::make(Ptr::new(i0 as *mut unique_ptr<Config, destroyer>));
    let w_r = rt::c_words::<unique_ptr<Engine, destroyer>, 1>(r);
    w_r[0]
}

impl StoreImpl {
    pub unsafe fn destroy(&self) {
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
            self.context().exit();
        }
        self.isolate.dispose();
        if !self.create_params.array_buffer_allocator.is_null() {
            ((*self.create_params.array_buffer_allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).delete)(
                self.create_params.array_buffer_allocator.raw(),
            );
        }
        self.create_params.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedData {
    pub info: Ptr<rt::c_void>,
    pub finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
}

impl ManagedData {
    #[inline]
    pub unsafe fn new(info: Ptr<rt::c_void>, finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>) -> Self {
        Self { info, finalizer }
    }
}

impl StoreImpl {
    pub unsafe fn set_host_info(
        &self,
        object: DirectHandle<Object, Handle<Object>>,
        info: Ptr<rt::c_void>,
        finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) {
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate()));
        let _scope = rt::scoped(HandleScope::new(self.i_isolate()));
        // Ideally we would specify the total size kept alive by {info} here,
        // but all we get from the embedder is a {void*}, so our best estimate
        // is the size of the metadata.
        let estimated_size: usize = size_of::<ManagedData>();
        let wrapper =
            DirectHandle::<Object, Handle<Object>>::from_handle_managed_data(CppGCManaged::<ManagedData>::create(
                self.i_isolate(),
                estimated_size,
                make_shared_void(info, finalizer),
                AllocationType::Young,
            ));
        let hash = Object::get_or_create_hash(object.deref_object(), self.i_isolate()).value();
        JSWeakCollection::set(
            <DirectHandle<JSWeakCollection>>::from_handle_js_weak_map(self.host_info_map),
            object,
            wrapper,
            hash,
        );
    }
}

pub unsafe fn store_destroy_for_cxx(i0: usize) -> usize {
    Store::destroy(rt::this(Ptr::new(i0 as *mut Store)));
    0
}

pub unsafe fn store_make_for_cxx(i0: usize) -> usize {
    let r = Store::make(Ptr::new(i0 as *mut Engine));
    let w_r = rt::c_words::<unique_ptr<Store, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn val_type_destroy_for_cxx(i0: usize) -> usize {
    ValType::destroy(rt::this(Ptr::new(i0 as *mut ValType)));
    0
}

pub unsafe fn val_type_make_for_cxx(i0: usize) -> usize {
    let r = ValType::make(ValKind::from_raw(i0 as u8));
    let w_r = rt::c_words::<unique_ptr<ValType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn val_type_copy_for_cxx(i0: usize) -> usize {
    let r = ValType::copy(rt::this(Ptr::new(i0 as *mut ValType)));
    let w_r = rt::c_words::<unique_ptr<ValType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn val_type_kind_for_cxx(i0: usize) -> usize {
    let r = ValType::kind(rt::this(Ptr::new(i0 as *mut ValType)));
    let w_r = rt::c_words::<ValKind, 1>(r);
    w_r[0]
}

pub unsafe fn extern_type_destroy_for_cxx(i0: usize) -> usize {
    ExternType::destroy(rt::this(Ptr::new(i0 as *mut ExternType)));
    0
}

pub unsafe fn extern_type_copy_for_cxx(i0: usize) -> usize {
    let r = ExternType::copy(rt::this(Ptr::new(i0 as *mut ExternType)));
    let w_r = rt::c_words::<unique_ptr<ExternType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn extern_type_kind_for_cxx(i0: usize) -> usize {
    let r = ExternType::kind(rt::this(Ptr::new(i0 as *mut ExternType)));
    let w_r = rt::c_words::<ExternKind, 1>(r);
    w_r[0]
}

pub unsafe fn func_type_destroy_for_cxx(i0: usize) -> usize {
    FuncType::destroy(rt::this(Ptr::new(i0 as *mut FuncType)));
    0
}

pub unsafe fn func_type_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = FuncType::make(
        Ptr::new(i0 as *mut vec<unique_ptr<ValType, destroyer>>),
        Ptr::new(i1 as *mut vec<unique_ptr<ValType, destroyer>>),
    );
    let w_r = rt::c_words::<unique_ptr<FuncType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn func_type_copy_for_cxx(i0: usize) -> usize {
    let r = FuncType::copy(rt::this(Ptr::new(i0 as *mut FuncType)));
    let w_r = rt::c_words::<unique_ptr<FuncType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn func_type_params_for_cxx(i0: usize) -> usize {
    let r = FuncType::params(rt::this(Ptr::new(i0 as *mut FuncType)));
    r.raw() as usize
}

pub unsafe fn func_type_results_for_cxx(i0: usize) -> usize {
    let r = FuncType::results(rt::this(Ptr::new(i0 as *mut FuncType)));
    r.raw() as usize
}

pub unsafe fn extern_type_func_for_cxx_mut(i0: usize) -> usize {
    let r = ExternType::func_mut(rt::this(Ptr::new(i0 as *mut ExternType)));
    r.raw() as usize
}

pub unsafe fn extern_type_func_for_cxx(i0: usize) -> usize {
    let r = ExternType::func(rt::this(Ptr::new(i0 as *mut ExternType)));
    r.raw() as usize
}

pub unsafe fn global_type_destroy_for_cxx(i0: usize) -> usize {
    GlobalType::destroy(rt::this(Ptr::new(i0 as *mut GlobalType)));
    0
}

pub unsafe fn global_type_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = GlobalType::make(Ptr::new(i0 as *mut unique_ptr<ValType, destroyer>), Mutability::from_raw(i1 as u8));
    let w_r = rt::c_words::<unique_ptr<GlobalType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn global_type_copy_for_cxx(i0: usize) -> usize {
    let r = GlobalType::copy(rt::this(Ptr::new(i0 as *mut GlobalType)));
    let w_r = rt::c_words::<unique_ptr<GlobalType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn global_type_content_for_cxx(i0: usize) -> usize {
    let r = GlobalType::content(rt::this(Ptr::new(i0 as *mut GlobalType)));
    r.raw() as usize
}

pub unsafe fn global_type_mutability_for_cxx(i0: usize) -> usize {
    let r = GlobalType::mutability(rt::this(Ptr::new(i0 as *mut GlobalType)));
    let w_r = rt::c_words::<Mutability, 1>(r);
    w_r[0]
}

pub unsafe fn extern_type_global_for_cxx_mut(i0: usize) -> usize {
    let r = ExternType::global_mut(rt::this(Ptr::new(i0 as *mut ExternType)));
    r.raw() as usize
}

pub unsafe fn extern_type_global_for_cxx(i0: usize) -> usize {
    let r = ExternType::global(rt::this(Ptr::new(i0 as *mut ExternType)));
    r.raw() as usize
}

pub unsafe fn table_type_destroy_for_cxx(i0: usize) -> usize {
    TableType::destroy(rt::this(Ptr::new(i0 as *mut TableType)));
    0
}

pub unsafe fn table_type_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = TableType::make(Ptr::new(i0 as *mut unique_ptr<ValType, destroyer>), rt::from_c_words::<Limits, 1>([i1]));
    let w_r = rt::c_words::<unique_ptr<TableType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn table_type_copy_for_cxx(i0: usize) -> usize {
    let r = TableType::copy(rt::this(Ptr::new(i0 as *mut TableType)));
    let w_r = rt::c_words::<unique_ptr<TableType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn table_type_element_for_cxx(i0: usize) -> usize {
    let r = TableType::element(rt::this(Ptr::new(i0 as *mut TableType)));
    r.raw() as usize
}

pub unsafe fn table_type_limits_for_cxx(i0: usize) -> usize {
    let r = TableType::limits(rt::this(Ptr::new(i0 as *mut TableType)));
    r.raw() as usize
}

pub unsafe fn extern_type_table_for_cxx_mut(i0: usize) -> usize {
    let r = ExternType::table_mut(rt::this(Ptr::new(i0 as *mut ExternType)));
    r.raw() as usize
}

pub unsafe fn extern_type_table_for_cxx(i0: usize) -> usize {
    let r = ExternType::table(rt::this(Ptr::new(i0 as *mut ExternType)));
    r.raw() as usize
}

pub unsafe fn memory_type_make_for_cxx(i0: usize) -> usize {
    let r = MemoryType::make(rt::from_c_words::<Limits, 1>([i0]));
    let w_r = rt::c_words::<unique_ptr<MemoryType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn memory_type_destroy_for_cxx(i0: usize) -> usize {
    MemoryType::destroy(rt::this(Ptr::new(i0 as *mut MemoryType)));
    0
}

pub unsafe fn memory_type_copy_for_cxx(i0: usize) -> usize {
    let r = MemoryType::copy(rt::this(Ptr::new(i0 as *mut MemoryType)));
    let w_r = rt::c_words::<unique_ptr<MemoryType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn memory_type_limits_for_cxx(i0: usize) -> usize {
    let r = MemoryType::limits(rt::this(Ptr::new(i0 as *mut MemoryType)));
    r.raw() as usize
}

pub unsafe fn extern_type_memory_for_cxx_mut(i0: usize) -> usize {
    let r = ExternType::memory_mut(rt::this(Ptr::new(i0 as *mut ExternType)));
    r.raw() as usize
}

pub unsafe fn extern_type_memory_for_cxx(i0: usize) -> usize {
    let r = ExternType::memory(rt::this(Ptr::new(i0 as *mut ExternType)));
    r.raw() as usize
}

pub unsafe fn import_type_destroy_for_cxx(i0: usize) -> usize {
    ImportType::destroy(rt::this(Ptr::new(i0 as *mut ImportType)));
    0
}

pub unsafe fn import_type_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ImportType::make(
        Ptr::new(i0 as *mut Name),
        Ptr::new(i1 as *mut Name),
        Ptr::new(i2 as *mut unique_ptr<ExternType, destroyer>),
    );
    let w_r = rt::c_words::<unique_ptr<ImportType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn import_type_copy_for_cxx(i0: usize) -> usize {
    let r = ImportType::copy(rt::this(Ptr::new(i0 as *mut ImportType)));
    let w_r = rt::c_words::<unique_ptr<ImportType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn import_type_module_for_cxx(i0: usize) -> usize {
    let r = ImportType::module(rt::this(Ptr::new(i0 as *mut ImportType)));
    r.raw() as usize
}

pub unsafe fn import_type_name_for_cxx(i0: usize) -> usize {
    let r = ImportType::name(rt::this(Ptr::new(i0 as *mut ImportType)));
    r.raw() as usize
}

pub unsafe fn import_type_type_for_cxx(i0: usize) -> usize {
    let r = ImportType::type_(rt::this(Ptr::new(i0 as *mut ImportType)));
    r.raw() as usize
}

pub unsafe fn export_type_destroy_for_cxx(i0: usize) -> usize {
    ExportType::destroy(rt::this(Ptr::new(i0 as *mut ExportType)));
    0
}

pub unsafe fn export_type_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ExportType::make(Ptr::new(i0 as *mut Name), Ptr::new(i1 as *mut unique_ptr<ExternType, destroyer>));
    let w_r = rt::c_words::<unique_ptr<ExportType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn export_type_copy_for_cxx(i0: usize) -> usize {
    let r = ExportType::copy(rt::this(Ptr::new(i0 as *mut ExportType)));
    let w_r = rt::c_words::<unique_ptr<ExportType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn export_type_name_for_cxx(i0: usize) -> usize {
    let r = ExportType::name(rt::this(Ptr::new(i0 as *mut ExportType)));
    r.raw() as usize
}

pub unsafe fn export_type_type_for_cxx(i0: usize) -> usize {
    let r = ExportType::type_(rt::this(Ptr::new(i0 as *mut ExportType)));
    r.raw() as usize
}

impl RefImpl<Ref, JSReceiver> {
    #[inline]
    pub unsafe fn set_host_info(
        &self,
        info: Ptr<rt::c_void>,
        finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) {
        let _isolate_scope = rt::scoped(IsolateScope::new(self.store().isolate()));
        self.store().set_host_info(DirectHandle::from_direct_handle_js_receiver(self.v8_object()), info, finalizer);
    }
}

pub unsafe fn ref_destroy_for_cxx(i0: usize) -> usize {
    Ref::destroy(rt::this(Ptr::new(i0 as *mut Ref)));
    0
}

pub unsafe fn ref_copy_for_cxx(i0: usize) -> usize {
    let r = Ref::copy(rt::this(Ptr::new(i0 as *mut Ref)));
    let w_r = rt::c_words::<unique_ptr<Ref, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn ref_same_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Ref::same(rt::this(Ptr::new(i0 as *mut Ref)), Ptr::new(i1 as *mut Ref));
    r as usize
}

pub unsafe fn ref_get_host_info_for_cxx(i0: usize) -> usize {
    let r = Ref::get_host_info(rt::this(Ptr::new(i0 as *mut Ref)));
    r.raw() as usize
}

impl Ref {
    pub unsafe fn set_host_info(
        &self,
        info: Ptr<rt::c_void>,
        finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) {
        impl_mut::<_, RefImpl<Self, JSReceiver>>(self.p()).set_host_info(info, finalizer);
    }
}

pub unsafe fn ref_set_host_info_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Ref::set_host_info(
        rt::this(Ptr::new(i0 as *mut Ref)),
        Ptr::new(i1 as *mut rt::c_void),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(i2),
    );
    0
}

pub unsafe fn frame_destroy_for_cxx(i0: usize) -> usize {
    Frame::destroy(rt::this(Ptr::new(i0 as *mut Frame)));
    0
}

pub unsafe fn frame_copy_for_cxx(i0: usize) -> usize {
    let r = Frame::copy(rt::this(Ptr::new(i0 as *mut Frame)));
    let w_r = rt::c_words::<unique_ptr<Frame, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn frame_instance_for_cxx(i0: usize) -> usize {
    let r = Frame::instance(rt::this(Ptr::new(i0 as *mut Frame)));
    r.raw() as usize
}

pub unsafe fn frame_func_index_for_cxx(i0: usize) -> usize {
    let r = Frame::func_index(rt::this(Ptr::new(i0 as *mut Frame)));
    r as usize
}

pub unsafe fn frame_func_offset_for_cxx(i0: usize) -> usize {
    let r = Frame::func_offset(rt::this(Ptr::new(i0 as *mut Frame)));
    r as usize
}

pub unsafe fn frame_module_offset_for_cxx(i0: usize) -> usize {
    let r = Frame::module_offset(rt::this(Ptr::new(i0 as *mut Frame)));
    r as usize
}

pub unsafe fn trap_destroy_for_cxx(i0: usize) -> usize {
    Trap::destroy(rt::this(Ptr::new(i0 as *mut Trap)));
    0
}

pub unsafe fn trap_copy_for_cxx(i0: usize) -> usize {
    let r = Trap::copy(rt::this(Ptr::new(i0 as *mut Trap)));
    let w_r = rt::c_words::<unique_ptr<Trap, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn trap_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Trap::make(Ptr::new(i0 as *mut Store), Ptr::new(i1 as *mut Name));
    let w_r = rt::c_words::<unique_ptr<Trap, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn trap_message_for_cxx(i0: usize, i1: usize) -> usize {
    Trap::message(rt::this(Ptr::new(i1 as *mut Trap)), Ptr::new(i0 as *mut Name));
    i0
}

pub unsafe fn trap_origin_for_cxx(i0: usize) -> usize {
    let r = Trap::origin(rt::this(Ptr::new(i0 as *mut Trap)));
    let w_r = rt::c_words::<unique_ptr<Frame, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn trap_trace_for_cxx(i0: usize, i1: usize) -> usize {
    Trap::trace(rt::this(Ptr::new(i1 as *mut Trap)), Ptr::new(i0 as *mut vec<unique_ptr<Frame, destroyer>>));
    i0
}

pub unsafe fn foreign_destroy_for_cxx(i0: usize) -> usize {
    Foreign::destroy(rt::this(Ptr::new(i0 as *mut Foreign)));
    0
}

pub unsafe fn foreign_copy_for_cxx(i0: usize) -> usize {
    let r = Foreign::copy(rt::this(Ptr::new(i0 as *mut Foreign)));
    let w_r = rt::c_words::<unique_ptr<Foreign, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn foreign_make_for_cxx(i0: usize) -> usize {
    let r = Foreign::make(Ptr::new(i0 as *mut Store));
    let w_r = rt::c_words::<unique_ptr<Foreign, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn module_destroy_for_cxx(i0: usize) -> usize {
    Module::destroy(rt::this(Ptr::new(i0 as *mut Module)));
    0
}

pub unsafe fn module_copy_for_cxx(i0: usize) -> usize {
    let r = Module::copy(rt::this(Ptr::new(i0 as *mut Module)));
    let w_r = rt::c_words::<unique_ptr<Module, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn module_validate_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Module::validate(Ptr::new(i0 as *mut Store), Ptr::new(i1 as *mut Name));
    r as usize
}

pub unsafe fn module_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Module::make(Ptr::new(i0 as *mut Store), Ptr::new(i1 as *mut Name));
    let w_r = rt::c_words::<unique_ptr<Module, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn module_imports_for_cxx(i0: usize, i1: usize) -> usize {
    Module::imports(rt::this(Ptr::new(i1 as *mut Module)), Ptr::new(i0 as *mut vec<unique_ptr<ImportType, destroyer>>));
    i0
}

pub unsafe fn module_exports_for_cxx(i0: usize, i1: usize) -> usize {
    Module::exports(rt::this(Ptr::new(i1 as *mut Module)), Ptr::new(i0 as *mut vec<unique_ptr<ExportType, destroyer>>));
    i0
}

impl Module {
    /// We tier up all functions to TurboFan, and then serialize all TurboFan code.
    /// If no TurboFan code existed before calling this function, then the call to
    /// {serialize} may take a long time.
    pub unsafe fn serialize(&self, ret: Ptr<Name>) {
        let isolate = impl_::<_, RefImpl<Self, WasmModuleObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = impl_::<_, RefImpl<Self, WasmModuleObject>>(self.p()).v8_object().native_module()
        );
        native_module.arrow_mut().compilation_state().tier_up_all_functions();
        let wire_bytes = native_module.arrow_mut().wire_bytes();
        let binary_size = wire_bytes.size();
        rt::object!(serializer = WasmSerializer::construct(native_module.raw()));
        let serial_size = serializer.get_serialized_native_module_size();
        let size_size = LEBHelper::sizeof_u64v(binary_size);
        Name::make_uninitialized(ret, size_size.wrapping_add(binary_size).wrapping_add(serial_size));
        let _buffer = rt::guard(ret);
        let mut ptr = ret.get_mut();
        LEBHelper::write_u64v(ptr.p().cast(), binary_size);
        rt::memcpy(ptr.cast::<rt::c_void>(), wire_bytes.begin().cast::<rt::c_void>(), binary_size);
        ptr = ptr.add(binary_size);
        if !serializer.serialize_native_module(Vector::with_data(ptr.cast(), serial_size)) {
            // Serialization fails if no TurboFan code is present. This may happen
            // because the module does not have any functions, or because another thread
            // modifies the {NativeModule} concurrently. In this case, the serialized
            // module just contains the wire bytes.
            {
                rt::object!(t = Name::make_uninitialized(size_size.wrapping_add(binary_size)));
                ret.assign_move(t);
            }
            let mut pointer = ret.get_mut();
            LEBHelper::write_u64v(pointer.p().cast(), binary_size);
            rt::memcpy(pointer.cast::<rt::c_void>(), wire_bytes.begin().cast::<rt::c_void>(), binary_size);
        }
        core::mem::forget(_buffer);
    }
}

pub unsafe fn module_serialize_for_cxx(i0: usize, i1: usize) -> usize {
    Module::serialize(rt::this(Ptr::new(i1 as *mut Module)), Ptr::new(i0 as *mut Name));
    i0
}

pub unsafe fn module_deserialize_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Module::deserialize(Ptr::new(i0 as *mut Store), Ptr::new(i1 as *mut Name));
    let w_r = rt::c_words::<unique_ptr<Module, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn shared_destroy_for_cxx(i0: usize) -> usize {
    Shared::destroy(rt::this(Ptr::new(i0 as *mut Shared)));
    0
}

pub unsafe fn module_share_for_cxx(i0: usize) -> usize {
    let r = Module::share(rt::this(Ptr::new(i0 as *mut Module)));
    let w_r = rt::c_words::<unique_ptr<Shared, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn module_obtain_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Module::obtain(Ptr::new(i0 as *mut Store), Ptr::new(i1 as *mut Shared));
    let w_r = rt::c_words::<unique_ptr<Module, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn extern_destroy_for_cxx(i0: usize) -> usize {
    Extern::destroy(rt::this(Ptr::new(i0 as *mut Extern)));
    0
}

pub unsafe fn extern_copy_for_cxx(i0: usize) -> usize {
    let r = Extern::copy(rt::this(Ptr::new(i0 as *mut Extern)));
    let w_r = rt::c_words::<unique_ptr<Extern, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn extern_kind_for_cxx(i0: usize) -> usize {
    let r = Extern::kind(rt::this(Ptr::new(i0 as *mut Extern)));
    let w_r = rt::c_words::<ExternKind, 1>(r);
    w_r[0]
}

pub unsafe fn extern_type_for_cxx(i0: usize) -> usize {
    let r = Extern::type_(rt::this(Ptr::new(i0 as *mut Extern)));
    let w_r = rt::c_words::<unique_ptr<ExternType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn extern_func_for_cxx_mut(i0: usize) -> usize {
    let r = Extern::func_mut(rt::this(Ptr::new(i0 as *mut Extern)));
    r.raw() as usize
}

pub unsafe fn extern_global_for_cxx_mut(i0: usize) -> usize {
    let r = Extern::global_mut(rt::this(Ptr::new(i0 as *mut Extern)));
    r.raw() as usize
}

pub unsafe fn extern_table_for_cxx_mut(i0: usize) -> usize {
    let r = Extern::table_mut(rt::this(Ptr::new(i0 as *mut Extern)));
    r.raw() as usize
}

pub unsafe fn extern_memory_for_cxx_mut(i0: usize) -> usize {
    let r = Extern::memory_mut(rt::this(Ptr::new(i0 as *mut Extern)));
    r.raw() as usize
}

pub unsafe fn extern_func_for_cxx(i0: usize) -> usize {
    let r = Extern::func(rt::this(Ptr::new(i0 as *mut Extern)));
    r.raw() as usize
}

pub unsafe fn extern_global_for_cxx(i0: usize) -> usize {
    let r = Extern::global(rt::this(Ptr::new(i0 as *mut Extern)));
    r.raw() as usize
}

pub unsafe fn extern_table_for_cxx(i0: usize) -> usize {
    let r = Extern::table(rt::this(Ptr::new(i0 as *mut Extern)));
    r.raw() as usize
}

pub unsafe fn extern_memory_for_cxx(i0: usize) -> usize {
    let r = Extern::memory(rt::this(Ptr::new(i0 as *mut Extern)));
    r.raw() as usize
}

pub unsafe fn func_destroy_for_cxx(i0: usize) -> usize {
    Func::destroy(rt::this(Ptr::new(i0 as *mut Func)));
    0
}

pub unsafe fn func_copy_for_cxx(i0: usize) -> usize {
    let r = Func::copy(rt::this(Ptr::new(i0 as *mut Func)));
    let w_r = rt::c_words::<unique_ptr<Func, destroyer>, 1>(r);
    w_r[0]
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncData {
    pub store: Ptr<Store>,
    pub type_: unique_ptr<FuncType, destroyer>,
    pub kind: FuncDataKind,
    pub callback: Option<unsafe extern "C" fn(*const vec<Val>, *mut vec<Val>) -> u64>,
    pub finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub env: Ptr<rt::c_void>,
}

impl FuncData {
    #[inline(always)]
    pub unsafe fn callback_with_env(
        &self,
    ) -> Ptr<Option<unsafe extern "C" fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> u64>> {
        Ptr::new(
            &raw const self.callback
                as *mut Option<unsafe extern "C" fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> u64>,
        )
    }
}

pub unsafe fn func_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Func::make(
        Ptr::new(i0 as *mut Store),
        Ptr::new(i1 as *mut FuncType),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const vec<Val>, *mut vec<Val>) -> u64>>(i2),
    );
    let w_r = rt::c_words::<unique_ptr<Func, destroyer>, 1>(r);
    w_r[0]
}

impl Func {
    pub unsafe fn make(
        store: Ptr<Store>,
        type_: Ptr<FuncType>,
        callback: Option<unsafe extern "C" fn(*const vec<Val>, *mut vec<Val>) -> u64>,
    ) -> unique_ptr<Self, destroyer> {
        rt::scoped!(
            shared_ptr<FuncData>,
            data = make_shared_with_3_args::<FuncData, _, _, _, _, _>(store, type_, FuncDataKind::Callback)
        );
        data.m().callback = callback;
        make_func(store, shared_ptr::new_copy(data))
    }
}

pub unsafe fn func_make_for_cxx_with_env(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = Func::make_with_env(
        Ptr::new(i0 as *mut Store),
        Ptr::new(i1 as *mut FuncType),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> u64>>(i2),
        Ptr::new(i3 as *mut rt::c_void),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(i4),
    );
    let w_r = rt::c_words::<unique_ptr<Func, destroyer>, 1>(r);
    w_r[0]
}

impl Func {
    pub unsafe fn make_with_env(
        store: Ptr<Store>,
        type_: Ptr<FuncType>,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> u64>,
        env: Ptr<rt::c_void>,
        finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) -> unique_ptr<Self, destroyer> {
        rt::scoped!(
            shared_ptr<FuncData>,
            data = make_shared_with_3_args::<FuncData, _, _, _, _, _>(store, type_, FuncDataKind::CallbackWithEnv)
        );
        *data.callback_with_env().m() = callback;
        data.m().env = env;
        data.m().finalizer = finalizer;
        make_func(store, shared_ptr::new_copy(data))
    }
}

pub unsafe fn func_type_for_cxx(i0: usize) -> usize {
    let r = Func::type_(rt::this(Ptr::new(i0 as *mut Func)));
    let w_r = rt::c_words::<unique_ptr<FuncType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn func_param_arity_for_cxx(i0: usize) -> usize {
    let r = Func::param_arity(rt::this(Ptr::new(i0 as *mut Func)));
    r as usize
}

pub unsafe fn func_result_arity_for_cxx(i0: usize) -> usize {
    let r = Func::result_arity(rt::this(Ptr::new(i0 as *mut Func)));
    r as usize
}

pub unsafe fn call_wasm_capi_function(
    data: Tagged<WasmCapiFunctionData>,
    args: Ptr<vec<Val>>,
    results: Ptr<vec<Val>>,
) -> unique_ptr<Trap, destroyer> {
    rt::scoped!(
        CppGCManagedPtr<FuncData>,
        func_data =
            cast::<CppGCManaged<FuncData>, CppGCManagedBase, _, Tagged<CppGCManaged<FuncData>>>(data.embedder_data())
                .ptr::<{ TypeIdForManaged::<FuncData>::VALUE as u32 }>()
    );
    if matches!(func_data.arrow_mut().kind, FuncDataKind::Callback) {
        return rt::same_bytes(rt::known(func_data.arrow_mut().callback)(args.raw(), results.raw()));
    }
    rt::same_bytes(rt::known(*func_data.arrow_mut().callback_with_env())(
        func_data.arrow_mut().env.raw(),
        args.raw(),
        results.raw(),
    ))
}

pub unsafe fn func_call_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r =
        Func::call(rt::this(Ptr::new(i0 as *mut Func)), Ptr::new(i1 as *mut vec<Val>), Ptr::new(i2 as *mut vec<Val>));
    let w_r = rt::c_words::<unique_ptr<Trap, destroyer>, 1>(r);
    w_r[0]
}

impl FuncData {
    pub unsafe fn v8_callback(host_data_foreign: usize, argv: usize) -> usize {
        rt::scoped!(
            CppGCManagedPtr<Self>,
            self_ = cast::<CppGCManaged<Self>, Object, _, Tagged<CppGCManaged<Self>>>(TaggedObject::with_usize(
                host_data_foreign
            ))
            .ptr::<{ TypeIdForManaged::<Self>::VALUE as u32 }>()
        );
        let store = impl_mut::<_, StoreImpl>(self_.arrow_mut().store);
        let isolate = store.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(store.isolate()));
        let _scope = rt::scoped(HandleScope::new(isolate));
        isolate.set_context(Tagged::from_tagged(Utils::open_direct_handle_context(store.context().deref()).deref()));
        let param_types = self_.arrow_mut().type_.params();
        let result_types = self_.arrow_mut().type_.results();
        let num_param_types = param_types.size() as i32;
        let num_result_types = result_types.size() as i32;
        rt::object!(mut params = vec::<Val>::make_uninitialized(num_param_types as usize));
        rt::object!(mut results = vec::<Val>::make_uninitialized(num_result_types as usize));
        rt::scoped!(DirectHandleVector<Object, Handle<Object>>, ref_params = DirectHandleVector::<Object, Handle<Object>>::new(isolate));
        let mut p = argv;
        for i in 0..num_param_types {
            match param_types.index(i as usize).kind() {
                ValKind::I32 => {
                    {
                        rt::scoped!(Val, t = Val::with_i32(read_unaligned_value::<i32>(p)));
                        params.index_mut(i as usize).assign_move(t.p());
                    }
                    p = p.wrapping_add(4);
                }
                ValKind::I64 => {
                    {
                        rt::scoped!(Val, t = Val::with_isize(read_unaligned_value::<isize>(p)));
                        params.index_mut(i as usize).assign_move(t.p());
                    }
                    p = p.wrapping_add(8);
                }
                ValKind::F32 => {
                    {
                        rt::scoped!(Val, t = Val::with_f32(read_unaligned_value::<f32>(p)));
                        params.index_mut(i as usize).assign_move(t.p());
                    }
                    p = p.wrapping_add(4);
                }
                ValKind::F64 => {
                    {
                        rt::scoped!(Val, t = Val::with_f64(read_unaligned_value::<f64>(p)));
                        params.index_mut(i as usize).assign_move(t.p());
                    }
                    p = p.wrapping_add(8);
                }
                ValKind::EXTERNREF | ValKind::FUNCREF => {
                    let raw = read_unaligned_value::<usize>(p);
                    p = p.wrapping_add(size_of::<usize>());
                    ref_params.emplace_back(TaggedObject::with_usize(raw), isolate);
                }
            }
        }
        if !ref_params.empty() {
            let mut ref_index: usize = 0;
            for i in 0..num_param_types {
                if param_types.index(i as usize).is_ref() {
                    {
                        rt::scoped!(unique_ptr<Ref, destroyer>, t = v8_ref_value_to_wasm(store, *ref_params.index_mut(ref_index)));
                        rt::scoped!(Val, t_2 = Val::with_ref(t.p()));
                        params.index_mut(i as usize).assign_move(t_2.p());
                    }
                    ref_index = ref_index.wrapping_add(1);
                }
            }
        }
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = unique_ptr::<Trap, destroyer>::new());
        if matches!(self_.arrow_mut().kind, FuncDataKind::CallbackWithEnv) {
            trap.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(rt::same_bytes::<_, unique_ptr<Trap, destroyer>>(rt::known(
                    *self_.arrow_mut().callback_with_env(),
                )(
                    self_.arrow_mut().env.raw(),
                    params.p().raw(),
                    results.p().raw(),
                )))
                .0,
            ));
        } else {
            trap.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(rt::same_bytes::<_, unique_ptr<Trap, destroyer>>(rt::known(
                    self_.arrow_mut().callback,
                )(
                    params.p().raw(),
                    results.p().raw(),
                )))
                .0,
            ));
        }
        if trap.to_bool() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    impl_mut::<_, RefImpl<Trap, JSReceiver>>(trap.get()).v8_object().deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            let ex = isolate.exception();
            isolate.clear_exception();
            return ex.ptr();
        }
        let mut p = argv;
        for i in 0..num_result_types {
            match result_types.index(i as usize).kind() {
                ValKind::I32 => {
                    write_unaligned_value(p, results.index_mut(i as usize).i32());
                    p = p.wrapping_add(4);
                }
                ValKind::I64 => {
                    write_unaligned_value(p, results.index_mut(i as usize).i64());
                    p = p.wrapping_add(8);
                }
                ValKind::F32 => {
                    write_unaligned_value(p, results.index_mut(i as usize).f32());
                    p = p.wrapping_add(4);
                }
                ValKind::F64 => {
                    write_unaligned_value(p, results.index_mut(i as usize).f64());
                    p = p.wrapping_add(8);
                }
                ValKind::EXTERNREF | ValKind::FUNCREF => {
                    let use_wasm_null = matches!(result_types.index(i as usize).kind(), ValKind::FUNCREF);
                    write_unaligned_value(
                        p,
                        wasm_ref_to_wasm_value(isolate, results.index_mut(i as usize).ref_(), use_wasm_null).ptr(),
                    );
                    p = p.wrapping_add(size_of::<usize>());
                }
            }
        }
        NULL_ADDRESS
    }
}

pub unsafe fn global_destroy_for_cxx(i0: usize) -> usize {
    Global::destroy(rt::this(Ptr::new(i0 as *mut Global)));
    0
}

pub unsafe fn global_copy_for_cxx(i0: usize) -> usize {
    let r = Global::copy(rt::this(Ptr::new(i0 as *mut Global)));
    let w_r = rt::c_words::<unique_ptr<Global, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn global_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Global::make(Ptr::new(i0 as *mut Store), Ptr::new(i1 as *mut GlobalType), Ptr::new(i2 as *mut Val));
    let w_r = rt::c_words::<unique_ptr<Global, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn global_type_for_cxx(i0: usize) -> usize {
    let r = Global::type_(rt::this(Ptr::new(i0 as *mut Global)));
    let w_r = rt::c_words::<unique_ptr<GlobalType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn global_get_for_cxx(i0: usize, i1: usize) -> usize {
    Global::get(rt::this(Ptr::new(i1 as *mut Global)), Ptr::new(i0 as *mut Val));
    i0
}

pub unsafe fn global_set_for_cxx(i0: usize, i1: usize) -> usize {
    Global::set(rt::this(Ptr::new(i0 as *mut Global)), Ptr::new(i1 as *mut Val));
    0
}

pub unsafe fn table_destroy_for_cxx(i0: usize) -> usize {
    Table::destroy(rt::this(Ptr::new(i0 as *mut Table)));
    0
}

pub unsafe fn table_copy_for_cxx(i0: usize) -> usize {
    let r = Table::copy(rt::this(Ptr::new(i0 as *mut Table)));
    let w_r = rt::c_words::<unique_ptr<Table, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn table_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Table::make(Ptr::new(i0 as *mut Store), Ptr::new(i1 as *mut TableType), Ptr::new(i2 as *mut Ref));
    let w_r = rt::c_words::<unique_ptr<Table, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn table_type_for_cxx(i0: usize) -> usize {
    let r = Table::type_(rt::this(Ptr::new(i0 as *mut Table)));
    let w_r = rt::c_words::<unique_ptr<TableType, destroyer>, 1>(r);
    w_r[0]
}

impl Table {
    /// TODO(14034): Handle types other than funcref and externref if needed.
    pub unsafe fn get(&self, index: u32) -> unique_ptr<Ref, destroyer> {
        let isolate = impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        let table = impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).v8_object();
        if index >= table.current_length() as u32 {
            return unique_ptr::new();
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let result = WasmTableObject::get(isolate, table, index);
        v8_ref_value_to_wasm(impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).store(), result)
    }
}

pub unsafe fn table_get_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Table::get(rt::this(Ptr::new(i0 as *mut Table)), i1 as u32);
    let w_r = rt::c_words::<unique_ptr<Ref, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn table_set_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Table::set(rt::this(Ptr::new(i0 as *mut Table)), i1 as u32, Ptr::new(i2 as *mut Ref));
    r as usize
}

impl Table {
    /// TODO(jkummerow): Having Table::size_t shadowing "std" size_t is ugly.
    pub unsafe fn size(&self) -> u32 {
        let isolate = impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
        impl_::<_, RefImpl<Self, WasmTableObject>>(self.p()).v8_object().current_length() as u32
    }
}

pub unsafe fn table_size_for_cxx(i0: usize) -> usize {
    let r = Table::size(rt::this(Ptr::new(i0 as *mut Table)));
    r as usize
}

pub unsafe fn table_grow_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Table::grow(rt::this(Ptr::new(i0 as *mut Table)), i1 as u32, Ptr::new(i2 as *mut Ref));
    r as usize
}

pub unsafe fn memory_destroy_for_cxx(i0: usize) -> usize {
    Memory::destroy(rt::this(Ptr::new(i0 as *mut Memory)));
    0
}

pub unsafe fn memory_copy_for_cxx(i0: usize) -> usize {
    let r = Memory::copy(rt::this(Ptr::new(i0 as *mut Memory)));
    let w_r = rt::c_words::<unique_ptr<Memory, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn memory_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Memory::make(Ptr::new(i0 as *mut Store), Ptr::new(i1 as *mut MemoryType));
    let w_r = rt::c_words::<unique_ptr<Memory, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn memory_type_for_cxx(i0: usize) -> usize {
    let r = Memory::type_(rt::this(Ptr::new(i0 as *mut Memory)));
    let w_r = rt::c_words::<unique_ptr<MemoryType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn memory_data_for_cxx(i0: usize) -> usize {
    let r = Memory::data(rt::this(Ptr::new(i0 as *mut Memory)));
    r.raw() as usize
}

pub unsafe fn memory_data_size_for_cxx(i0: usize) -> usize {
    let r = Memory::data_size(rt::this(Ptr::new(i0 as *mut Memory)));
    r as usize
}

pub unsafe fn memory_size_for_cxx(i0: usize) -> usize {
    let r = Memory::size(rt::this(Ptr::new(i0 as *mut Memory)));
    r as usize
}

pub unsafe fn memory_grow_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Memory::grow(rt::this(Ptr::new(i0 as *mut Memory)), i1 as u32);
    r as usize
}

pub unsafe fn instance_destroy_for_cxx(i0: usize) -> usize {
    Instance::destroy(rt::this(Ptr::new(i0 as *mut Instance)));
    0
}

pub unsafe fn instance_copy_for_cxx(i0: usize) -> usize {
    let r = Instance::copy(rt::this(Ptr::new(i0 as *mut Instance)));
    let w_r = rt::c_words::<unique_ptr<Instance, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn instance_make_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = Instance::make(
        Ptr::new(i0 as *mut Store),
        Ptr::new(i1 as *mut Module),
        Ptr::new(i2 as *mut vec<Ptr<Extern>>),
        Ptr::new(i3 as *mut unique_ptr<Trap, destroyer>),
    );
    let w_r = rt::c_words::<unique_ptr<Instance, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn instance_exports_for_cxx(i0: usize, i1: usize) -> usize {
    Instance::exports(rt::this(Ptr::new(i1 as *mut Instance)), Ptr::new(i0 as *mut vec<unique_ptr<Extern, destroyer>>));
    i0
}

#[unsafe(export_name = "wasm_ref_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_ref_set_host_info_with_finalizer_c(
    p0: *mut wasm_ref_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_ref_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn wasm_ref_set_host_info_with_finalizer(
    r: Ptr<wasm_ref_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    r.set_host_info(info, finalizer);
}

#[unsafe(export_name = "wasm_trap_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_trap_set_host_info_with_finalizer_c(
    p0: *mut wasm_trap_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_trap_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn wasm_trap_set_host_info_with_finalizer(
    r: Ptr<wasm_trap_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Traps

    r.set_host_info(info, finalizer);
}

#[unsafe(export_name = "wasm_foreign_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_foreign_set_host_info_with_finalizer_c(
    p0: *mut wasm_foreign_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_foreign_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn wasm_foreign_set_host_info_with_finalizer(
    r: Ptr<wasm_foreign_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Foreign Objects

    r.set_host_info(info, finalizer);
}

#[unsafe(export_name = "wasm_module_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_module_set_host_info_with_finalizer_c(
    p0: *mut wasm_module_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_module_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn wasm_module_set_host_info_with_finalizer(
    r: Ptr<wasm_module_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Modules

    r.set_host_info(info, finalizer);
}

#[unsafe(export_name = "wasm_func_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_func_set_host_info_with_finalizer_c(
    p0: *mut wasm_func_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_func_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn wasm_func_set_host_info_with_finalizer(
    r: Ptr<wasm_func_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Function Instances

    r.set_host_info(info, finalizer);
}

pub unsafe extern "C" fn wasm_callback_c(p0: *mut rt::c_void, p1: *const vec<Val>, p2: *mut vec<Val>) -> u64 {
    rt::same_bytes(wasm_callback(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2)))
}

pub unsafe fn wasm_callback(
    env: Ptr<rt::c_void>,
    args: Ptr<vec<Val>>,
    results: Ptr<vec<Val>>,
) -> unique_ptr<Trap, destroyer> {
    let f: Option<unsafe extern "C" fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t> =
        rt::c_fn_from_address::<
            Option<unsafe extern "C" fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
        >(env.raw() as usize);
    adopt_trap(Ptr::new(rt::known(f)(hide_val_vec_vec(args).raw(), hide_val_vec_vec_mut(results).raw())))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_callback_env_t {
    pub callback:
        Option<unsafe extern "C" fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
    pub env: Ptr<rt::c_void>,
    pub finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
}

pub unsafe extern "C" fn wasm_callback_with_env_c(p0: *mut rt::c_void, p1: *const vec<Val>, p2: *mut vec<Val>) -> u64 {
    rt::same_bytes(wasm_callback_with_env(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2)))
}

pub unsafe extern "C" fn wasm_callback_env_finalizer_c(p0: *mut rt::c_void) {
    wasm_callback_env_finalizer(Ptr::new(p0))
}

#[unsafe(export_name = "wasm_func_new")]
pub unsafe extern "C" fn wasm_func_new_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_functype_t,
    p2: Option<unsafe extern "C" fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
) -> *mut wasm_func_t {
    wasm_func_new(Ptr::new(p0), Ptr::new(p1), p2).raw()
}

pub unsafe fn wasm_func_new(
    store: Ptr<wasm_store_t>,
    type_: Ptr<wasm_functype_t>,
    callback: Option<unsafe extern "C" fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
) -> Ptr<wasm_func_t> {
    release_func(Ptr::to(
        &mut rt::scoped(Func::make_with_env(
            store.cast(),
            type_.cast(),
            Some(wasm_callback_c),
            Ptr::new(rt::fn_address(callback) as *mut rt::c_void),
            None,
        ))
        .0,
    ))
}

#[unsafe(export_name = "wasm_func_new_with_env")]
pub unsafe extern "C" fn wasm_func_new_with_env_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_functype_t,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
    p3: *mut rt::c_void,
    p4: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> *mut wasm_func_t {
    wasm_func_new_with_env(Ptr::new(p0), Ptr::new(p1), p2, Ptr::new(p3), p4).raw()
}

pub unsafe fn wasm_func_new_with_env(
    store: Ptr<wasm_store_t>,
    type_: Ptr<wasm_functype_t>,
    callback: Option<
        unsafe extern "C" fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t,
    >,
    env: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> Ptr<wasm_func_t> {
    let env2 = rt::new_at(
        rt::operator_new(size_of::<wasm_callback_env_t>()).cast::<wasm_callback_env_t>(),
        wasm_callback_env_t { callback, env, finalizer },
    );
    release_func(Ptr::to(
        &mut rt::scoped(Func::make_with_env(
            store.cast(),
            type_.cast(),
            Some(wasm_callback_with_env_c),
            env2.cast(),
            Some(wasm_callback_env_finalizer_c),
        ))
        .0,
    ))
}

#[unsafe(export_name = "wasm_global_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_global_set_host_info_with_finalizer_c(
    p0: *mut wasm_global_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_global_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn wasm_global_set_host_info_with_finalizer(
    r: Ptr<wasm_global_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Global Instances

    r.set_host_info(info, finalizer);
}

#[unsafe(export_name = "wasm_table_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_table_set_host_info_with_finalizer_c(
    p0: *mut wasm_table_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_table_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn wasm_table_set_host_info_with_finalizer(
    r: Ptr<wasm_table_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Table Instances

    r.set_host_info(info, finalizer);
}

#[unsafe(export_name = "wasm_memory_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_memory_set_host_info_with_finalizer_c(
    p0: *mut wasm_memory_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_memory_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn wasm_memory_set_host_info_with_finalizer(
    r: Ptr<wasm_memory_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Memory Instances

    r.set_host_info(info, finalizer);
}

#[unsafe(export_name = "wasm_extern_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_extern_set_host_info_with_finalizer_c(
    p0: *mut wasm_extern_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_extern_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn wasm_extern_set_host_info_with_finalizer(
    r: Ptr<wasm_extern_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Externals

    r.set_host_info(info, finalizer);
}

#[unsafe(export_name = "wasm_instance_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_instance_set_host_info_with_finalizer_c(
    p0: *mut wasm_instance_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_instance_set_host_info_with_finalizer(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn wasm_instance_set_host_info_with_finalizer(
    r: Ptr<wasm_instance_t>,
    info: Ptr<rt::c_void>,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Module Instances

    r.set_host_info(info, finalizer);
}
