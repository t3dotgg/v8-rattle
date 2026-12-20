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
    Config::destroy(i0 as *mut Config);
    0
}

pub unsafe fn config_make_for_cxx() -> usize {
    let r = Config::make();
    let w_r = rt::c_words::<unique_ptr<Config, destroyer>, 1>(r);
    w_r[0]
}

impl EngineImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        V8::dispose();
        V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy_platform(&raw mut (*this).platform);
    }
}

pub unsafe fn engine_destroy_for_cxx(i0: usize) -> usize {
    Engine::destroy(i0 as *mut Engine);
    0
}

impl Engine {
    pub unsafe fn make(config: *mut unique_ptr<Config, destroyer>) -> unique_ptr<Self, destroyer> {
        let engine = rt::operator_new_nothrow(size_of::<EngineImpl>()) as *mut EngineImpl;
        if !engine.is_null() {
            *engine = EngineImpl::new();
        }
        if engine.is_null() {
            return unique_ptr::new();
        }
        unique_ptr::<Platform, default_delete<Platform>>::assign_move_platform(
            &raw mut (*engine).platform,
            &mut rt::scoped(if V8_FLAGS.single_threaded.to_bool() {
                new_single_threaded_default_platform(
                    IdleTaskSupport::Disabled,
                    InProcessStackDumping::Disabled,
                    unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                )
            } else {
                new_default_platform(
                    V8_FLAGS.wasm_capi_thread_pool_size.to_i32(),
                    IdleTaskSupport::Disabled,
                    InProcessStackDumping::Disabled,
                    unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                    PriorityMode::DontApply,
                )
            })
            .0,
        );
        V8::initialize_platform((*engine).platform.get());
        V8::initialize();
        if V8_FLAGS.prof.to_bool() {
            print_f(c"--prof is currently unreliable for V8's Wasm-C-API due to fast-c-calls.\n".as_ptr(), rt::va!());
        }
        make_own::<Self>(seal_mut::<EngineImpl, Self>(engine))
    }
}

pub unsafe fn engine_make_for_cxx(i0: usize) -> usize {
    let r = Engine::make(i0 as *mut unique_ptr<Config, destroyer>);
    let w_r = rt::c_words::<unique_ptr<Engine, destroyer>, 1>(r);
    w_r[0]
}

