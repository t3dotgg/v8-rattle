// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-arraybuffer.cc

use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_BackingStore_43bf7;
use crate::lib::__optional::nullopt_t::nullopt_;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair_3721};
use crate::lib::array::array_DirectHandle_Object_1;
use crate::opaque::{HasGuardRegionsTag, InitializedFlagTag, ResizableFlagTag, SharedFlagTag};
use crate::src::base::atomicops::Relaxed_Memcpy;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_VectorOf_T_256_72a91;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::CmpEQImpl_SharedFlag_ref_SharedFlag_ref;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{DirectHandle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::TryNumberToSize;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::backing_store::{BackingStore, grow_mode, wasm_memory_flag};
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsJSArrayBuffer, IsJSArrayBuffer_Tagged_HeapObject, IsWasmMemoryObject};
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Object};
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::memcopy::CopyBytes;
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_objects::WasmMemoryObject;

// -----------------------------------------------------------------------------
// https://tc39.es/ecma262/#sec-arraybuffer-objects

/// Tries to allocate a BackingStore given the input configuration. Either
/// returns the BackingStore or a message template that should be thrown as
/// RangeError.
pub unsafe fn TryAllocateBackingStore(
    isolate: *mut Isolate,
    shared: StrongAlias<SharedFlagTag, bool>,
    resizable: StrongAlias<ResizableFlagTag, bool>,
    length: DirectHandle<Object>,
    max_length: DirectHandle<Object>,
    initialized: StrongAlias<InitializedFlagTag, bool>,
) -> pair_3721 {
    rt::local!(no_js, DisallowJavascriptExecution);
    DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
    let _no_js = rt::guard(no_js);
    let mut byte_length: usize = 0;
    let mut max_byte_length: usize = 0;
    let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_157();
    let _backing_store = rt::guard(&raw mut backing_store);
    let this_1 = Isolate::array_buffer_allocator(isolate) as *const ArrayBuffer_Allocator;
    let max_allocatable: usize = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).MaxAllocationSize)(this_1);
    if !TryNumberToSize(length.internal_op_deref_const_1a7e3(), &raw mut byte_length) || byte_length > max_allocatable {
        return pair_3721::new_mutrtcvoid_ref_MessageTemplate_ref_155(
            &mut std::ptr::null_mut::<rt::c_void>(),
            message_template::kInvalidArrayBufferLength,
        );
    }
    if !*StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const resizable) {
        __Cr_unique_ptr_BackingStore_43bf7::op_assign_unique_ptr_BackingStore_ref(
            &raw mut backing_store,
            &mut rt::scoped(BackingStore::Allocate(isolate, byte_length, shared, initialized)).0,
        );
    } else {
        if !TryNumberToSize(max_length.internal_op_deref_const_1a7e3(), &raw mut max_byte_length)
            || max_byte_length > max_allocatable
        {
            return pair_3721::new_mutrtcvoid_ref_MessageTemplate_ref_155(
                &mut std::ptr::null_mut::<rt::c_void>(),
                message_template::kInvalidArrayBufferMaxLength,
            );
        }
        if byte_length > max_byte_length {
            return pair_3721::new_mutrtcvoid_ref_MessageTemplate_ref_155(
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
        if maybe_range_error.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return pair_3721::new_mutrtcvoid_ref_MessageTemplate_ref_155(
                &mut std::ptr::null_mut::<rt::c_void>(),
                *__Cr_optional_15d95::<i32>::__Cr_value_const_f94f7(&raw const maybe_range_error),
            );
        }
        __Cr_unique_ptr_BackingStore_43bf7::op_assign_unique_ptr_BackingStore_ref(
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
                StrongAlias::<HasGuardRegionsTag, bool>::base_new_T_68e01(false),
            ))
            .0,
        );
    }
    // Range errors bailed out earlier; only the failing allocation needs to be
    // caught here.
    if !backing_store.to_bool() {
        return pair_3721::new_mutrtcvoid_ref_MessageTemplate_ref_155(
            &mut std::ptr::null_mut::<rt::c_void>(),
            message_template::kArrayBufferAllocationFailed,
        );
    }
    pair_3721::new_858a(&raw mut backing_store, nullopt_.p())
}

