// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-arraybuffer.cc

use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_maybe::Maybe_f64;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_908c5;
use crate::lib::__optional::nullopt_t::nullopt_;
use crate::src::base::atomicops::Relaxed_Memcpy;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal};
use crate::src::base::strong_alias::{HasGuardRegions, InitializedFlag, ResizableFlag, SharedFlag};
use crate::src::base::vector::VectorOf_array_DirectHandle_Object_1_ref;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::CmpEQImpl_SharedFlag_ref_SharedFlag_ref;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_BackingStore_43bf7;
use crate::src::copies::lib::__optional::optional::{optional_DisallowSandboxAccess, optional_MessageTemplate};
use crate::src::copies::lib::__utility::pair::{get_0_6b9b, get_1_b534, pair_3721};
use crate::src::copies::lib::array::array_DirectHandle_Object_1;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_JSAny, DirectHandle_JSArrayBuffer, DirectHandle_JSFunction,
    DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object, DirectHandle_String_,
    HandleScope, direct_handle_String_,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_JSArrayBuffer;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::TryNumberToSize;
use crate::src::objects::backing_store::{BackingStore, grow_mode, wasm_memory_flag};
use crate::src::objects::casting::{
    Cast_JSArrayBuffer_07a1, Cast_JSArrayBuffer_JSAny_Handle, Cast_JSArrayBuffer_a9d4,
    Cast_JSReceiver_HeapObject_Handle, Cast_JSReceiver_JSAny_Handle, Cast_JSReceiver_Object_DirectHandle,
    Cast_WasmMemoryObject_a17e,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::{IsJSArrayBuffer, IsJSArrayBuffer_Tagged_HeapObject, IsWasmMemoryObject};
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::memcopy::CopyBytes_u8;
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_objects::WasmMemoryObject;

// Tries to allocate a BackingStore given the input configuration. Either
// returns the BackingStore or a message template that should be thrown as
// RangeError.
pub unsafe fn TryAllocateBackingStore(
    isolate: *mut Isolate,
    shared: SharedFlag,
    resizable: ResizableFlag,
    length: DirectHandle_Object,
    max_length: DirectHandle_Object,
    initialized: InitializedFlag,
) -> pair_3721 {
    rt::local!(no_js, DisallowJavascriptExecution);
    DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
    let _no_js = rt::guard(no_js);
    let mut byte_length: usize = 0;
    let mut max_byte_length: usize = 0;
    let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_default_delete_BackingStore_0();
    let _backing_store = rt::guard(&raw mut backing_store);
    let this_1 = Isolate::array_buffer_allocator(isolate) as *const ArrayBuffer_Allocator;
    let max_allocatable: usize = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).MaxAllocationSize)(this_1);
    if !TryNumberToSize(length.op_deref(), &raw mut byte_length) || byte_length > max_allocatable {
        return pair_3721::new_mutrtcvoid_MessageTemplate_0(
            &mut std::ptr::null_mut::<rt::c_void>(),
            message_template::kInvalidArrayBufferLength,
        );
    }
    if !*ResizableFlag::to_bool_ref(&raw const resizable) {
        __Cr_unique_ptr_BackingStore_43bf7::op_assign(
            &raw mut backing_store,
            &mut rt::scoped(BackingStore::Allocate(isolate, byte_length, shared, initialized)).0,
        );
    } else {
        if !TryNumberToSize(max_length.op_deref(), &raw mut max_byte_length) || max_byte_length > max_allocatable {
            return pair_3721::new_mutrtcvoid_MessageTemplate_0(
                &mut std::ptr::null_mut::<rt::c_void>(),
                message_template::kInvalidArrayBufferMaxLength,
            );
        }
        if byte_length > max_byte_length {
            return pair_3721::new_mutrtcvoid_MessageTemplate_0(
                &mut std::ptr::null_mut::<rt::c_void>(),
                message_template::kInvalidArrayBufferMaxLength,
            );
        }
        let mut page_size: usize = 0;
        let mut initial_pages: usize = 0;
        let mut max_pages: usize = 0;
        let maybe_range_error = JSArrayBuffer::GetResizableBackingStorePageConfigurationImpl(
            isolate,
            byte_length,
            max_byte_length,
            &raw mut page_size,
            &raw mut initial_pages,
            &raw mut max_pages,
        );
        if maybe_range_error.base.base.base.base.base.has_value() {
            return pair_3721::new_mutrtcvoid_MessageTemplate_ref_0(
                &mut std::ptr::null_mut::<rt::c_void>(),
                *optional_MessageTemplate::value_const(&raw const maybe_range_error),
            );
        }
        __Cr_unique_ptr_BackingStore_43bf7::op_assign(
            &raw mut backing_store,
            &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                isolate,
                byte_length,
                max_byte_length,
                page_size,
                initial_pages,
                max_pages,
                wasm_memory_flag::kNotWasm,
                shared,
                HasGuardRegions::new(false),
            ))
            .0,
        );
    }
    // Range errors bailed out earlier; only the failing allocation needs to be
    // caught here.
    if !backing_store.to_bool() {
        return pair_3721::new_mutrtcvoid_MessageTemplate_0(
            &mut std::ptr::null_mut::<rt::c_void>(),
            message_template::kArrayBufferAllocationFailed,
        );
    }
    pair_3721::new_858a(&raw mut backing_store, nullopt_.p())
}