impl StoreImpl {
    pub unsafe fn destroy(this: *mut Self) {
        {
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
            Context::exit(Local::<Context>::arrow(&Self::context(this)));
        }
        Isolate::dispose((*this).isolate);
        if !(*this).create_params.array_buffer_allocator.is_null() {
            ((**((*this).create_params.array_buffer_allocator as *const *const ArrayBufferAllocatorVtable)).delete)(
                (*this).create_params.array_buffer_allocator,
            );
        }
        CreateParams::destroy(&raw mut (*this).create_params);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedData {
    pub info: *mut rt::c_void,
    pub finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
}

impl ManagedData {
    #[inline]
    pub unsafe fn new(info: *mut rt::c_void, finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>) -> Self {
        Self { info, finalizer }
    }
}

impl StoreImpl {
    pub unsafe fn set_host_info(
        this: *mut Self,
        object: DirectHandle<Object>,
        info: *mut rt::c_void,
        finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) {
        let _isolate_scope = rt::scoped(IsolateScope::new(Self::isolate(this)));
        let _scope = rt::scoped(HandleScope::new(Self::i_isolate(this)));
        // Ideally we would specify the total size kept alive by {info} here,
        // but all we get from the embedder is a {void*}, so our best estimate
        // is the size of the metadata.
        let estimated_size: usize = size_of::<ManagedData>();
        let wrapper = DirectHandle::<Object>::from_handle_managed_data(CppGCManaged::<ManagedData>::create(
            Self::i_isolate(this),
            estimated_size,
            make_shared_void(info, finalizer),
            AllocationType::Young,
        ));
        let hash = Object::get_or_create_hash(object.deref_object(), Self::i_isolate(this)).value();
        JSWeakCollection::set(
            DirectHandle::<JSWeakCollection>::from_handle_js_weak_map((*this).host_info_map),
            object,
            wrapper,
            hash,
        );
    }
}

pub unsafe fn store_destroy_for_cxx(i0: usize) -> usize {
    Store::destroy(i0 as *mut Store);
    0
}

pub unsafe fn store_make_for_cxx(i0: usize) -> usize {
    let r = Store::make(i0 as *mut Engine);
    let w_r = rt::c_words::<unique_ptr<Store, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn val_type_destroy_for_cxx(i0: usize) -> usize {
    ValType::destroy(i0 as *mut ValType);
    0
}

pub unsafe fn val_type_make_for_cxx(i0: usize) -> usize {
    let r = ValType::make(ValKind::from_raw(i0 as u8));
    let w_r = rt::c_words::<unique_ptr<ValType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn val_type_copy_for_cxx(i0: usize) -> usize {
    let r = ValType::copy(i0 as *const ValType);
    let w_r = rt::c_words::<unique_ptr<ValType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn val_type_kind_for_cxx(i0: usize) -> usize {
    let r = ValType::kind(i0 as *const ValType);
    let w_r = rt::c_words::<ValKind, 1>(r);
    w_r[0]
}

pub unsafe fn extern_type_destroy_for_cxx(i0: usize) -> usize {
    ExternType::destroy(i0 as *mut ExternType);
    0
}

pub unsafe fn extern_type_copy_for_cxx(i0: usize) -> usize {
    let r = ExternType::copy(i0 as *const ExternType);
    let w_r = rt::c_words::<unique_ptr<ExternType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn extern_type_kind_for_cxx(i0: usize) -> usize {
    let r = ExternType::kind(i0 as *const ExternType);
    let w_r = rt::c_words::<ExternKind, 1>(r);
    w_r[0]
}

pub unsafe fn func_type_destroy_for_cxx(i0: usize) -> usize {
    FuncType::destroy(i0 as *mut FuncType);
    0
}

pub unsafe fn func_type_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        FuncType::make(i0 as *mut vec<unique_ptr<ValType, destroyer>>, i1 as *mut vec<unique_ptr<ValType, destroyer>>);
    let w_r = rt::c_words::<unique_ptr<FuncType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn func_type_copy_for_cxx(i0: usize) -> usize {
    let r = FuncType::copy(i0 as *const FuncType);
    let w_r = rt::c_words::<unique_ptr<FuncType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn func_type_params_for_cxx(i0: usize) -> usize {
    let r = FuncType::params(i0 as *const FuncType);
    r as usize
}

pub unsafe fn func_type_results_for_cxx(i0: usize) -> usize {
    let r = FuncType::results(i0 as *const FuncType);
    r as usize
}

pub unsafe fn extern_type_func_for_cxx_mut(i0: usize) -> usize {
    let r = ExternType::func_mut(i0 as *mut ExternType);
    r as usize
}

pub unsafe fn extern_type_func_for_cxx(i0: usize) -> usize {
    let r = ExternType::func(i0 as *const ExternType);
    r as usize
}

pub unsafe fn global_type_destroy_for_cxx(i0: usize) -> usize {
    GlobalType::destroy(i0 as *mut GlobalType);
    0
}

pub unsafe fn global_type_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = GlobalType::make(i0 as *mut unique_ptr<ValType, destroyer>, Mutability::from_raw(i1 as u8));
    let w_r = rt::c_words::<unique_ptr<GlobalType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn global_type_copy_for_cxx(i0: usize) -> usize {
    let r = GlobalType::copy(i0 as *const GlobalType);
    let w_r = rt::c_words::<unique_ptr<GlobalType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn global_type_content_for_cxx(i0: usize) -> usize {
    let r = GlobalType::content(i0 as *const GlobalType);
    r as usize
}

pub unsafe fn global_type_mutability_for_cxx(i0: usize) -> usize {
    let r = GlobalType::mutability(i0 as *const GlobalType);
    let w_r = rt::c_words::<Mutability, 1>(r);
    w_r[0]
}

pub unsafe fn extern_type_global_for_cxx_mut(i0: usize) -> usize {
    let r = ExternType::global_mut(i0 as *mut ExternType);
    r as usize
}

pub unsafe fn extern_type_global_for_cxx(i0: usize) -> usize {
    let r = ExternType::global(i0 as *const ExternType);
    r as usize
}

pub unsafe fn table_type_destroy_for_cxx(i0: usize) -> usize {
    TableType::destroy(i0 as *mut TableType);
    0
}

pub unsafe fn table_type_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = TableType::make(i0 as *mut unique_ptr<ValType, destroyer>, rt::from_c_words::<Limits, 1>([i1]));
    let w_r = rt::c_words::<unique_ptr<TableType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn table_type_copy_for_cxx(i0: usize) -> usize {
    let r = TableType::copy(i0 as *const TableType);
    let w_r = rt::c_words::<unique_ptr<TableType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn table_type_element_for_cxx(i0: usize) -> usize {
    let r = TableType::element(i0 as *const TableType);
    r as usize
}

pub unsafe fn table_type_limits_for_cxx(i0: usize) -> usize {
    let r = TableType::limits(i0 as *const TableType);
    r as usize
}

pub unsafe fn extern_type_table_for_cxx_mut(i0: usize) -> usize {
    let r = ExternType::table_mut(i0 as *mut ExternType);
    r as usize
}

pub unsafe fn extern_type_table_for_cxx(i0: usize) -> usize {
    let r = ExternType::table(i0 as *const ExternType);
    r as usize
}

pub unsafe fn memory_type_make_for_cxx(i0: usize) -> usize {
    let r = MemoryType::make(rt::from_c_words::<Limits, 1>([i0]));
    let w_r = rt::c_words::<unique_ptr<MemoryType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn memory_type_destroy_for_cxx(i0: usize) -> usize {
    MemoryType::destroy(i0 as *mut MemoryType);
    0
}

pub unsafe fn memory_type_copy_for_cxx(i0: usize) -> usize {
    let r = MemoryType::copy(i0 as *const MemoryType);
    let w_r = rt::c_words::<unique_ptr<MemoryType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn memory_type_limits_for_cxx(i0: usize) -> usize {
    let r = MemoryType::limits(i0 as *const MemoryType);
    r as usize
}

pub unsafe fn extern_type_memory_for_cxx_mut(i0: usize) -> usize {
    let r = ExternType::memory_mut(i0 as *mut ExternType);
    r as usize
}

pub unsafe fn extern_type_memory_for_cxx(i0: usize) -> usize {
    let r = ExternType::memory(i0 as *const ExternType);
    r as usize
}

pub unsafe fn import_type_destroy_for_cxx(i0: usize) -> usize {
    ImportType::destroy(i0 as *mut ImportType);
    0
}

pub unsafe fn import_type_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ImportType::make(i0 as *mut Name, i1 as *mut Name, i2 as *mut unique_ptr<ExternType, destroyer>);
    let w_r = rt::c_words::<unique_ptr<ImportType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn import_type_copy_for_cxx(i0: usize) -> usize {
    let r = ImportType::copy(i0 as *const ImportType);
    let w_r = rt::c_words::<unique_ptr<ImportType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn import_type_module_for_cxx(i0: usize) -> usize {
    let r = ImportType::module(i0 as *const ImportType);
    r as usize
}

pub unsafe fn import_type_name_for_cxx(i0: usize) -> usize {
    let r = ImportType::name(i0 as *const ImportType);
    r as usize
}

pub unsafe fn import_type_type_for_cxx(i0: usize) -> usize {
    let r = ImportType::type_(i0 as *const ImportType);
    r as usize
}

pub unsafe fn export_type_destroy_for_cxx(i0: usize) -> usize {
    ExportType::destroy(i0 as *mut ExportType);
    0
}

pub unsafe fn export_type_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ExportType::make(i0 as *mut Name, i1 as *mut unique_ptr<ExternType, destroyer>);
    let w_r = rt::c_words::<unique_ptr<ExportType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn export_type_copy_for_cxx(i0: usize) -> usize {
    let r = ExportType::copy(i0 as *const ExportType);
    let w_r = rt::c_words::<unique_ptr<ExportType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn export_type_name_for_cxx(i0: usize) -> usize {
    let r = ExportType::name(i0 as *const ExportType);
    r as usize
}

pub unsafe fn export_type_type_for_cxx(i0: usize) -> usize {
    let r = ExportType::type_(i0 as *const ExportType);
    r as usize
}

impl RefImpl<Ref, JSReceiver> {
    #[inline]
    pub unsafe fn set_host_info(
        this: *mut Self,
        info: *mut rt::c_void,
        finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) {
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(Self::store(this))));
        StoreImpl::set_host_info(
            Self::store(this),
            DirectHandle::<Object>::from_direct_handle_js_receiver(Self::v8_object(this)),
            info,
            finalizer,
        );
    }
}

pub unsafe fn ref_destroy_for_cxx(i0: usize) -> usize {
    Ref::destroy(i0 as *mut Ref);
    0
}

pub unsafe fn ref_copy_for_cxx(i0: usize) -> usize {
    let r = Ref::copy(i0 as *const Ref);
    let w_r = rt::c_words::<unique_ptr<Ref, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn ref_same_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Ref::same(i0 as *const Ref, i1 as *const Ref);
    r as usize
}

pub unsafe fn ref_get_host_info_for_cxx(i0: usize) -> usize {
    let r = Ref::get_host_info(i0 as *const Ref);
    r as usize
}

pub unsafe fn ref_set_host_info_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Ref::set_host_info(
        i0 as *mut Ref,
        i1 as *mut rt::c_void,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(i2),
    );
    0
}

impl Ref {
    pub unsafe fn set_host_info(
        this: *mut Self,
        info: *mut rt::c_void,
        finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) {
        RefImpl::<Self, JSReceiver>::set_host_info(impl_mut::<Self, RefImpl<Self, JSReceiver>>(this), info, finalizer);
    }
}

pub unsafe fn frame_destroy_for_cxx(i0: usize) -> usize {
    Frame::destroy(i0 as *mut Frame);
    0
}

pub unsafe fn frame_copy_for_cxx(i0: usize) -> usize {
    let r = Frame::copy(i0 as *const Frame);
    let w_r = rt::c_words::<unique_ptr<Frame, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn frame_instance_for_cxx(i0: usize) -> usize {
    let r = Frame::instance(i0 as *const Frame);
    r as usize
}

pub unsafe fn frame_func_index_for_cxx(i0: usize) -> usize {
    let r = Frame::func_index(i0 as *const Frame);
    r as usize
}

pub unsafe fn frame_func_offset_for_cxx(i0: usize) -> usize {
    let r = Frame::func_offset(i0 as *const Frame);
    r as usize
}

pub unsafe fn frame_module_offset_for_cxx(i0: usize) -> usize {
    let r = Frame::module_offset(i0 as *const Frame);
    r as usize
}

pub unsafe fn trap_destroy_for_cxx(i0: usize) -> usize {
    Trap::destroy(i0 as *mut Trap);
    0
}

pub unsafe fn trap_copy_for_cxx(i0: usize) -> usize {
    let r = Trap::copy(i0 as *const Trap);
    let w_r = rt::c_words::<unique_ptr<Trap, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn trap_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Trap::make(i0 as *mut Store, i1 as *const Name);
    let w_r = rt::c_words::<unique_ptr<Trap, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn trap_message_for_cxx(i0: usize, i1: usize) -> usize {
    Trap::message(i0 as *mut Name, i1 as *const Trap);
    i0
}

pub unsafe fn trap_origin_for_cxx(i0: usize) -> usize {
    let r = Trap::origin(i0 as *const Trap);
    let w_r = rt::c_words::<unique_ptr<Frame, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn trap_trace_for_cxx(i0: usize, i1: usize) -> usize {
    Trap::trace(i0 as *mut vec<unique_ptr<Frame, destroyer>>, i1 as *const Trap);
    i0
}

pub unsafe fn foreign_destroy_for_cxx(i0: usize) -> usize {
    Foreign::destroy(i0 as *mut Foreign);
    0
}

pub unsafe fn foreign_copy_for_cxx(i0: usize) -> usize {
    let r = Foreign::copy(i0 as *const Foreign);
    let w_r = rt::c_words::<unique_ptr<Foreign, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn foreign_make_for_cxx(i0: usize) -> usize {
    let r = Foreign::make(i0 as *mut Store);
    let w_r = rt::c_words::<unique_ptr<Foreign, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn module_destroy_for_cxx(i0: usize) -> usize {
    Module::destroy(i0 as *mut Module);
    0
}

pub unsafe fn module_copy_for_cxx(i0: usize) -> usize {
    let r = Module::copy(i0 as *const Module);
    let w_r = rt::c_words::<unique_ptr<Module, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn module_validate_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Module::validate(i0 as *mut Store, i1 as *const Name);
    r as usize
}

pub unsafe fn module_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Module::make(i0 as *mut Store, i1 as *const Name);
    let w_r = rt::c_words::<unique_ptr<Module, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn module_imports_for_cxx(i0: usize, i1: usize) -> usize {
    Module::imports(i0 as *mut vec<unique_ptr<ImportType, destroyer>>, i1 as *const Module);
    i0
}

pub unsafe fn module_exports_for_cxx(i0: usize, i1: usize) -> usize {
    Module::exports(i0 as *mut vec<unique_ptr<ExportType, destroyer>>, i1 as *const Module);
    i0
}

pub unsafe fn module_serialize_for_cxx(i0: usize, i1: usize) -> usize {
    Module::serialize(i0 as *mut Name, i1 as *const Module);
    i0
}

impl Module {
    /// We tier up all functions to TurboFan, and then serialize all TurboFan code.
    /// If no TurboFan code existed before calling this function, then the call to
    /// {serialize} may take a long time.
    pub unsafe fn serialize(ret: *mut Name, this: *const Self) {
        let isolate = RefImpl::<Self, WasmModuleObject>::isolate(impl_::<Self, RefImpl<Self, WasmModuleObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(
                RefImpl::<Self, WasmModuleObject>::v8_object(impl_::<Self, RefImpl<Self, WasmModuleObject>>(this))
                    .arrow()
                    .arrow()
                    .arrow()
            )
        );
        CompilationState::tier_up_all_functions(NativeModule::compilation_state(
            CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module),
        ));
        let wire_bytes = NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let binary_size = wire_bytes.size();
        rt::object!(
            serializer = WasmSerializer::construct(CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module))
        );
        let serial_size = WasmSerializer::get_serialized_native_module_size(serializer);
        let size_size = LEBHelper::sizeof_u64v(binary_size);
        Name::make_uninitialized(ret, size_size.wrapping_add(binary_size).wrapping_add(serial_size));
        let _buffer = rt::guard(ret);
        let mut ptr = Name::get_mut(ret);
        LEBHelper::write_u64v(&raw mut ptr as *mut *mut u8, binary_size);
        rt::memcpy(ptr as *mut rt::c_void, wire_bytes.begin() as *const rt::c_void, binary_size);
        ptr = ptr.add(binary_size);
        if !WasmSerializer::serialize_native_module(serializer, Vector::<u8>::with_data(ptr as *mut u8, serial_size)) {
            // Serialization fails if no TurboFan code is present. This may happen
            // because the module does not have any functions, or because another thread
            // modifies the {NativeModule} concurrently. In this case, the serialized
            // module just contains the wire bytes.
            {
                rt::temp!(t, Name);
                Name::make_uninitialized(t.p(), size_size.wrapping_add(binary_size));
                Name::assign_move(ret, t.live());
            }
            let mut pointer = Name::get_mut(ret);
            LEBHelper::write_u64v(&raw mut pointer as *mut *mut u8, binary_size);
            rt::memcpy(pointer as *mut rt::c_void, wire_bytes.begin() as *const rt::c_void, binary_size);
        }
        core::mem::forget(_buffer);
    }
}

pub unsafe fn module_deserialize_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Module::deserialize(i0 as *mut Store, i1 as *const Name);
    let w_r = rt::c_words::<unique_ptr<Module, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn shared_destroy_for_cxx(i0: usize) -> usize {
    Shared::destroy(i0 as *mut Shared);
    0
}

pub unsafe fn module_share_for_cxx(i0: usize) -> usize {
    let r = Module::share(i0 as *const Module);
    let w_r = rt::c_words::<unique_ptr<Shared, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn module_obtain_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Module::obtain(i0 as *mut Store, i1 as *const Shared);
    let w_r = rt::c_words::<unique_ptr<Module, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn extern_destroy_for_cxx(i0: usize) -> usize {
    Extern::destroy(i0 as *mut Extern);
    0
}

pub unsafe fn extern_copy_for_cxx(i0: usize) -> usize {
    let r = Extern::copy(i0 as *const Extern);
    let w_r = rt::c_words::<unique_ptr<Extern, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn extern_kind_for_cxx(i0: usize) -> usize {
    let r = Extern::kind(i0 as *const Extern);
    let w_r = rt::c_words::<ExternKind, 1>(r);
    w_r[0]
}

pub unsafe fn extern_type_for_cxx(i0: usize) -> usize {
    let r = Extern::type_(i0 as *const Extern);
    let w_r = rt::c_words::<unique_ptr<ExternType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn extern_func_for_cxx_mut(i0: usize) -> usize {
    let r = Extern::func_mut(i0 as *mut Extern);
    r as usize
}

pub unsafe fn extern_global_for_cxx_mut(i0: usize) -> usize {
    let r = Extern::global_mut(i0 as *mut Extern);
    r as usize
}

pub unsafe fn extern_table_for_cxx_mut(i0: usize) -> usize {
    let r = Extern::table_mut(i0 as *mut Extern);
    r as usize
}

pub unsafe fn extern_memory_for_cxx_mut(i0: usize) -> usize {
    let r = Extern::memory_mut(i0 as *mut Extern);
    r as usize
}

pub unsafe fn extern_func_for_cxx(i0: usize) -> usize {
    let r = Extern::func(i0 as *const Extern);
    r as usize
}

pub unsafe fn extern_global_for_cxx(i0: usize) -> usize {
    let r = Extern::global(i0 as *const Extern);
    r as usize
}

pub unsafe fn extern_table_for_cxx(i0: usize) -> usize {
    let r = Extern::table(i0 as *const Extern);
    r as usize
}

pub unsafe fn extern_memory_for_cxx(i0: usize) -> usize {
    let r = Extern::memory(i0 as *const Extern);
    r as usize
}

pub unsafe fn func_destroy_for_cxx(i0: usize) -> usize {
    Func::destroy(i0 as *mut Func);
    0
}

pub unsafe fn func_copy_for_cxx(i0: usize) -> usize {
    let r = Func::copy(i0 as *const Func);
    let w_r = rt::c_words::<unique_ptr<Func, destroyer>, 1>(r);
    w_r[0]
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncData {
    pub store: *mut Store,
    pub type_: unique_ptr<FuncType, destroyer>,
    pub kind: FuncDataKind,
    pub callback: Option<unsafe extern "C" fn(*const vec<Val>, *mut vec<Val>) -> usize>,
    pub finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub env: *mut rt::c_void,
}

impl FuncData {
    #[inline(always)]
    pub unsafe fn callback_with_env(
        &self,
    ) -> *mut Option<unsafe extern "C" fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> usize> {
        &raw const self.callback
            as *mut Option<unsafe extern "C" fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> usize>
    }
}

pub unsafe fn func_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Func::make(
        i0 as *mut Store,
        i1 as *const FuncType,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const vec<Val>, *mut vec<Val>) -> usize>>(i2),
    );
    let w_r = rt::c_words::<unique_ptr<Func, destroyer>, 1>(r);
    w_r[0]
}

impl Func {
    pub unsafe fn make(
        store: *mut Store,
        type_: *const FuncType,
        callback: Option<unsafe extern "C" fn(*const vec<Val>, *mut vec<Val>) -> usize>,
    ) -> unique_ptr<Self, destroyer> {
        rt::scoped!(
            shared_ptr<FuncData>,
            data = make_shared_0::<
                *mut Store,
                *const FuncType,
                FuncDataKind,
                FuncData,
                *mut *mut Store,
                *mut *const FuncType,
                FuncDataKind,
            >(store, type_, FuncDataKind::Callback)
        );
        (*data.arrow()).callback = callback;
        make_func(store, <shared_ptr<FuncData>>::new_copy(data))
    }
}

pub unsafe fn func_make_for_cxx_with_env(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = Func::make_with_env(
        i0 as *mut Store,
        i1 as *const FuncType,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> usize>>(i2),
        i3 as *mut rt::c_void,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(i4),
    );
    let w_r = rt::c_words::<unique_ptr<Func, destroyer>, 1>(r);
    w_r[0]
}

impl Func {
    pub unsafe fn make_with_env(
        store: *mut Store,
        type_: *const FuncType,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, *const vec<Val>, *mut vec<Val>) -> usize>,
        env: *mut rt::c_void,
        finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) -> unique_ptr<Self, destroyer> {
        rt::scoped!(
            shared_ptr<FuncData>,
            data = make_shared_0::<
                *mut Store,
                *const FuncType,
                FuncDataKind,
                FuncData,
                *mut *mut Store,
                *mut *const FuncType,
                FuncDataKind,
            >(store, type_, FuncDataKind::CallbackWithEnv)
        );
        *(*data.arrow()).callback_with_env() = callback;
        (*data.arrow()).env = env;
        (*data.arrow()).finalizer = finalizer;
        make_func(store, <shared_ptr<FuncData>>::new_copy(data))
    }
}

pub unsafe fn func_type_for_cxx(i0: usize) -> usize {
    let r = Func::type_(i0 as *const Func);
    let w_r = rt::c_words::<unique_ptr<FuncType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn func_param_arity_for_cxx(i0: usize) -> usize {
    let r = Func::param_arity(i0 as *const Func);
    r as usize
}

pub unsafe fn func_result_arity_for_cxx(i0: usize) -> usize {
    let r = Func::result_arity(i0 as *const Func);
    r as usize
}

pub unsafe fn call_wasm_capi_function(
    data: Tagged<WasmCapiFunctionData>,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    rt::scoped!(
        CppGCManagedPtr<FuncData>,
        func_data = CppGCManaged::<FuncData>::ptr::<{ TypeIdForManaged::<FuncData>::VALUE as u32 }>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<FuncData>>, CppGCManaged<FuncData>, CppGCManagedBase>(
                WasmCapiFunctionData::embedder_data(data.arrow())
            )
            .arrow()
        )
    );
    if matches!((*CppGCManagedPtr::<FuncData>::arrow_mut(&raw mut func_data)).kind, FuncDataKind::Callback) {
        return rt::same_bytes(rt::known((*CppGCManagedPtr::<FuncData>::arrow_mut(&raw mut func_data)).callback)(
            args, results,
        ));
    }
    rt::same_bytes(rt::known(*(*CppGCManagedPtr::<FuncData>::arrow_mut(&raw mut func_data)).callback_with_env())(
        (*CppGCManagedPtr::<FuncData>::arrow_mut(&raw mut func_data)).env,
        args,
        results,
    ))
}

pub unsafe fn func_call_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Func::call(i0 as *const Func, i1 as *const vec<Val>, i2 as *mut vec<Val>);
    let w_r = rt::c_words::<unique_ptr<Trap, destroyer>, 1>(r);
    w_r[0]
}

impl FuncData {
    pub unsafe fn v8_callback(host_data_foreign: usize, argv: usize) -> usize {
        rt::scoped!(
            CppGCManagedPtr<Self>,
            self_ = CppGCManaged::<Self>::ptr::<{ TypeIdForManaged::<Self>::VALUE as u32 }>(
                cast::<TaggedObject, Tagged<CppGCManaged<Self>>, CppGCManaged<Self>, Object>(TaggedObject::with_o(
                    host_data_foreign
                ))
                .arrow()
            )
        );
        let store = impl_mut::<Store, StoreImpl>((*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).store);
        let isolate = StoreImpl::i_isolate(store);
        let _isolate_scope = rt::scoped(IsolateScope::new(StoreImpl::isolate(store)));
        let _scope = rt::scoped(HandleScope::new(isolate));
        isolate::Isolate::set_context(
            isolate,
            <Tagged<contexts::Context>>::from_tagged::<NativeContext>(
                Utils::open_direct_handle_context(Local::<Context>::deref(&StoreImpl::context(store))).deref(),
            ),
        );
        let param_types = FuncType::params((*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).type_.arrow());
        let result_types = FuncType::results((*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).type_.arrow());
        let num_param_types = vec::<unique_ptr<ValType, destroyer>>::size(param_types) as i32;
        let num_result_types = vec::<unique_ptr<ValType, destroyer>>::size(result_types) as i32;
        let mut params = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut params, num_param_types as usize);
        let _params = rt::guard(&raw mut params);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut results, num_result_types as usize);
        let _results = rt::guard(&raw mut results);
        rt::scoped!(DirectHandleVector<Object>, ref_params = DirectHandleVector::<Object>::new(isolate));
        let mut p = argv;
        for i in 0..num_param_types {
            match ValType::kind((*vec::<unique_ptr<ValType, destroyer>>::index(param_types, i as usize)).arrow()) {
                ValKind::I32 => {
                    {
                        rt::temp!(t, Val);
                        *t.p() = Val::with_i(read_unaligned_value::<i32>(p));
                        let a = t.live();
                        Val::assign_move(vec::<Val>::index_mut(&raw mut params, i as usize), a);
                    }
                    p = p.wrapping_add(4);
                }
                ValKind::I64 => {
                    {
                        rt::temp!(t, Val);
                        *t.p() = Val::with_i_isize(read_unaligned_value::<isize>(p));
                        let a = t.live();
                        Val::assign_move(vec::<Val>::index_mut(&raw mut params, i as usize), a);
                    }
                    p = p.wrapping_add(8);
                }
                ValKind::F32 => {
                    {
                        rt::temp!(t, Val);
                        *t.p() = Val::with_z(read_unaligned_value::<f32>(p));
                        let a = t.live();
                        Val::assign_move(vec::<Val>::index_mut(&raw mut params, i as usize), a);
                    }
                    p = p.wrapping_add(4);
                }
                ValKind::F64 => {
                    {
                        rt::temp!(t, Val);
                        *t.p() = Val::with_z_f64(read_unaligned_value::<f64>(p));
                        let a = t.live();
                        Val::assign_move(vec::<Val>::index_mut(&raw mut params, i as usize), a);
                    }
                    p = p.wrapping_add(8);
                }
                ValKind::EXTERNREF | ValKind::FUNCREF => {
                    let raw = read_unaligned_value::<usize>(p);
                    p = p.wrapping_add(size_of::<usize>());
                    DirectHandleVector::<Object>::emplace_back::<TaggedObject>(
                        &raw mut ref_params,
                        TaggedObject::with_o(raw),
                        isolate,
                    );
                }
            }
        }
        if !DirectHandleVector::<Object>::empty(&raw const ref_params) {
            let mut ref_index: usize = 0;
            for i in 0..num_param_types {
                if ValType::is_ref((*vec::<unique_ptr<ValType, destroyer>>::index(param_types, i as usize)).arrow()) {
                    {
                        rt::temp!(t, unique_ptr<Ref, destroyer>);
                        rt::temp!(t_2, Val);
                        *t.p() = v8_ref_value_to_wasm(
                            store,
                            *DirectHandleVector::<Object>::index_mut(&raw mut ref_params, ref_index),
                        );
                        *t_2.p() = Val::with_r(t.live());
                        let a = t_2.live();
                        Val::assign_move(vec::<Val>::index_mut(&raw mut params, i as usize), a);
                    }
                    ref_index = ref_index.wrapping_add(1);
                }
            }
        }
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = unique_ptr::<Trap, destroyer>::new());
        if matches!((*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).kind, FuncDataKind::CallbackWithEnv) {
            unique_ptr::<Trap, destroyer>::assign_move::<(), (), ()>(
                &raw mut trap,
                &mut rt::scoped(rt::same_bytes::<_, unique_ptr<Trap, destroyer>>(rt::known(
                    *(*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).callback_with_env(),
                )(
                    (*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).env,
                    &raw const params,
                    &raw mut results,
                )))
                .0,
            );
        } else {
            unique_ptr::<Trap, destroyer>::assign_move::<(), (), ()>(
                &raw mut trap,
                &mut rt::scoped(rt::same_bytes::<_, unique_ptr<Trap, destroyer>>(rt::known(
                    (*CppGCManagedPtr::<Self>::arrow_mut(&raw mut self_)).callback,
                )(
                    &raw const params,
                    &raw mut results,
                )))
                .0,
            );
        }
        if trap.to_bool() {
            isolate::Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    RefImpl::<Trap, JSReceiver>::v8_object(impl_mut::<Trap, RefImpl<Trap, JSReceiver>>(trap.get()))
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            let ex = isolate::Isolate::exception(isolate);
            isolate::Isolate::clear_exception(isolate);
            return ex.base.ptr();
        }
        let mut p = argv;
        for i in 0..num_result_types {
            match ValType::kind((*vec::<unique_ptr<ValType, destroyer>>::index(result_types, i as usize)).arrow()) {
                ValKind::I32 => {
                    write_unaligned_value::<i32>(p, Val::i32(vec::<Val>::index_mut(&raw mut results, i as usize)));
                    p = p.wrapping_add(4);
                }
                ValKind::I64 => {
                    write_unaligned_value::<isize>(p, Val::i64(vec::<Val>::index_mut(&raw mut results, i as usize)));
                    p = p.wrapping_add(8);
                }
                ValKind::F32 => {
                    write_unaligned_value::<f32>(p, Val::f32(vec::<Val>::index_mut(&raw mut results, i as usize)));
                    p = p.wrapping_add(4);
                }
                ValKind::F64 => {
                    write_unaligned_value::<f64>(p, Val::f64(vec::<Val>::index_mut(&raw mut results, i as usize)));
                    p = p.wrapping_add(8);
                }
                ValKind::EXTERNREF | ValKind::FUNCREF => {
                    let use_wasm_null = matches!(
                        ValType::kind(
                            (*vec::<unique_ptr<ValType, destroyer>>::index(result_types, i as usize)).arrow()
                        ),
                        ValKind::FUNCREF
                    );
                    write_unaligned_value::<usize>(
                        p,
                        wasm_ref_to_wasm_value(
                            isolate,
                            Val::ref_(vec::<Val>::index_mut(&raw mut results, i as usize)),
                            use_wasm_null,
                        )
                        .base
                        .ptr(),
                    );
                    p = p.wrapping_add(size_of::<usize>());
                }
            }
        }
        NULL_ADDRESS
    }
}

pub unsafe fn global_destroy_for_cxx(i0: usize) -> usize {
    Global::destroy(i0 as *mut Global);
    0
}

pub unsafe fn global_copy_for_cxx(i0: usize) -> usize {
    let r = Global::copy(i0 as *const Global);
    let w_r = rt::c_words::<unique_ptr<Global, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn global_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Global::make(i0 as *mut Store, i1 as *const GlobalType, i2 as *const Val);
    let w_r = rt::c_words::<unique_ptr<Global, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn global_type_for_cxx(i0: usize) -> usize {
    let r = Global::type_(i0 as *const Global);
    let w_r = rt::c_words::<unique_ptr<GlobalType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn global_get_for_cxx(i0: usize, i1: usize) -> usize {
    Global::get(i0 as *mut Val, i1 as *const Global);
    i0
}

pub unsafe fn global_set_for_cxx(i0: usize, i1: usize) -> usize {
    Global::set(i0 as *mut Global, i1 as *const Val);
    0
}

pub unsafe fn table_destroy_for_cxx(i0: usize) -> usize {
    Table::destroy(i0 as *mut Table);
    0
}

pub unsafe fn table_copy_for_cxx(i0: usize) -> usize {
    let r = Table::copy(i0 as *const Table);
    let w_r = rt::c_words::<unique_ptr<Table, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn table_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Table::make(i0 as *mut Store, i1 as *const TableType, i2 as *const Ref);
    let w_r = rt::c_words::<unique_ptr<Table, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn table_type_for_cxx(i0: usize) -> usize {
    let r = Table::type_(i0 as *const Table);
    let w_r = rt::c_words::<unique_ptr<TableType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn table_get_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Table::get(i0 as *const Table, i1 as u32);
    let w_r = rt::c_words::<unique_ptr<Ref, destroyer>, 1>(r);
    w_r[0]
}

impl Table {
    /// TODO(14034): Handle types other than funcref and externref if needed.
    pub unsafe fn get(this: *const Self, index: u32) -> unique_ptr<Ref, destroyer> {
        let isolate = RefImpl::<Self, WasmTableObject>::isolate(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        let table = RefImpl::<Self, WasmTableObject>::v8_object(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        if index >= WasmTableObject::current_length(table.arrow().arrow().arrow()) as u32 {
            return unique_ptr::new();
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let result = WasmTableObject::get(isolate, table, index);
        v8_ref_value_to_wasm(
            RefImpl::<Self, WasmTableObject>::store(impl_::<Self, RefImpl<Self, WasmTableObject>>(this)),
            result,
        )
    }
}

pub unsafe fn table_set_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Table::set(i0 as *mut Table, i1 as u32, i2 as *const Ref);
    r as usize
}

pub unsafe fn table_size_for_cxx(i0: usize) -> usize {
    let r = Table::size(i0 as *const Table);
    r as usize
}

impl Table {
    /// TODO(jkummerow): Having Table::size_t shadowing "std" size_t is ugly.
    pub unsafe fn size(this: *const Self) -> u32 {
        let isolate = RefImpl::<Self, WasmTableObject>::isolate(impl_::<Self, RefImpl<Self, WasmTableObject>>(this));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
        WasmTableObject::current_length(
            RefImpl::<Self, WasmTableObject>::v8_object(impl_::<Self, RefImpl<Self, WasmTableObject>>(this))
                .arrow()
                .arrow()
                .arrow(),
        ) as u32
    }
}

pub unsafe fn table_grow_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Table::grow(i0 as *mut Table, i1 as u32, i2 as *const Ref);
    r as usize
}

pub unsafe fn memory_destroy_for_cxx(i0: usize) -> usize {
    Memory::destroy(i0 as *mut Memory);
    0
}

pub unsafe fn memory_copy_for_cxx(i0: usize) -> usize {
    let r = Memory::copy(i0 as *const Memory);
    let w_r = rt::c_words::<unique_ptr<Memory, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn memory_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Memory::make(i0 as *mut Store, i1 as *const MemoryType);
    let w_r = rt::c_words::<unique_ptr<Memory, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn memory_type_for_cxx(i0: usize) -> usize {
    let r = Memory::type_(i0 as *const Memory);
    let w_r = rt::c_words::<unique_ptr<MemoryType, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn memory_data_for_cxx(i0: usize) -> usize {
    let r = Memory::data(i0 as *const Memory);
    r as usize
}

pub unsafe fn memory_data_size_for_cxx(i0: usize) -> usize {
    let r = Memory::data_size(i0 as *const Memory);
    r as usize
}

pub unsafe fn memory_size_for_cxx(i0: usize) -> usize {
    let r = Memory::size(i0 as *const Memory);
    r as usize
}

pub unsafe fn memory_grow_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Memory::grow(i0 as *mut Memory, i1 as u32);
    r as usize
}

pub unsafe fn instance_destroy_for_cxx(i0: usize) -> usize {
    Instance::destroy(i0 as *mut Instance);
    0
}

pub unsafe fn instance_copy_for_cxx(i0: usize) -> usize {
    let r = Instance::copy(i0 as *const Instance);
    let w_r = rt::c_words::<unique_ptr<Instance, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn instance_make_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = Instance::make(
        i0 as *mut Store,
        i1 as *const Module,
        i2 as *const vec<*mut Extern>,
        i3 as *mut unique_ptr<Trap, destroyer>,
    );
    let w_r = rt::c_words::<unique_ptr<Instance, destroyer>, 1>(r);
    w_r[0]
}

pub unsafe fn instance_exports_for_cxx(i0: usize, i1: usize) -> usize {
    Instance::exports(i0 as *mut vec<unique_ptr<Extern, destroyer>>, i1 as *const Instance);
    i0
}

#[unsafe(export_name = "wasm_ref_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_ref_set_host_info_with_finalizer_c(
    p0: *mut wasm_ref_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_ref_set_host_info_with_finalizer(p0, p1, p2)
}

pub unsafe fn wasm_ref_set_host_info_with_finalizer(
    r: *mut wasm_ref_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[unsafe(export_name = "wasm_trap_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_trap_set_host_info_with_finalizer_c(
    p0: *mut wasm_trap_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_trap_set_host_info_with_finalizer(p0, p1, p2)
}

pub unsafe fn wasm_trap_set_host_info_with_finalizer(
    r: *mut wasm_trap_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Traps

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[unsafe(export_name = "wasm_foreign_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_foreign_set_host_info_with_finalizer_c(
    p0: *mut wasm_foreign_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_foreign_set_host_info_with_finalizer(p0, p1, p2)
}

pub unsafe fn wasm_foreign_set_host_info_with_finalizer(
    r: *mut wasm_foreign_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Foreign Objects

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[unsafe(export_name = "wasm_module_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_module_set_host_info_with_finalizer_c(
    p0: *mut wasm_module_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_module_set_host_info_with_finalizer(p0, p1, p2)
}

pub unsafe fn wasm_module_set_host_info_with_finalizer(
    r: *mut wasm_module_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Modules

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[unsafe(export_name = "wasm_func_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_func_set_host_info_with_finalizer_c(
    p0: *mut wasm_func_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_func_set_host_info_with_finalizer(p0, p1, p2)
}

pub unsafe fn wasm_func_set_host_info_with_finalizer(
    r: *mut wasm_func_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Function Instances

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

pub unsafe extern "C" fn wasm_callback_c(p0: *mut rt::c_void, p1: *const vec<Val>, p2: *mut vec<Val>) -> usize {
    rt::same_bytes(wasm_callback(p0, p1, p2))
}

pub unsafe fn wasm_callback(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    let f: Option<unsafe extern "C" fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t> =
        rt::c_fn_from_address::<
            Option<unsafe extern "C" fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
        >(env as usize);
    adopt_trap(rt::known(f)(hide_val_vec_vec(args), hide_val_vec_vec_mut(results)))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_callback_env_t {
    pub callback:
        Option<unsafe extern "C" fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
    pub env: *mut rt::c_void,
    pub finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
}

pub unsafe extern "C" fn wasm_callback_with_env_c(
    p0: *mut rt::c_void,
    p1: *const vec<Val>,
    p2: *mut vec<Val>,
) -> usize {
    rt::same_bytes(wasm_callback_with_env(p0, p1, p2))
}

pub unsafe extern "C" fn wasm_callback_env_finalizer_c(p0: *mut rt::c_void) { wasm_callback_env_finalizer(p0) }

#[unsafe(export_name = "wasm_func_new")]
pub unsafe extern "C" fn wasm_func_new_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_functype_t,
    p2: Option<unsafe extern "C" fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
) -> *mut wasm_func_t {
    wasm_func_new(p0, p1, p2)
}

pub unsafe fn wasm_func_new(
    store: *mut wasm_store_t,
    type_: *const wasm_functype_t,
    callback: Option<unsafe extern "C" fn(*const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
) -> *mut wasm_func_t {
    release_func(
        &mut rt::scoped(Func::make_with_env(
            store as *mut Store,
            type_ as *const FuncType,
            Some(wasm_callback_c),
            rt::fn_address(callback) as *mut rt::c_void,
            None,
        ))
        .0,
    )
}

#[unsafe(export_name = "wasm_func_new_with_env")]
pub unsafe extern "C" fn wasm_func_new_with_env_c(
    p0: *mut wasm_store_t,
    p1: *const wasm_functype_t,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t>,
    p3: *mut rt::c_void,
    p4: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> *mut wasm_func_t {
    wasm_func_new_with_env(p0, p1, p2, p3, p4)
}

pub unsafe fn wasm_func_new_with_env(
    store: *mut wasm_store_t,
    type_: *const wasm_functype_t,
    callback: Option<
        unsafe extern "C" fn(*mut rt::c_void, *const wasm_val_vec_t, *mut wasm_val_vec_t) -> *mut wasm_trap_t,
    >,
    env: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> *mut wasm_func_t {
    let env2 = rt::new_at(
        rt::operator_new(size_of::<wasm_callback_env_t>()) as *mut wasm_callback_env_t,
        wasm_callback_env_t { callback, env, finalizer },
    );
    release_func(
        &mut rt::scoped(Func::make_with_env(
            store as *mut Store,
            type_ as *const FuncType,
            Some(wasm_callback_with_env_c),
            env2 as *mut rt::c_void,
            Some(wasm_callback_env_finalizer_c),
        ))
        .0,
    )
}

#[unsafe(export_name = "wasm_global_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_global_set_host_info_with_finalizer_c(
    p0: *mut wasm_global_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_global_set_host_info_with_finalizer(p0, p1, p2)
}

pub unsafe fn wasm_global_set_host_info_with_finalizer(
    r: *mut wasm_global_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Global Instances

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[unsafe(export_name = "wasm_table_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_table_set_host_info_with_finalizer_c(
    p0: *mut wasm_table_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_table_set_host_info_with_finalizer(p0, p1, p2)
}

pub unsafe fn wasm_table_set_host_info_with_finalizer(
    r: *mut wasm_table_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Table Instances

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[unsafe(export_name = "wasm_memory_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_memory_set_host_info_with_finalizer_c(
    p0: *mut wasm_memory_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_memory_set_host_info_with_finalizer(p0, p1, p2)
}

pub unsafe fn wasm_memory_set_host_info_with_finalizer(
    r: *mut wasm_memory_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Memory Instances

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[unsafe(export_name = "wasm_extern_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_extern_set_host_info_with_finalizer_c(
    p0: *mut wasm_extern_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_extern_set_host_info_with_finalizer(p0, p1, p2)
}

pub unsafe fn wasm_extern_set_host_info_with_finalizer(
    r: *mut wasm_extern_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Externals

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}

#[unsafe(export_name = "wasm_instance_set_host_info_with_finalizer")]
pub unsafe extern "C" fn wasm_instance_set_host_info_with_finalizer_c(
    p0: *mut wasm_instance_t,
    p1: *mut rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    wasm_instance_set_host_info_with_finalizer(p0, p1, p2)
}

pub unsafe fn wasm_instance_set_host_info_with_finalizer(
    r: *mut wasm_instance_t,
    info: *mut rt::c_void,
    finalizer: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) {
    // Module Instances

    Ref::set_host_info(r as *mut Ref, info, finalizer);
}