pub unsafe fn ConstructBuffer(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<JSReceiver>,
    length: DirectHandle<Object>,
    max_length: DirectHandle<Object>,
    initialized: StrongAlias<InitializedFlagTag, bool>,
) -> Tagged_Object {
    // We first try to convert the sizes and collect any possible range errors. If
    // no errors are observable we create the BackingStore before the
    // JSArrayBuffer to avoid a complex dance during setup. We then always create
    // the AB before throwing a possible error as the creation is observable.
    let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
        target.internal_op_deref_const_6bcd5().base.base.op_ne::<1>(
            Context::array_buffer_fun(
                JSFunction::native_context(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const Context,
            )
            .base
            .base,
        ),
    );
    let resizable: StrongAlias<ResizableFlagTag, bool> = if max_length.is_null() {
        StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false)
    } else {
        StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(true)
    };
    // BackingStore allocation may GC which is not observable itself.
    let mut parts = TryAllocateBackingStore(isolate, shared, resizable, length, max_length, initialized);
    let _parts = rt::guard(&raw mut parts);
    let backing_store =
        __Cr_get_T_610_8d36b::<__Cr_unique_ptr_BackingStore_43bf7, __Cr_optional_15d95<i32>>(&raw mut parts);
    let range_error =
        __Cr_get_T_610_04e97::<__Cr_unique_ptr_BackingStore_43bf7, __Cr_optional_15d95<i32>>(&raw mut parts);
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !JSObject::New(
        target,
        new_target,
        DirectHandle::<AllocationSite>::new(),
        new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
    )
    .internal_To_T_const_85_50569(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let array_buffer =
        internal_Cast_T_SourceLocation_520_cef79::<JSObject, JSArrayBuffer>(result, SourceLocation::CurrentIfDebug());
    let backing_store_creation_failed = !(*backing_store).to_bool();
    JSArrayBuffer::Setup(
        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        shared,
        if backing_store_creation_failed {
            StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false)
        } else {
            resizable
        },
        shared_ptr::<BackingStore, *mut BackingStore>::new_BackingStore_f7ca(backing_store),
        isolate,
        Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(JSArrayBuffer::kNoView),
    );
    if backing_store_creation_failed {
        rt::check!(
            (*range_error).base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"range_error.has_value()"
        );
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(
                    Isolate::factory(isolate_3),
                    *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(range_error),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(array_buffer.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-arraybuffer-constructor
    pub unsafe fn ArrayBufferConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-arraybuffer-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Call]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                        SharedFunctionInfo::Name(
                            JSFunction::shared(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                        ),
                        isolate,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let length = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut number_length = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !Object::ToInteger_Object_DirectHandle(isolate, length)
        .internal_To_T_const_289_76f8d::<Object>(&raw mut number_length)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    if Object::NumberValue_Tagged_Object(number_length.internal_op_deref_const_1a7e3()) < 0.0 {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate_4), message_template::kInvalidArrayBufferLength)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut number_max_length = DirectHandle::<Object>::new();
    let mut max_length = DirectHandle::<Object>::new();
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let isolate_5 = isolate;
    if !JSObject::ReadFromOptionsBag(
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_max_byte_length_string_1ddc4(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        isolate,
    )
    .internal_To_T_const_289_0bbc7(&raw mut max_length)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    if !IsUndefined(max_length.internal_op_deref_const_1a7e3()) {
        if target.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(
            Context::array_buffer_fun(
                JSFunction::native_context(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const Context,
            )
            .base
            .base,
        ) {
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kResizableArrayBuffer);
        } else {
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kGrowableSharedArrayBuffer);
        }
        let isolate_6 = isolate;
        if !Object::ToInteger_Object_DirectHandle(isolate, max_length)
            .internal_To_T_const_289_76f8d::<Object>(&raw mut number_max_length)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
            );
        }
        if Object::NumberValue_Tagged_Object(number_length.internal_op_deref_const_1a7e3())
            > Object::NumberValue_Tagged_Object(number_max_length.internal_op_deref_const_1a7e3())
        {
            let isolate_7 = isolate;
            return Isolate::Throw(
                isolate_7,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_7), message_template::kInvalidArrayBufferMaxLength)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    ConstructBuffer(
        isolate,
        target,
        new_target,
        number_length,
        number_max_length,
        StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(true),
    )
}