pub unsafe fn ConstructBuffer(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_JSReceiver,
    length: DirectHandle_Object,
    max_length: DirectHandle_Object,
    initialized: InitializedFlag,
) -> Tagged_Object {
    // We first try to convert the sizes and collect any possible range errors. If
    // no errors are observable we create the BackingStore before the
    // JSArrayBuffer to avoid a complex dance during setup. We then always create
    // the AB before throwing a possible error as the creation is observable.
    let shared = SharedFlag::base_new_bool_ref_758fd(
        target.op_deref().base.base.op_ne_1_usize(
            Context::array_buffer_fun(
                JSFunction::native_context(target.op_arrow().op_arrow().op_arrow()).op_arrow() as *const Context
            )
            .base
            .base,
        ),
    );
    let resizable: ResizableFlag =
        if max_length.is_null() { ResizableFlag::new(false) } else { ResizableFlag::new(true) };
    // BackingStore allocation may GC which is not observable itself.
    let mut parts = TryAllocateBackingStore(isolate, shared, resizable, length, max_length, initialized);
    let unused_ = rt::guard(&raw mut parts);
    let backing_store: *mut __Cr_unique_ptr_BackingStore_43bf7 = get_0_6b9b(&raw mut parts);
    let range_error: *mut optional_MessageTemplate = get_1_b534(&raw mut parts);
    let mut result = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !JSObject::New(
        target,
        new_target,
        DirectHandle_AllocationSite::new(),
        new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
    )
    .To_JSObject_DirectHandle_JSObject_ptr(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let array_buffer = Cast_JSArrayBuffer_07a1(result, SourceLocation::CurrentIfDebug());
    let backing_store_creation_failed: bool = !(*backing_store).to_bool();
    JSArrayBuffer::Setup(
        array_buffer.op_arrow().op_arrow().op_arrow(),
        shared,
        if backing_store_creation_failed { ResizableFlag::new(false) } else { resizable },
        __Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(backing_store),
        isolate,
        Tagged_MaybeObject::new_Smi(JSArrayBuffer::kNoView),
    );
    if backing_store_creation_failed {
        rt::check!((*range_error).base.base.base.base.base.has_value(), V8_Fatal, c"range_error.has_value()");
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate___2), *optional_MessageTemplate::value(range_error))
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(array_buffer.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ArrayBufferConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    direct_handle_String_(
                        SharedFunctionInfo::Name(
                            JSFunction::shared(target.op_arrow().op_arrow().op_arrow()).op_arrow(),
                        ),
                        isolate,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let length = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut number_length = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !Object::ToInteger_Object_DirectHandle(isolate, length).To_Object(&raw mut number_length) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    if Object::NumberValue_Tagged_Object(number_length.op_deref()) < 0.0 {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate___3), message_template::kInvalidArrayBufferLength)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut number_max_length = DirectHandle_Object::new();
    let mut max_length = DirectHandle_Object::new();
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let isolate___4 = isolate;
    if !JSObject::ReadFromOptionsBag(
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::max_byte_length_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory)),
        isolate,
    )
    .To_Object(&raw mut max_length)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    if !IsUndefined(max_length.op_deref()) {
        if target.op_deref().base.base.op_eq_1_usize(
            Context::array_buffer_fun(
                JSFunction::native_context(target.op_arrow().op_arrow().op_arrow()).op_arrow() as *const Context
            )
            .base
            .base,
        ) {
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kResizableArrayBuffer);
        } else {
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kGrowableSharedArrayBuffer);
        }
        let isolate___5 = isolate;
        if !Object::ToInteger_Object_DirectHandle(isolate, max_length).To_Object(&raw mut number_max_length) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
            );
        }
        if Object::NumberValue_Tagged_Object(number_length.op_deref())
            > Object::NumberValue_Tagged_Object(number_max_length.op_deref())
        {
            let isolate___6 = isolate;
            return Isolate::Throw(
                isolate___6,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(
                        Isolate::factory(isolate___6),
                        message_template::kInvalidArrayBufferMaxLength,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    ConstructBuffer(isolate, target, new_target, number_length, number_max_length, InitializedFlag::new(true))
}

impl CppBuiltin {
    pub unsafe fn ArrayBufferConstructor_DoNotInitialize(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferConstructor_DoNotInitialize(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferConstructor_DoNotInitialize(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSFunction::new_Tagged_JSFunction(
        Context::array_buffer_fun(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
        isolate,
    );
    let length = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    ConstructBuffer(
        isolate,
        target,
        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(target),
        length,
        DirectHandle_Object::new(),
        InitializedFlag::new(false),
    )
}

pub unsafe fn SliceHelper(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    kMethodName: *const i8,
    is_shared: bool,
    to_immutable: bool,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let start = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    let end = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    if !IsJSArrayBuffer(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer =
        Cast_JSArrayBuffer_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    if *SharedFlag::base_value_6fe38(&mut JSArrayBuffer::is_shared(array_buffer.op_arrow().op_arrow())) != is_shared {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__5668(
                    Isolate::factory(isolate___2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    array_buffer,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // * [AB] If IsDetachedBuffer(buffer) is true, throw a TypeError exception.
    if !is_shared && JSArrayBuffer::was_detached(array_buffer.op_arrow().op_arrow()) {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___3),
                    message_template::kTypedArrayDetachedErrorOperation,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // * [AB] Let len be O.[[ArrayBufferByteLength]].
    // * [SAB] Let len be O.[[ArrayBufferByteLength]].
    let len = JSArrayBuffer::GetByteLength(array_buffer.op_arrow().op_arrow()) as f64;
    // * Let relativeStart be ? ToInteger(start).
    let mut relative_start = 0.0f64;
    let isolate___4 = isolate;
    if !Maybe_f64::To(&Object::IntegerValue_Object_DirectHandle(isolate, start), &raw mut relative_start) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    // * If relativeStart < 0, let first be max((len + relativeStart), 0); else
    //   let first be min(relativeStart, len).
    let first: f64 =
        if relative_start < 0.0 { rt::max(len + relative_start, 0.0f64) } else { rt::min(relative_start, len) };
    // * If end is undefined, let relativeEnd be len; else let relativeEnd be ?
    //   ToInteger(end).
    let mut relative_end = 0.0f64;
    if IsUndefined(end.op_deref()) {
        relative_end = len;
    } else {
        let isolate___5 = isolate;
        if !Maybe_f64::To(&Object::IntegerValue_Object_DirectHandle(isolate, end), &raw mut relative_end) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
            );
        }
    }
    // * If relativeEnd < 0, let final be max((len + relativeEnd), 0); else let
    //   final be min(relativeEnd, len).
    let final_: f64 = if relative_end < 0.0 { rt::max(len + relative_end, 0.0f64) } else { rt::min(relative_end, len) };
    // * Let newLen be max(final-first, 0).
    let new_len: f64 = rt::max(final_ - first, 0.0f64);
    let new_len_obj = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        new_len,
    ));
    // * [AB] Let ctor be ? SpeciesConstructor(O, %ArrayBuffer%).
    // * [SAB] Let ctor be ? SpeciesConstructor(O, %SharedArrayBuffer%).
    let constructor_fun = DirectHandle_JSFunction::new_JSFunction(if is_shared {
        Isolate::shared_array_buffer_fun(isolate)
    } else {
        Isolate::array_buffer_fun(isolate)
    });
    let mut ctor = DirectHandle_Object::new();
    if to_immutable {
        // In the sliceToImmutable case we unconditionally create an immutable
        // buffer with the default ctr.
        // * Let newBuffer be ? AllocateImmutableArrayBuffer(%ArrayBuffer%, newLen,
        // fromBuf, first, newLen).
        ctor = DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(constructor_fun);
    } else {
        let isolate___6 = isolate;
        if !Object::SpeciesConstructor(
            isolate,
            DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_JSAny_Handle(
                BuiltinArguments::receiver(&raw const args),
                SourceLocation::CurrentIfDebug(),
            )),
            constructor_fun,
        )
        .To_Object(&raw mut ctor)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
            );
        }
    }
    // * Let new be ? Construct(ctor, newLen).
    let mut ctor_args = array_DirectHandle_Object_1 { __elems_: [new_len_obj] };
    let mut new_obj = DirectHandle_Object::new();
    let isolate___7 = isolate;
    if !Execution::New(
        isolate,
        ctor,
        VectorOf_array_DirectHandle_Object_1_ref(&raw mut ctor_args)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    )
    .To_Object(&raw mut new_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___7).exception().base.base.base,
        );
    }
    let new_: DirectHandle_JSReceiver = Cast_JSReceiver_Object_DirectHandle(new_obj, SourceLocation::CurrentIfDebug());
    // * If new does not have an [[ArrayBufferData]] internal slot, throw a
    //   TypeError exception.
    if !to_immutable {
        if !IsJSArrayBuffer_Tagged_HeapObject(new_.op_deref().base) {
            let isolate___8 = isolate;
            return Isolate::Throw(
                isolate___8,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String__21f2(
                        Isolate::factory(isolate___8),
                        message_template::kIncompatibleMethodReceiver,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                        new_,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    // * [AB] If IsSharedArrayBuffer(new) is true, throw a TypeError exception.
    // * [SAB] If IsSharedArrayBuffer(new) is false, throw a TypeError exception.
    let new_array_buffer = Cast_JSArrayBuffer_a9d4(new_, SourceLocation::CurrentIfDebug());
    if *SharedFlag::base_value_6fe38(&mut JSArrayBuffer::is_shared(new_array_buffer.op_arrow().op_arrow().op_arrow()))
        != is_shared
    {
        let isolate___9 = isolate;
        return Isolate::Throw(
            isolate___9,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__979d(
                    Isolate::factory(isolate___9),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    new_array_buffer,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if to_immutable {
        JSArrayBuffer::MakeImmutable(new_array_buffer.op_arrow().op_arrow().op_arrow(), isolate);
        if JSArrayBuffer::was_detached(array_buffer.op_arrow().op_arrow()) {
            let isolate___10 = isolate;
            return Isolate::Throw(
                isolate___10,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___10),
                        message_template::kTypedArrayDetachedErrorOperation,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let current_len = JSArrayBuffer::GetByteLength(array_buffer.op_arrow().op_arrow());
        if (current_len as f64) < final_ {
            let isolate___11 = isolate;
            return Isolate::Throw(
                isolate___11,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate___11), message_template::kInvalidArrayBufferLength)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    } else {
        // * [AB] If IsDetachedBuffer(new) is true, throw a TypeError exception.
        if !is_shared && JSArrayBuffer::was_detached(new_array_buffer.op_arrow().op_arrow().op_arrow()) {
            let isolate___12 = isolate;
            return Isolate::Throw(
                isolate___12,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___12),
                        message_template::kTypedArrayDetachedErrorOperation,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if !is_shared && JSArrayBuffer::is_immutable(new_array_buffer.op_arrow().op_arrow().op_arrow()) {
            let isolate___13 = isolate;
            return Isolate::Throw(
                isolate___13,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___13),
                        message_template::kTypedArrayImmutableBufferErrorOperation,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // * [AB] If SameValue(new, O) is true, throw a TypeError exception.
        if !is_shared
            && Object::SameValue(
                Tagged_Object::new_TaggedImpl_1_usize(new_.op_deref().base.base),
                BuiltinArguments::receiver(&raw const args).op_deref().base,
            )
        {
            let isolate___14 = isolate;
            return Isolate::Throw(
                isolate___14,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate___14), message_template::kArrayBufferSpeciesThis)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // * [SAB] If new.[[ArrayBufferData]] and O.[[ArrayBufferData]] are the same
        //         Shared Data Block values, throw a TypeError exception.
        if is_shared
            && JSArrayBuffer::backing_store(new_array_buffer.op_arrow().op_arrow().op_arrow())
                == JSArrayBuffer::backing_store(array_buffer.op_arrow().op_arrow())
        {
            let isolate___15 = isolate;
            return Isolate::Throw(
                isolate___15,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(
                        Isolate::factory(isolate___15),
                        message_template::kSharedArrayBufferSpeciesThis,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // * If new.[[ArrayBufferByteLength]] < newLen, throw a TypeError exception.
        let new_array_buffer_byte_length =
            JSArrayBuffer::GetByteLength(new_array_buffer.op_arrow().op_arrow().op_arrow());
        if (new_array_buffer_byte_length as f64) < new_len {
            let isolate___16 = isolate;
            return Isolate::Throw(
                isolate___16,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(
                        Isolate::factory(isolate___16),
                        if is_shared {
                            message_template::kSharedArrayBufferTooShort
                        } else {
                            message_template::kArrayBufferTooShort
                        },
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // * [AB] NOTE: Side-effects of the above steps may have detached O.
        // * [AB] If IsDetachedBuffer(O) is true, throw a TypeError exception.
        if !is_shared && JSArrayBuffer::was_detached(array_buffer.op_arrow().op_arrow()) {
            let isolate___17 = isolate;
            return Isolate::Throw(
                isolate___17,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___17),
                        message_template::kTypedArrayDetachedErrorOperation,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    // * Let fromBuf be O.[[ArrayBufferData]].
    // * Let toBuf be new.[[ArrayBufferData]].
    // * Perform CopyDataBlockBytes(toBuf, 0, fromBuf, first, newLen).
    let first_size: usize = rt::f64_to_usize(first);
    let mut new_len_size: usize = rt::f64_to_usize(new_len);
    if new_len_size != 0 {
        let from_byte_length = JSArrayBuffer::GetByteLength(array_buffer.op_arrow().op_arrow());
        if !to_immutable
            && !is_shared
            && *ResizableFlag::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(array_buffer.op_arrow().op_arrow()))
        {
            // The above steps might have resized the underlying buffer. In that case,
            // only copy the still-accessible portion of the underlying data.
            if first_size > from_byte_length {
                return Tagged_Object::new_TaggedImpl_1_usize(new_.op_deref().base.base);
            }
            if new_len_size > from_byte_length.wrapping_sub(first_size) {
                new_len_size = from_byte_length.wrapping_sub(first_size);
            }
        }
        let from_data: *mut u8 =
            (JSArrayBuffer::backing_store(array_buffer.op_arrow().op_arrow()) as *mut u8).add(first_size);
        let to_data = JSArrayBuffer::backing_store(new_array_buffer.op_arrow().op_arrow().op_arrow()) as *mut u8;
        if is_shared {
            Relaxed_Memcpy(to_data as *mut i8, from_data as *const i8, new_len_size);
        } else {
            CopyBytes_u8(to_data, from_data, new_len_size);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(new_.op_deref().base.base)
}

pub unsafe fn Builtin_Impl_SharedArrayBufferPrototypeSlice(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"SharedArrayBuffer.prototype.slice".as_ptr();
    SliceHelper(args, isolate, kMethodName, true, false)
}

impl CppBuiltin {
    pub unsafe fn SharedArrayBufferPrototypeSlice(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SharedArrayBufferPrototypeSlice(args, isolate).base.ptr()
    }

    pub unsafe fn ArrayBufferPrototypeSlice(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferPrototypeSlice(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferPrototypeSlice(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let kMethodName: *const i8 = c"ArrayBuffer.prototype.slice".as_ptr();
    SliceHelper(args, isolate, kMethodName, false, false)
}

pub unsafe fn ResizeHelper(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    kMethodName: *const i8,
    is_shared: bool,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSArrayBuffer(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer =
        Cast_JSArrayBuffer_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    if *ResizableFlag::base_value_85349(&mut JSArrayBuffer::is_resizable_by_js(array_buffer.op_arrow().op_arrow()))
        != true
    {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__5668(
                    Isolate::factory(isolate___2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    array_buffer,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if *SharedFlag::base_value_6fe38(&mut JSArrayBuffer::is_shared(array_buffer.op_arrow().op_arrow())) != is_shared {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__5668(
                    Isolate::factory(isolate___3),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    array_buffer,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // Let newByteLength to ? ToIntegerOrInfinity(newLength).
    let new_length = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    let mut number_new_byte_length = DirectHandle_Object::new();
    let isolate___4 = isolate;
    if !Object::ToInteger_Object_DirectHandle(isolate, new_length).To_Object(&raw mut number_new_byte_length) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    // [RAB] If IsDetachedBuffer(O) is true, throw a TypeError exception.
    if !is_shared {
        if JSArrayBuffer::was_detached(array_buffer.op_arrow().op_arrow()) {
            let isolate___5 = isolate;
            return Isolate::Throw(
                isolate___5,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___5),
                        message_template::kTypedArrayDetachedErrorOperation,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if JSArrayBuffer::is_immutable(array_buffer.op_arrow().op_arrow()) {
            let isolate___6 = isolate;
            return Isolate::Throw(
                isolate___6,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___6),
                        message_template::kTypedArrayImmutableBufferErrorOperation,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    // [GSAB] If newByteLength < currentByteLength or newByteLength >
    // O.[[ArrayBufferMaxByteLength]], throw a RangeError exception.
    let mut new_byte_length: usize = 0;
    if !TryNumberToSize(number_new_byte_length.op_deref(), &raw mut new_byte_length) {
        let isolate___7 = isolate;
        return Isolate::Throw(
            isolate___7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___7),
                    message_template::kInvalidArrayBufferResizeLength,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let extension = JSArrayBuffer::extension(array_buffer.op_arrow().op_arrow());
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(
        *ResizableFlag::to_bool_ref(&ArrayBufferExtension::is_resizable_by_js(extension)),
        V8_Fatal,
        c"extension->is_resizable_by_js()"
    );
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpEQImpl_SharedFlag_ref_SharedFlag_ref(
        ArrayBufferExtension::is_shared(extension),
        SharedFlag::base_new_bool_ref_a8397(is_shared),
    );
    rt::check!(_cmp, V8_Fatal, c"extension->is_shared() == SharedFlag(is_shared)");
    let mut backing_store = ArrayBufferExtension::backing_store(extension);
    let _backing_store = rt::guard(&raw mut backing_store);
    if is_shared && new_byte_length < BackingStore::byte_length(backing_store.op_arrow(), memory_order_seq_cst) {
        let isolate___8 = isolate;
        return Isolate::Throw(
            isolate___8,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___8),
                    message_template::kInvalidArrayBufferResizeLength,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if new_byte_length > JSArrayBuffer::max_byte_length(array_buffer.op_arrow().op_arrow()) {
        let isolate___9 = isolate;
        return Isolate::Throw(
            isolate___9,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___9),
                    message_template::kInvalidArrayBufferResizeLength,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if BackingStore::is_wasm_memory(backing_store.op_arrow()) {
        // WebAssembly memories cannot shrink, and must be a multiple of the page
        // size.
        if new_byte_length % kWasmPageSize != 0 {
            let isolate___10 = isolate;
            return Isolate::Throw(
                isolate___10,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___10),
                        message_template::kInvalidArrayBufferResizeLength,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let memory = DirectHandle_Object::new_Object(
            Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSArrayBuffer(array_buffer),
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::array_buffer_wasm_memory_symbol(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
            )
            .ToHandleChecked(),
        );
        rt::check!(IsWasmMemoryObject(memory.op_deref()), V8_Fatal, c"IsWasmMemoryObject(*memory)");
        // WasmMemoryObject::Grow handles updating byte_length, as it's used by both
        // ArrayBuffer.prototype.resize and WebAssembly.Memory.prototype.grow.
        let new_pages = (new_byte_length / kWasmPageSize) as u32;
        let old_pages = WasmMemoryObject::Grow(
            isolate,
            Cast_WasmMemoryObject_a17e(memory, SourceLocation::CurrentIfDebug()),
            new_pages,
            grow_mode::kGrowTo,
        );
        if old_pages == -1 {
            let isolate___11 = isolate;
            return Isolate::Throw(
                isolate___11,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___11),
                        message_template::kOutOfMemory,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if old_pages as u32 > new_pages {
            let isolate___12 = isolate;
            return Isolate::Throw(
                isolate___12,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___12),
                        message_template::kInvalidArrayBufferResizeLength,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if !is_shared {
        // [RAB] Let oldBlock be O.[[ArrayBufferData]].
        // [RAB] Let newBlock be ? CreateByteDataBlock(newByteLength).
        // [RAB] Let copyLength be min(newByteLength, O.[[ArrayBufferByteLength]]).
        // [RAB] Perform CopyDataBlockBytes(newBlock, 0, oldBlock, 0, copyLength).
        // [RAB] NOTE: Neither creation of the new Data Block nor copying from the
        // old Data Block are observable. Implementations reserve the right to
        // implement this method as in-place growth or shrinkage.
        if BackingStore::ResizeInPlace(backing_store.op_arrow(), isolate, new_byte_length) != BackingStore::kSuccess {
            let isolate___13 = isolate;
            return Isolate::Throw(
                isolate___13,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___13),
                        message_template::kOutOfMemory,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // TypedsArrays in optimized code may go out of bounds. Trigger deopts
        // through the ArrayBufferDetaching protector.
        if new_byte_length < JSArrayBuffer::byte_length(array_buffer.op_arrow().op_arrow()) {
            // TODO(olivf, 467645277): Try to resize only the view and avoid firing
            // the protector.
            if Protectors::IsArrayBufferDetachingIntact(isolate) {
                Protectors::InvalidateArrayBufferDetaching(isolate);
            }
        }
        Heap::ResizeArrayBufferExtension(
            Isolate::heap(isolate),
            extension,
            new_byte_length.wrapping_sub(JSArrayBuffer::byte_length(array_buffer.op_arrow().op_arrow())) as isize,
        );
        // [RAB] Set O.[[ArrayBufferByteLength]] to newLength.
        JSArrayBuffer::set_byte_length(array_buffer.op_arrow().op_arrow(), new_byte_length);
    } else {
        // [GSAB] (Detailed description of the algorithm omitted.)
        let result = BackingStore::GrowInPlace(backing_store.op_arrow(), isolate, new_byte_length);
        if result == BackingStore::kFailure {
            let isolate___14 = isolate;
            return Isolate::Throw(
                isolate___14,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___14),
                        message_template::kOutOfMemory,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if result == BackingStore::kRace {
            let isolate___15 = isolate;
            return Isolate::Throw(
                isolate___15,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___15),
                        message_template::kInvalidArrayBufferResizeLength,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let _cmp = CmpEQImpl_i32_usize(0, JSArrayBuffer::byte_length_unchecked(array_buffer.op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"0 == array_buffer->byte_length_unchecked()");
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_SharedArrayBufferPrototypeGetByteLength(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"get SharedArrayBuffer.prototype.byteLength".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSArrayBuffer(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer =
        Cast_JSArrayBuffer_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    if *SharedFlag::base_value_6fe38(&mut JSArrayBuffer::is_shared(array_buffer.op_arrow().op_arrow())) != true {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__5668(
                    Isolate::factory(isolate___2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    array_buffer,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Let length be ArrayBufferByteLength(O, SeqCst).
    let byte_length = JSArrayBuffer::GetByteLength(array_buffer.op_arrow().op_arrow());
    // 5. Return F(length).
    FactoryBase_Factory::NewNumberFromSize_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, byte_length)
        .op_deref()
        .base
}

impl CppBuiltin {
    pub unsafe fn SharedArrayBufferPrototypeGetByteLength(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SharedArrayBufferPrototypeGetByteLength(args, isolate).base.ptr()
    }

    pub unsafe fn ArrayBufferPrototypeResize(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferPrototypeResize(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferPrototypeResize(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let kMethodName: *const i8 = c"ArrayBuffer.prototype.resize".as_ptr();
    let kIsShared: bool = false;
    ResizeHelper(args, isolate, kMethodName, kIsShared)
}

pub type PreserveResizability = u32;
pub const kToFixedLength: PreserveResizability = 0;
pub const kPreserveResizability: PreserveResizability = 1;
pub const kToImmutable: PreserveResizability = 2;

pub unsafe fn ArrayBufferTransfer(
    isolate: *mut Isolate,
    array_buffer: DirectHandle_JSArrayBuffer,
    new_length: DirectHandle_Object,
    preserve_resizability: PreserveResizability,
    method_name: *const i8,
) -> Tagged_Object {
    let this_1 = Isolate::array_buffer_allocator(isolate) as *const ArrayBuffer_Allocator;
    let max_allocatable: usize = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).MaxAllocationSize)(this_1);
    if *SharedFlag::base_value_6fe38(&mut JSArrayBuffer::is_shared(array_buffer.op_arrow().op_arrow().op_arrow()))
        != false
    {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__979d(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    array_buffer,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut new_byte_length: usize = 0;
    if IsUndefined(new_length.op_deref()) {
        // 3. If newLength is undefined, then
        //   a. Let newByteLength be arrayBuffer.[[ArrayBufferByteLength]].
        new_byte_length = JSArrayBuffer::GetByteLength(array_buffer.op_arrow().op_arrow().op_arrow());
    } else {
        // 4. Else,
        //   a. Let newByteLength be ? ToIndex(newLength).
        let mut number_new_byte_length = DirectHandle_Object::new();
        let isolate___2 = isolate;
        if !Object::ToInteger_Object_DirectHandle(isolate, new_length).To_Object(&raw mut number_new_byte_length) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        if Object::NumberValue_Tagged_Object(number_new_byte_length.op_deref()) < 0.0 {
            let isolate___3 = isolate;
            return Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate___3), message_template::kInvalidArrayBufferLength)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if !TryNumberToSize(number_new_byte_length.op_deref(), &raw mut new_byte_length)
            || new_byte_length > max_allocatable
        {
            let isolate___4 = isolate;
            return Isolate::Throw(
                isolate___4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___4),
                        message_template::kInvalidArrayBufferResizeLength,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            method_name,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    // 5. If IsDetachedBuffer(arrayBuffer) is true, throw a TypeError exception.
    if JSArrayBuffer::was_detached(array_buffer.op_arrow().op_arrow().op_arrow()) {
        let isolate___5 = isolate;
        return Isolate::Throw(
            isolate___5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___5),
                    message_template::kTypedArrayDetachedErrorOperation,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if JSArrayBuffer::is_immutable(array_buffer.op_arrow().op_arrow().op_arrow()) {
        let isolate___6 = isolate;
        return Isolate::Throw(
            isolate___6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___6),
                    message_template::kTypedArrayImmutableBufferErrorOperation,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let resizable: ResizableFlag;
    let new_max_byte_length: usize;
    if preserve_resizability == kPreserveResizability
        && *ResizableFlag::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
            array_buffer.op_arrow().op_arrow().op_arrow(),
        ))
    {
        // 6. If preserveResizability is preserve-resizability and
        //    IsResizableArrayBuffer(arrayBuffer) is true, then
        //   a. Let newMaxByteLength be arrayBuffer.[[ArrayBufferMaxByteLength]].
        new_max_byte_length = JSArrayBuffer::max_byte_length(array_buffer.op_arrow().op_arrow().op_arrow());
        resizable = ResizableFlag::new(true);
    } else {
        // 7. Else,
        //   a. Let newMaxByteLength be empty.
        new_max_byte_length = new_byte_length;
        resizable = ResizableFlag::new(false);
    }
    // 8. If arrayBuffer.[[ArrayBufferDetachKey]] is not undefined, throw a
    //     TypeError exception.
    if !IsUndefined(JSArrayBuffer::DetachKey(array_buffer.op_arrow().op_arrow().op_arrow(), isolate))
        || !JSArrayBuffer::is_detachable(array_buffer.op_arrow().op_arrow().op_arrow())
    {
        let isolate___7 = isolate;
        return Isolate::Throw(
            isolate___7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(
                    Isolate::factory(isolate___7),
                    message_template::kDataCloneErrorNonDetachableArrayBuffer,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // Case 1: We don't need a BackingStore.
    let result_buffer: DirectHandle_JSArrayBuffer =
        if new_byte_length == 0 && !*ResizableFlag::to_bool_ref(&raw const resizable) {
            // 15. Perform ! DetachArrayBuffer(arrayBuffer).
            JSArrayBuffer::Detach(array_buffer, false, DirectHandle_Object::new()).Check();
            // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
            //    newMaxByteLength).
            //
            // Nothing to do for steps 10-14.
            DirectHandle_JSArrayBuffer::new_JSArrayBuffer(
                Factory::NewJSArrayBufferAndBackingStore_usize(
                    Isolate::factory(isolate),
                    0,
                    new_max_byte_length,
                    InitializedFlag::new(false),
                    resizable,
                    allocation_type::kYoung,
                )
                .ToHandleChecked(),
            )
        } else {
            // Case 2: We can reuse the same BackingStore.
            let mut from_backing_store = JSArrayBuffer::GetBackingStore(array_buffer.op_arrow().op_arrow().op_arrow());
            let _from_backing_store = rt::guard(&raw mut from_backing_store);
            if from_backing_store.to_bool()
                && !*ResizableFlag::to_bool_ref(&BackingStore::is_resizable_by_js(from_backing_store.op_arrow()))
                && !*ResizableFlag::to_bool_ref(&raw const resizable)
                && new_byte_length == JSArrayBuffer::GetByteLength(array_buffer.op_arrow().op_arrow().op_arrow())
            {
                // 15. Perform ! DetachArrayBuffer(arrayBuffer).
                JSArrayBuffer::Detach(array_buffer, false, DirectHandle_Object::new()).Check();
                // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
                //    newMaxByteLength).
                DirectHandle_JSArrayBuffer::new_JSArrayBuffer(Factory::NewJSArrayBuffer(
                    Isolate::factory(isolate),
                    __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(
                        &raw mut from_backing_store,
                    ),
                    allocation_type::kYoung,
                ))
            } else {
                if new_byte_length > new_max_byte_length {
                    let isolate___8 = isolate;
                    return Isolate::Throw(
                        isolate___8,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewRangeError(
                                Isolate::factory(isolate___8),
                                message_template::kInvalidArrayBufferLength,
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                }
                // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
                //    newMaxByteLength).
                let mut new_buffer = DirectHandle_JSArrayBuffer::new();
                let result =
                    MaybeDirectHandle_JSArrayBuffer::new_JSArrayBuffer(Factory::NewJSArrayBufferAndBackingStore_usize(
                        Isolate::factory(isolate),
                        new_byte_length,
                        new_max_byte_length,
                        InitializedFlag::new(false),
                        resizable,
                        allocation_type::kYoung,
                    ));
                if !result.ToHandle_JSArrayBuffer(&raw mut new_buffer) {
                    let isolate___9 = isolate;
                    return Isolate::Throw(
                        isolate___9,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewRangeError(
                                Isolate::factory(isolate___9),
                                message_template::kArrayBufferAllocationFailed,
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                }
                // 11. Let fromBlock be arrayBuffer.[[ArrayBufferData]].
                let from_data = JSArrayBuffer::backing_store(array_buffer.op_arrow().op_arrow().op_arrow()) as *mut u8;
                // 12. Let toBlock be newBuffer.[[ArrayBufferData]].
                let to_data = JSArrayBuffer::backing_store(new_buffer.op_arrow().op_arrow().op_arrow()) as *mut u8;
                // 13. Perform CopyDataBlockBytes(toBlock, 0, fromBlock, 0, copyLength).
                // 14. NOTE: Neither creation of the new Data Block nor copying from the
                // old
                //     Data Block are observable. Implementations reserve the right to
                //     implement this method as a zero-copy move or a realloc.
                let from_byte_length = JSArrayBuffer::GetByteLength(array_buffer.op_arrow().op_arrow().op_arrow());
                if new_byte_length <= from_byte_length {
                    CopyBytes_u8(to_data, from_data, new_byte_length);
                } else {
                    CopyBytes_u8(to_data, from_data, from_byte_length);
                    rt::memset(
                        to_data.add(from_byte_length) as *mut rt::c_void,
                        0i32,
                        new_byte_length.wrapping_sub(from_byte_length),
                    );
                }
                // 15. Perform ! DetachArrayBuffer(arrayBuffer).
                JSArrayBuffer::Detach(array_buffer, false, DirectHandle_Object::new()).Check();
                new_buffer
            }
        };
    if preserve_resizability == kToImmutable {
        JSArrayBuffer::MakeImmutable(result_buffer.op_arrow().op_arrow().op_arrow(), isolate);
    }
    // 16. Return newBuffer.
    Tagged_Object::new_TaggedImpl_1_usize(result_buffer.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ArrayBufferPrototypeTransfer(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferPrototypeTransfer(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferPrototypeTransfer(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kArrayBufferTransfer);
    if !IsJSArrayBuffer(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_ArrayBufferPrototypeTransfer_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer =
        Cast_JSArrayBuffer_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let new_length = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    ArrayBufferTransfer(
        isolate,
        DirectHandle_JSArrayBuffer::new_JSArrayBuffer(array_buffer),
        new_length,
        kPreserveResizability,
        Builtin_Impl_ArrayBufferPrototypeTransfer_kMethodName.p() as *const i8,
    )
}

pub static Builtin_Impl_ArrayBufferPrototypeTransfer_kMethodName: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"ArrayBuffer.prototype.transfer"));

impl CppBuiltin {
    pub unsafe fn ArrayBufferPrototypeTransferToFixedLength(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferPrototypeTransferToFixedLength(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferPrototypeTransferToFixedLength(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kArrayBufferTransfer);
    if !IsJSArrayBuffer(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_ArrayBufferPrototypeTransferToFixedLength_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer =
        Cast_JSArrayBuffer_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let new_length = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    ArrayBufferTransfer(
        isolate,
        DirectHandle_JSArrayBuffer::new_JSArrayBuffer(array_buffer),
        new_length,
        kToFixedLength,
        Builtin_Impl_ArrayBufferPrototypeTransferToFixedLength_kMethodName.p() as *const i8,
    )
}

pub static Builtin_Impl_ArrayBufferPrototypeTransferToFixedLength_kMethodName: rt::Const<[i8; 44]> =
    rt::Const::new(rt::chars(b"ArrayBuffer.prototype.transferToFixedLength"));

pub unsafe fn Builtin_Impl_SharedArrayBufferPrototypeGrow(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"SharedArrayBuffer.prototype.grow".as_ptr();
    let kIsShared: bool = true;
    ResizeHelper(args, isolate, kMethodName, kIsShared)
}

impl CppBuiltin {
    pub unsafe fn SharedArrayBufferPrototypeGrow(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SharedArrayBufferPrototypeGrow(args, isolate).base.ptr()
    }

    pub unsafe fn ArrayBufferPrototypeTransferToImmutable(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferPrototypeTransferToImmutable(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferPrototypeTransferToImmutable(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kArrayBufferTransfer);
    if !IsJSArrayBuffer(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_ArrayBufferPrototypeTransferToImmutable_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer =
        Cast_JSArrayBuffer_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let new_length = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    ArrayBufferTransfer(
        isolate,
        DirectHandle_JSArrayBuffer::new_JSArrayBuffer(array_buffer),
        new_length,
        kToImmutable,
        Builtin_Impl_ArrayBufferPrototypeTransferToImmutable_kMethodName.p() as *const i8,
    )
}

pub static Builtin_Impl_ArrayBufferPrototypeTransferToImmutable_kMethodName: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"ArrayBuffer.prototype.transferToImmutable"));

impl CppBuiltin {
    pub unsafe fn ArrayBufferPrototypeSliceToImmutable(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferPrototypeSliceToImmutable(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferPrototypeSliceToImmutable(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"ArrayBuffer.prototype.sliceToImmutable".as_ptr();
    SliceHelper(args, isolate, kMethodName, false, true)
}