impl CppBuiltin {
    /// This is a helper to construct an ArrayBuffer with uinitialized memory.
    /// This means the caller must ensure the buffer is totally initialized in
    /// all cases, or we will expose uinitialized memory to user code.
    pub unsafe fn ArrayBufferConstructor_DoNotInitialize(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // This is a helper to construct an ArrayBuffer with uinitialized memory.
        // This means the caller must ensure the buffer is totally initialized in
        // all cases, or we will expose uinitialized memory to user code.
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferConstructor_DoNotInitialize(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferConstructor_DoNotInitialize(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
        Context::array_buffer_fun(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
        ),
        isolate,
    );
    let length = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    ConstructBuffer(
        isolate,
        target,
        DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(target),
        length,
        DirectHandle::<Object>::new(),
        StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(false),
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
    let start = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let end = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    // * If Type(O) is not Object, throw a TypeError exception.
    // * If O does not have an [[ArrayBufferData]] internal slot, throw a
    //   TypeError exception.
    if !IsJSArrayBuffer(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArrayBuffer>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // * [AB] If IsSharedArrayBuffer(O) is true, throw a TypeError exception.
    // * [SAB] If IsSharedArrayBuffer(O) is false, throw a TypeError exception.
    if *StrongAlias::<SharedFlagTag, bool>::base_value_c69e5(&mut JSArrayBuffer::is_shared(
        array_buffer.internal_op_arrow_const_e867b().op_arrow(),
    )) != is_shared
    {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSArrayBuffer>(
                    Isolate::factory(isolate_3),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    array_buffer,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // * [AB] If IsDetachedBuffer(buffer) is true, throw a TypeError exception.
    if !is_shared && JSArrayBuffer::was_detached(array_buffer.internal_op_arrow_const_e867b().op_arrow()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_4),
                    message_template::kTypedArrayDetachedErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // * [AB] Let len be O.[[ArrayBufferByteLength]].
    // * [SAB] Let len be O.[[ArrayBufferByteLength]].
    let len = JSArrayBuffer::GetByteLength(array_buffer.internal_op_arrow_const_e867b().op_arrow()) as f64;
    // * Let relativeStart be ? ToInteger(start).
    let mut relative_start = 0.0f64;
    let isolate_5 = isolate;
    if !Maybe::<f64>::v8_To_T_const_78c1d(
        &Object::IntegerValue_Object_DirectHandle(isolate, start),
        &raw mut relative_start,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    // * If relativeStart < 0, let first be max((len + relativeStart), 0); else
    //   let first be min(relativeStart, len).
    let first: f64 =
        if relative_start < 0.0 { rt::max(len + relative_start, 0.0f64) } else { rt::min(relative_start, len) };
    // * If end is undefined, let relativeEnd be len; else let relativeEnd be ?
    //   ToInteger(end).
    let mut relative_end = 0.0f64;
    if IsUndefined(end.internal_op_deref_const_1a7e3()) {
        relative_end = len;
    } else {
        let isolate_6 = isolate;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &Object::IntegerValue_Object_DirectHandle(isolate, end),
            &raw mut relative_end,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
            );
        }
    }
    // * If relativeEnd < 0, let final be max((len + relativeEnd), 0); else let
    //   final be min(relativeEnd, len).
    let final_: f64 = if relative_end < 0.0 { rt::max(len + relative_end, 0.0f64) } else { rt::min(relative_end, len) };
    // * Let newLen be max(final-first, 0).
    let new_len: f64 = rt::max(final_ - first, 0.0f64);
    let new_len_obj = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, new_len),
    );
    // * [AB] Let ctor be ? SpeciesConstructor(O, %ArrayBuffer%).
    // * [SAB] Let ctor be ? SpeciesConstructor(O, %SharedArrayBuffer%).
    let constructor_fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(if is_shared {
        Isolate::shared_array_buffer_fun(isolate)
    } else {
        Isolate::array_buffer_fun(isolate)
    });
    let mut ctor = DirectHandle::<Object>::new();
    if to_immutable {
        // In the sliceToImmutable case we unconditionally create an immutable
        // buffer with the default ctr.
        // * Let newBuffer be ? AllocateImmutableArrayBuffer(%ArrayBuffer%, newLen,
        // fromBuf, first, newLen).
        ctor = DirectHandle::<Object>::new_T_669::<JSFunction>(constructor_fun);
    } else {
        let isolate_7 = isolate;
        if !Object::SpeciesConstructor(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSAny,
                JSReceiver,
            >(
                args.receiver(), SourceLocation::CurrentIfDebug()
            )),
            constructor_fun,
        )
        .internal_To_T_const_289_0bbc7(&raw mut ctor)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
            );
        }
    }
    // * Let new be ? Construct(ctor, newLen).
    let mut ctor_args = array_DirectHandle_Object_1 { __elems_: [new_len_obj] };
    let mut new_obj = DirectHandle::<Object>::new();
    let isolate_8 = isolate;
    if !Execution::New(
        isolate,
        ctor,
        base_VectorOf_T_256_72a91::<1>(&raw mut ctor_args).to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    )
    .internal_To_T_const_289_76f8d::<Object>(&raw mut new_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_8).exception().base.base.base,
        );
    }
    let new_ =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(new_obj, SourceLocation::CurrentIfDebug());
    // * NOTE: Side-effects of the above steps may have detached or resized O.

    // * If new does not have an [[ArrayBufferData]] internal slot, throw a
    //   TypeError exception.
    if !to_immutable {
        if !IsJSArrayBuffer_Tagged_HeapObject(new_.internal_op_deref_const_6bcd5().base) {
            let isolate_9 = isolate;
            return Isolate::Throw(
                isolate_9,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_T_1094_12479::<String_, JSReceiver>(
                        Isolate::factory(isolate_9),
                        message_template::kIncompatibleMethodReceiver,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                        new_,
                    )
                    .internal_op_deref_const_a21ff()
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
    let new_array_buffer =
        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSArrayBuffer>(new_, SourceLocation::CurrentIfDebug());
    if *StrongAlias::<SharedFlagTag, bool>::base_value_c69e5(&mut JSArrayBuffer::is_shared(
        new_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )) != is_shared
    {
        let isolate_10 = isolate;
        return Isolate::Throw(
            isolate_10,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_12479::<String_, JSArrayBuffer>(
                    Isolate::factory(isolate_10),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    new_array_buffer,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if to_immutable {
        JSArrayBuffer::MakeImmutable(new_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
        // * If IsDetachedBuffer(O) is true, throw a TypeError exception.
        // * Let fromBuf be O.[[ArrayBufferData]].
        // * Let currentLen be O.[[ArrayBufferByteLength]].
        // * If currentLen < final, throw a RangeError exception.
        if JSArrayBuffer::was_detached(array_buffer.internal_op_arrow_const_e867b().op_arrow()) {
            let isolate_11 = isolate;
            return Isolate::Throw(
                isolate_11,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_11),
                        message_template::kTypedArrayDetachedErrorOperation,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let current_len = JSArrayBuffer::GetByteLength(array_buffer.internal_op_arrow_const_e867b().op_arrow());
        if (current_len as f64) < final_ {
            let isolate_12 = isolate;
            return Isolate::Throw(
                isolate_12,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_12), message_template::kInvalidArrayBufferLength)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    } else {
        // The created ArrayBuffer might or might not be resizable, since the
        // species constructor might return a non-resizable or a resizable buffer.

        // * [AB] If IsDetachedBuffer(new) is true, throw a TypeError exception.
        if !is_shared
            && JSArrayBuffer::was_detached(new_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            let isolate_13 = isolate;
            return Isolate::Throw(
                isolate_13,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_13),
                        message_template::kTypedArrayDetachedErrorOperation,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if !is_shared
            && JSArrayBuffer::is_immutable(new_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            let isolate_14 = isolate;
            return Isolate::Throw(
                isolate_14,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_14),
                        message_template::kTypedArrayImmutableBufferErrorOperation,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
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
                Tagged_Object::new_TaggedImpl_1_usize(new_.internal_op_deref_const_6bcd5().base.base),
                args.receiver().internal_op_deref_const_fd519().base,
            )
        {
            let isolate_15 = isolate;
            return Isolate::Throw(
                isolate_15,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate_15), message_template::kArrayBufferSpeciesThis)
                        .internal_op_deref_const_a21ff()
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
            && JSArrayBuffer::backing_store(new_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == JSArrayBuffer::backing_store(array_buffer.internal_op_arrow_const_e867b().op_arrow())
        {
            let isolate_16 = isolate;
            return Isolate::Throw(
                isolate_16,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(
                        Isolate::factory(isolate_16),
                        message_template::kSharedArrayBufferSpeciesThis,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // * If new.[[ArrayBufferByteLength]] < newLen, throw a TypeError exception.
        let new_array_buffer_byte_length =
            JSArrayBuffer::GetByteLength(new_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if (new_array_buffer_byte_length as f64) < new_len {
            let isolate_17 = isolate;
            return Isolate::Throw(
                isolate_17,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(
                        Isolate::factory(isolate_17),
                        if is_shared {
                            message_template::kSharedArrayBufferTooShort
                        } else {
                            message_template::kArrayBufferTooShort
                        },
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // * [AB] NOTE: Side-effects of the above steps may have detached O.
        // * [AB] If IsDetachedBuffer(O) is true, throw a TypeError exception.
        if !is_shared && JSArrayBuffer::was_detached(array_buffer.internal_op_arrow_const_e867b().op_arrow()) {
            let isolate_18 = isolate;
            return Isolate::Throw(
                isolate_18,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_18),
                        message_template::kTypedArrayDetachedErrorOperation,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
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
        let from_byte_length = JSArrayBuffer::GetByteLength(array_buffer.internal_op_arrow_const_e867b().op_arrow());
        if !to_immutable
            && !is_shared
            && *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
                array_buffer.internal_op_arrow_const_e867b().op_arrow(),
            ))
        {
            // The above steps might have resized the underlying buffer. In that case,
            // only copy the still-accessible portion of the underlying data.
            if first_size > from_byte_length {
                // Nothing to copy.
                return Tagged_Object::new_TaggedImpl_1_usize(new_.internal_op_deref_const_6bcd5().base.base);
            }
            if new_len_size > from_byte_length.wrapping_sub(first_size) {
                new_len_size = from_byte_length.wrapping_sub(first_size);
            }
        }
        let from_data = (JSArrayBuffer::backing_store(array_buffer.internal_op_arrow_const_e867b().op_arrow())
            as *mut u8)
            .add(first_size);
        let to_data =
            JSArrayBuffer::backing_store(new_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                as *mut u8;
        if is_shared {
            Relaxed_Memcpy(to_data as *mut i8, from_data as *const i8, new_len_size);
        } else {
            CopyBytes::<u8>(to_data, from_data, new_len_size);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(new_.internal_op_deref_const_6bcd5().base.base)
}

/// https://tc39.es/ecma262/#sec-sharedarraybuffer.prototype.slice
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
        // https://tc39.es/ecma262/#sec-sharedarraybuffer.prototype.slice
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SharedArrayBufferPrototypeSlice(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.slice
    /// ArrayBuffer.prototype.slice ( start, end )
    pub unsafe fn ArrayBufferPrototypeSlice(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.slice
        // ArrayBuffer.prototype.slice ( start, end )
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
    // 1 Let O be the this value.
    // 2. Perform ? RequireInternalSlot(O, [[ArrayBufferMaxByteLength]]).
    if !IsJSArrayBuffer(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArrayBuffer>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    if *StrongAlias::<ResizableFlagTag, bool>::base_value_c69e5(&mut JSArrayBuffer::is_resizable_by_js(
        array_buffer.internal_op_arrow_const_e867b().op_arrow(),
    )) != true
    {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSArrayBuffer>(
                    Isolate::factory(isolate_3),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    array_buffer,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [RAB] 3. If IsSharedArrayBuffer(O) is true, throw a *TypeError* exception
    // [GSAB] 3. If IsSharedArrayBuffer(O) is false, throw a *TypeError* exception
    if *StrongAlias::<SharedFlagTag, bool>::base_value_c69e5(&mut JSArrayBuffer::is_shared(
        array_buffer.internal_op_arrow_const_e867b().op_arrow(),
    )) != is_shared
    {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSArrayBuffer>(
                    Isolate::factory(isolate_4),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    array_buffer,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // Let newByteLength to ? ToIntegerOrInfinity(newLength).
    let new_length = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let mut number_new_byte_length = DirectHandle::<Object>::new();
    let isolate_5 = isolate;
    if !Object::ToInteger_Object_DirectHandle(isolate, new_length)
        .internal_To_T_const_289_76f8d::<Object>(&raw mut number_new_byte_length)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    // [RAB] If IsDetachedBuffer(O) is true, throw a TypeError exception.
    if !is_shared {
        if JSArrayBuffer::was_detached(array_buffer.internal_op_arrow_const_e867b().op_arrow()) {
            let isolate_6 = isolate;
            return Isolate::Throw(
                isolate_6,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_6),
                        message_template::kTypedArrayDetachedErrorOperation,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if JSArrayBuffer::is_immutable(array_buffer.internal_op_arrow_const_e867b().op_arrow()) {
            let isolate_7 = isolate;
            return Isolate::Throw(
                isolate_7,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_7),
                        message_template::kTypedArrayImmutableBufferErrorOperation,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    // [RAB] If newByteLength < 0 or newByteLength >
    // O.[[ArrayBufferMaxByteLength]], throw a RangeError exception.

    // [GSAB] If newByteLength < currentByteLength or newByteLength >
    // O.[[ArrayBufferMaxByteLength]], throw a RangeError exception.
    let mut new_byte_length: usize = 0;
    if !TryNumberToSize(number_new_byte_length.internal_op_deref_const_1a7e3(), &raw mut new_byte_length) {
        let isolate_8 = isolate;
        return Isolate::Throw(
            isolate_8,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_8),
                    message_template::kInvalidArrayBufferResizeLength,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let extension = JSArrayBuffer::extension(array_buffer.internal_op_arrow_const_e867b().op_arrow());
    // Only resizable ArrayBuffer should get here.
    rt::check!(
        *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&ArrayBufferExtension::is_resizable_by_js(extension)),
        V8_Fatal,
        c"extension->is_resizable_by_js()"
    );
    let _cmp = CmpEQImpl_SharedFlag_ref_SharedFlag_ref(
        ArrayBufferExtension::is_shared(extension),
        StrongAlias::<SharedFlagTag, bool>::base_new_T_feac3(is_shared),
    );
    rt::check!(_cmp, V8_Fatal, c"extension->is_shared() == SharedFlag(is_shared)");
    let mut backing_store = ArrayBufferExtension::backing_store(extension);
    let _backing_store = rt::guard(&raw mut backing_store);
    if is_shared && new_byte_length < BackingStore::byte_length(backing_store.op_arrow(), memory_order_seq_cst) {
        // `backing_store->byte_length(std::memory_order_seq_cst)` above is
        // equivalent to the GSAB path of JSArrayBuffer::GetByteLength.

        // GrowableSharedArrayBuffer is only allowed to grow.
        let isolate_9 = isolate;
        return Isolate::Throw(
            isolate_9,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_9),
                    message_template::kInvalidArrayBufferResizeLength,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if new_byte_length > JSArrayBuffer::max_byte_length(array_buffer.internal_op_arrow_const_e867b().op_arrow()) {
        let isolate_10 = isolate;
        return Isolate::Throw(
            isolate_10,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_10),
                    message_template::kInvalidArrayBufferResizeLength,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [RAB] Let hostHandled be ? HostResizeArrayBuffer(O, newByteLength).
    // [GSAB] Let hostHandled be ? HostGrowArrayBuffer(O, newByteLength).
    // If hostHandled is handled, return undefined.

    if BackingStore::is_wasm_memory(backing_store.op_arrow()) {
        // WebAssembly memories cannot shrink, and must be a multiple of the page
        // size.
        if new_byte_length % kWasmPageSize != 0 {
            let isolate_11 = isolate;
            return Isolate::Throw(
                isolate_11,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_11),
                        message_template::kInvalidArrayBufferResizeLength,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let memory = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSArrayBuffer>(array_buffer),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                    FactoryBase::<Factory>::internal_array_buffer_wasm_memory_symbol_5cf2d(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            .ToHandleChecked(),
        );
        rt::check!(
            IsWasmMemoryObject(memory.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"IsWasmMemoryObject(*memory)"
        );
        // WasmMemoryObject::Grow handles updating byte_length, as it's used by both
        // ArrayBuffer.prototype.resize and WebAssembly.Memory.prototype.grow.
        let new_pages = (new_byte_length / kWasmPageSize) as u32;
        let old_pages = WasmMemoryObject::Grow(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmMemoryObject>(
                memory,
                SourceLocation::CurrentIfDebug(),
            ),
            new_pages,
            grow_mode::kGrowTo,
        );
        if old_pages == -1 {
            let isolate_12 = isolate;
            return Isolate::Throw(
                isolate_12,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_12),
                        message_template::kOutOfMemory,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if old_pages as u32 > new_pages {
            let isolate_13 = isolate;
            return Isolate::Throw(
                isolate_13,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_13),
                        message_template::kInvalidArrayBufferResizeLength,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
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
            let isolate_14 = isolate;
            return Isolate::Throw(
                isolate_14,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_14),
                        message_template::kOutOfMemory,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // TypedsArrays in optimized code may go out of bounds. Trigger deopts
        // through the ArrayBufferDetaching protector.
        if new_byte_length < JSArrayBuffer::byte_length(array_buffer.internal_op_arrow_const_e867b().op_arrow()) {
            // TODO(olivf, 467645277): Try to resize only the view and avoid firing
            // the protector.
            if Protectors::IsArrayBufferDetachingIntact(isolate) {
                Protectors::InvalidateArrayBufferDetaching(isolate);
            }
        }
        Heap::ResizeArrayBufferExtension(
            Isolate::heap(isolate),
            extension,
            new_byte_length
                .wrapping_sub(JSArrayBuffer::byte_length(array_buffer.internal_op_arrow_const_e867b().op_arrow()))
                as isize,
        );
        // [RAB] Set O.[[ArrayBufferByteLength]] to newLength.
        JSArrayBuffer::set_byte_length(array_buffer.internal_op_arrow_const_e867b().op_arrow(), new_byte_length);
    } else {
        // [GSAB] (Detailed description of the algorithm omitted.)
        let result = BackingStore::GrowInPlace(backing_store.op_arrow(), isolate, new_byte_length);
        if result == BackingStore::kFailure {
            let isolate_15 = isolate;
            return Isolate::Throw(
                isolate_15,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_15),
                        message_template::kOutOfMemory,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if result == BackingStore::kRace {
            let isolate_16 = isolate;
            return Isolate::Throw(
                isolate_16,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_16),
                        message_template::kInvalidArrayBufferResizeLength,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            kMethodName,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // Invariant: byte_length for a GSAB is 0 (it needs to be read from the
        // BackingStore). Don't use the byte_length getter, which DCHECKs that it's
        // not used on growable SharedArrayBuffers
        let _cmp = CmpEQImpl_i32_usize(
            0,
            JSArrayBuffer::byte_length_unchecked(array_buffer.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == array_buffer->byte_length_unchecked()");
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

/// https://tc39.es/ecma262/#sec-get-sharedarraybuffer.prototype.bytelength
/// get SharedArrayBuffer.prototype.byteLength
pub unsafe fn Builtin_Impl_SharedArrayBufferPrototypeGetByteLength(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"get SharedArrayBuffer.prototype.byteLength".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be the this value.
    // 2. Perform ? RequireInternalSlot(O, [[ArrayBufferData]]).
    if !IsJSArrayBuffer(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArrayBuffer>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If IsSharedArrayBuffer(O) is false, throw a TypeError exception.
    if *StrongAlias::<SharedFlagTag, bool>::base_value_c69e5(&mut JSArrayBuffer::is_shared(
        array_buffer.internal_op_arrow_const_e867b().op_arrow(),
    )) != true
    {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSArrayBuffer>(
                    Isolate::factory(isolate_3),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
                        allocation_type::kYoung,
                    ),
                    array_buffer,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Let length be ArrayBufferByteLength(O, SeqCst).
    let byte_length = JSArrayBuffer::GetByteLength(array_buffer.internal_op_arrow_const_e867b().op_arrow());
    // 5. Return F(length).
    FactoryBase::<Factory>::NewNumberFromSize_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, byte_length)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn SharedArrayBufferPrototypeGetByteLength(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-get-sharedarraybuffer.prototype.bytelength
        // get SharedArrayBuffer.prototype.byteLength
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SharedArrayBufferPrototypeGetByteLength(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.resize
    /// ArrayBuffer.prototype.resize(new_size)
    pub unsafe fn ArrayBufferPrototypeResize(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.resize
        // ArrayBuffer.prototype.resize(new_size)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayBufferPrototypeResize(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayBufferPrototypeResize(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let kMethodName: *const i8 = c"ArrayBuffer.prototype.resize".as_ptr();
    let kIsShared = false;
    ResizeHelper(args, isolate, kMethodName, kIsShared)
}

pub type PreserveResizability = u32;
pub const kToFixedLength: PreserveResizability = 0;
pub const kPreserveResizability: PreserveResizability = 1;
pub const kToImmutable: PreserveResizability = 2;

pub unsafe fn ArrayBufferTransfer(
    isolate: *mut Isolate,
    array_buffer: DirectHandle<JSArrayBuffer>,
    new_length: DirectHandle<Object>,
    preserve_resizability: PreserveResizability,
    method_name: *const i8,
) -> Tagged_Object {
    let this_1 = Isolate::array_buffer_allocator(isolate) as *const ArrayBuffer_Allocator;
    let max_allocatable: usize = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).MaxAllocationSize)(this_1);
    // 2. If IsSharedArrayBuffer(arrayBuffer) is true, throw a TypeError
    // exception.
    if *StrongAlias::<SharedFlagTag, bool>::base_value_c69e5(&mut JSArrayBuffer::is_shared(
        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )) != false
    {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_12479::<String_, JSArrayBuffer>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    array_buffer,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut new_byte_length: usize = 0;
    if IsUndefined(new_length.internal_op_deref_const_1a7e3()) {
        // 3. If newLength is undefined, then
        //   a. Let newByteLength be arrayBuffer.[[ArrayBufferByteLength]].
        new_byte_length =
            JSArrayBuffer::GetByteLength(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    } else {
        // 4. Else,
        //   a. Let newByteLength be ? ToIndex(newLength).
        let mut number_new_byte_length = DirectHandle::<Object>::new();
        let isolate_3 = isolate;
        if !Object::ToInteger_Object_DirectHandle(isolate, new_length)
            .internal_To_T_const_289_76f8d::<Object>(&raw mut number_new_byte_length)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        if Object::NumberValue_Tagged_Object(number_new_byte_length.internal_op_deref_const_1a7e3()) < 0.0 {
            let isolate_4 = isolate;
            return Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_4), message_template::kInvalidArrayBufferLength)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if !TryNumberToSize(number_new_byte_length.internal_op_deref_const_1a7e3(), &raw mut new_byte_length)
            || new_byte_length > max_allocatable
        {
            let isolate_5 = isolate;
            return Isolate::Throw(
                isolate_5,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_5),
                        message_template::kInvalidArrayBufferResizeLength,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            method_name,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    // 5. If IsDetachedBuffer(arrayBuffer) is true, throw a TypeError exception.
    if JSArrayBuffer::was_detached(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        let isolate_6 = isolate;
        return Isolate::Throw(
            isolate_6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_6),
                    message_template::kTypedArrayDetachedErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if JSArrayBuffer::is_immutable(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        let isolate_7 = isolate;
        return Isolate::Throw(
            isolate_7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_7),
                    message_template::kTypedArrayImmutableBufferErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let resizable: StrongAlias<ResizableFlagTag, bool>;
    let new_max_byte_length: usize;
    if preserve_resizability == kPreserveResizability
        && *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
            array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ))
    {
        // 6. If preserveResizability is preserve-resizability and
        //    IsResizableArrayBuffer(arrayBuffer) is true, then
        //   a. Let newMaxByteLength be arrayBuffer.[[ArrayBufferMaxByteLength]].
        new_max_byte_length =
            JSArrayBuffer::max_byte_length(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        resizable = StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(true);
    } else {
        // 7. Else,
        //   a. Let newMaxByteLength be empty.
        new_max_byte_length = new_byte_length;
        resizable = StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false);
    }
    // 8. If arrayBuffer.[[ArrayBufferDetachKey]] is not undefined, throw a
    //     TypeError exception.
    if !IsUndefined(JSArrayBuffer::DetachKey(
        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
    )) || !JSArrayBuffer::is_detachable(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        let isolate_8 = isolate;
        return Isolate::Throw(
            isolate_8,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(
                    Isolate::factory(isolate_8),
                    message_template::kDataCloneErrorNonDetachableArrayBuffer,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // After this point the steps are not observable and are performed out of
    // spec order.

    // Case 1: We don't need a BackingStore.
    let result_buffer: DirectHandle<JSArrayBuffer> = if new_byte_length == 0
        && !*StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const resizable)
    {
        // 15. Perform ! DetachArrayBuffer(arrayBuffer).
        JSArrayBuffer::Detach(array_buffer, false, DirectHandle::<Object>::new()).Check();
        // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
        //    newMaxByteLength).
        //
        // Nothing to do for steps 10-14.
        DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(
            Factory::NewJSArrayBufferAndBackingStore_usize(
                Isolate::factory(isolate),
                0,
                new_max_byte_length,
                StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(false),
                resizable,
                allocation_type::kYoung,
            )
            .ToHandleChecked(),
        )
    } else {
        // Case 2: We can reuse the same BackingStore.
        let mut from_backing_store =
            JSArrayBuffer::GetBackingStore(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _from_backing_store = rt::guard(&raw mut from_backing_store);
        if from_backing_store.__Cr_to_bool_const_8afed()
            && !*StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&BackingStore::is_resizable_by_js(
                from_backing_store.op_arrow(),
            ))
            && !*StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const resizable)
            && new_byte_length
                == JSArrayBuffer::GetByteLength(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            // TODO(syg): Consider realloc when the default ArrayBuffer allocator's
            // Reallocate does better than copy.
            //
            // See https://crbug.com/330575496#comment27

            // 15. Perform ! DetachArrayBuffer(arrayBuffer).
            JSArrayBuffer::Detach(array_buffer, false, DirectHandle::<Object>::new()).Check();
            // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
            //    newMaxByteLength).
            DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(Factory::NewJSArrayBuffer(
                Isolate::factory(isolate),
                shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut from_backing_store),
                allocation_type::kYoung,
            ))
        } else {
            // Case 3: We can't reuse the same BackingStore. Copy the buffer.

            if new_byte_length > new_max_byte_length {
                let isolate_9 = isolate;
                return Isolate::Throw(
                    isolate_9,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(
                            Isolate::factory(isolate_9),
                            message_template::kInvalidArrayBufferLength,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            }
            // 9. Let newBuffer be ? AllocateArrayBuffer(%ArrayBuffer%, newByteLength,
            //    newMaxByteLength).
            let mut new_buffer = DirectHandle::<JSArrayBuffer>::new();
            let result = MaybeDirectHandle::<JSArrayBuffer>::internal_new_T_271_1b3f5(
                Factory::NewJSArrayBufferAndBackingStore_usize(
                    Isolate::factory(isolate),
                    new_byte_length,
                    new_max_byte_length,
                    StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(false),
                    resizable,
                    allocation_type::kYoung,
                ),
            );
            if !result.internal_ToHandle_T_const_282_87837(&raw mut new_buffer) {
                let isolate_10 = isolate;
                return Isolate::Throw(
                    isolate_10,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(
                            Isolate::factory(isolate_10),
                            message_template::kArrayBufferAllocationFailed,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            }
            // 10. Let copyLength be min(newByteLength,
            //    arrayBuffer.[[ArrayBufferByteLength]]).
            //
            // (Size comparison is done manually below instead of using min.)

            // 11. Let fromBlock be arrayBuffer.[[ArrayBufferData]].
            let from_data =
                JSArrayBuffer::backing_store(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    as *mut u8;
            // 12. Let toBlock be newBuffer.[[ArrayBufferData]].
            let to_data = JSArrayBuffer::backing_store(new_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                as *mut u8;
            // 13. Perform CopyDataBlockBytes(toBlock, 0, fromBlock, 0, copyLength).
            // 14. NOTE: Neither creation of the new Data Block nor copying from the
            // old
            //     Data Block are observable. Implementations reserve the right to
            //     implement this method as a zero-copy move or a realloc.
            let from_byte_length =
                JSArrayBuffer::GetByteLength(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            if new_byte_length <= from_byte_length {
                CopyBytes::<u8>(to_data, from_data, new_byte_length);
            } else {
                CopyBytes::<u8>(to_data, from_data, from_byte_length);
                rt::memset(
                    to_data.add(from_byte_length) as *mut rt::c_void,
                    0i32,
                    new_byte_length.wrapping_sub(from_byte_length),
                );
            }
            // 15. Perform ! DetachArrayBuffer(arrayBuffer).
            JSArrayBuffer::Detach(array_buffer, false, DirectHandle::<Object>::new()).Check();
            new_buffer
        }
    };
    if preserve_resizability == kToImmutable {
        JSArrayBuffer::MakeImmutable(result_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
    }
    // 16. Return newBuffer.
    Tagged_Object::new_TaggedImpl_1_usize(result_buffer.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.transfer
    /// ArrayBuffer.prototype.transfer([new_length])
    pub unsafe fn ArrayBufferPrototypeTransfer(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.transfer
        // ArrayBuffer.prototype.transfer([new_length])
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
    // 1. Perform ? RequireInternalSlot(arrayBuffer, [[ArrayBufferData]]).
    if !IsJSArrayBuffer(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_ArrayBufferPrototypeTransfer_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArrayBuffer>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let new_length = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    ArrayBufferTransfer(
        isolate,
        DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(array_buffer),
        new_length,
        kPreserveResizability,
        Builtin_Impl_ArrayBufferPrototypeTransfer_kMethodName.p() as *const i8,
    )
}

pub static Builtin_Impl_ArrayBufferPrototypeTransfer_kMethodName: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"ArrayBuffer.prototype.transfer"));

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.transferToFixedLength
    /// ArrayBuffer.prototype.transferToFixedLength([new_length])
    pub unsafe fn ArrayBufferPrototypeTransferToFixedLength(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.transferToFixedLength
        // ArrayBuffer.prototype.transferToFixedLength([new_length])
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
    // 1. Perform ? RequireInternalSlot(arrayBuffer, [[ArrayBufferData]]).
    if !IsJSArrayBuffer(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_ArrayBufferPrototypeTransferToFixedLength_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArrayBuffer>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let new_length = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    ArrayBufferTransfer(
        isolate,
        DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(array_buffer),
        new_length,
        kToFixedLength,
        Builtin_Impl_ArrayBufferPrototypeTransferToFixedLength_kMethodName.p() as *const i8,
    )
}

pub static Builtin_Impl_ArrayBufferPrototypeTransferToFixedLength_kMethodName: rt::Const<[i8; 44]> =
    rt::Const::new(rt::chars(b"ArrayBuffer.prototype.transferToFixedLength"));

/// https://tc39.es/ecma262/#sec-sharedarraybuffer.prototype.grow
/// SharedArrayBuffer.prototype.grow(new_size)
pub unsafe fn Builtin_Impl_SharedArrayBufferPrototypeGrow(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"SharedArrayBuffer.prototype.grow".as_ptr();
    let kIsShared = true;
    ResizeHelper(args, isolate, kMethodName, kIsShared)
}

impl CppBuiltin {
    pub unsafe fn SharedArrayBufferPrototypeGrow(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-sharedarraybuffer.prototype.grow
        // SharedArrayBuffer.prototype.grow(new_size)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SharedArrayBufferPrototypeGrow(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.transferToImmutable
    pub unsafe fn ArrayBufferPrototypeTransferToImmutable(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.transferToImmutable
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
    // 1. Perform ? RequireInternalSlot(arrayBuffer, [[ArrayBufferData]]).
    if !IsJSArrayBuffer(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_ArrayBufferPrototypeTransferToImmutable_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let array_buffer = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArrayBuffer>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let new_length = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    ArrayBufferTransfer(
        isolate,
        DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(array_buffer),
        new_length,
        kToImmutable,
        Builtin_Impl_ArrayBufferPrototypeTransferToImmutable_kMethodName.p() as *const i8,
    )
}

pub static Builtin_Impl_ArrayBufferPrototypeTransferToImmutable_kMethodName: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"ArrayBuffer.prototype.transferToImmutable"));

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-arraybuffer.prototype.sliceToImmutable
    pub unsafe fn ArrayBufferPrototypeSliceToImmutable(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-arraybuffer.prototype.sliceToImmutable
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
