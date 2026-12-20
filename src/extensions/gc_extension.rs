// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/gc-extension.cc, src/extensions/gc-extension.h

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_callbacks::kGCCallbackFlagForced;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Just_GCOptions, Just_GCOptions_148, Maybe, Nothing_GCOptions};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_platform::{Platform, TaskRunner, TaskRunner_vtable, Task_vtable};
use crate::include::v8_primitive::{
    Primitive, String_, String__ExternalOneByteStringResource, String__WriteFlags, Undefined, new_string_type,
};
use crate::include::v8_promise::{Promise, Promise_Resolver};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_i8_array};
use crate::lib::source_location::{__Cr_source_location___impl_value_ad48a, source_location};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::opaque::{PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{NEW_SPACE, garbage_collection_reason};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_AsyncGC_54d8;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::heap::{EmbedderStackStateScope, Heap, embedder_stack_state_origin, gc_flag};
use crate::src::init::v8::V8;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::tasks::cancelable_task::{Cancelable, CancelableTask, Cancelable_Status};
use rt::offset_of;

pub static kDefaultHeapSnapshotFileName: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"heap.heapsnapshot"));

pub type GCType = i32;
pub mod gc_type {
    pub const kMinor: i32 = 0;
    pub const kMajor: i32 = 1;
    pub const kMajorWithSnapshot: i32 = 2;
}

pub type ExecutionType = i32;
pub mod execution_type {
    pub const kAsync: i32 = 0;
    pub const kSync: i32 = 1;
}

pub type Flavor = i32;
pub mod flavor {
    pub const kRegular: i32 = 0;
    pub const kLastResort: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCOptions {
    pub type_: GCType,
    pub execution: ExecutionType,
    pub flavor: Flavor,
    pub filename: basic_string<i8>,
}

impl rt::Destroy for GCOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCOptions) { GCOptions::dtor(this) }
}

impl GCOptions {
    #[inline]
    pub unsafe fn local_ctor_GCOptions_ref_336c7(this: *mut Self, p1: *const Self) {
        (*this).type_ = (*p1).type_;
        (*this).execution = (*p1).execution;
        (*this).flavor = (*p1).flavor;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).filename, &raw const (*p1).filename);
    }

    #[inline]
    pub unsafe fn local_ctor_GCOptions_ref_cad57(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        (*this).execution = (*p1).execution;
        (*this).flavor = (*p1).flavor;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).filename, &raw mut (*p1).filename);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).execution = (*p1).execution;
        (*this).flavor = (*p1).flavor;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).filename, &raw const (*p1).filename);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).filename); }

    #[inline]
    pub unsafe fn GetDefault(ret: *mut Self) {
        let filename: *const i8 = if !(*v8_flags.p()).heap_snapshot_path.to_i8_ptr().is_null() {
            (*v8_flags.p()).heap_snapshot_path.to_i8_ptr()
        } else {
            kDefaultHeapSnapshotFileName.p() as *const i8
        };
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), filename, rt::zeroed!(allocator<i8>));
            Self::ctor_GCType(ret, gc_type::kMajor, execution_type::kSync, flavor::kRegular, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn GetDefaultForTruthyWithoutOptionsBag(ret: *mut Self) {
        let filename: *const i8 = if !(*v8_flags.p()).heap_snapshot_path.to_i8_ptr().is_null() {
            (*v8_flags.p()).heap_snapshot_path.to_i8_ptr()
        } else {
            kDefaultHeapSnapshotFileName.p() as *const i8
        };
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), filename, rt::zeroed!(allocator<i8>));
            Self::ctor_GCType(ret, gc_type::kMinor, execution_type::kSync, flavor::kRegular, t_1.live());
        }
    }

    /// Used with Nothing<GCOptions>.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { <basic_string<i8>>::ctor(&raw mut (*this).filename); }

    #[inline]
    pub unsafe fn ctor_GCType(
        this: *mut Self,
        type_: GCType,
        execution: ExecutionType,
        flavor: Flavor,
        filename: *mut basic_string<i8>,
    ) {
        (*this).type_ = type_;
        (*this).execution = execution;
        (*this).flavor = flavor;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).filename, filename);
    }
}

pub unsafe fn ReadProperty(
    isolate: *mut Isolate,
    ctx: Local<Context>,
    object: Local<Object>,
    key: *const i8,
) -> MaybeLocal<String_> {
    let k =
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, key, new_string_type::kNormal, -1));
    let maybe_property = Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&raw const object),
        ctx,
        Local::<Value>::new_T_373::<String_>(k),
    );
    let mut property = Local::<Value>::new();
    if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(&raw const maybe_property, &raw mut property)
        || !Value::IsString(Local::<Value>::op_arrow(&raw const property))
    {
        return MaybeLocal::<String_>::new();
    }
    MaybeLocal::<String_>::v8_new_T_741_65e77(property.v8_As_const_432_fa655::<String_>())
}

pub unsafe fn ParseType(
    isolate: *mut Isolate,
    mut maybe_type: MaybeLocal<String_>,
    options: *mut GCOptions,
    found_options_object: *mut bool,
) {
    if maybe_type.IsEmpty() {
        return;
    }
    let type_ = MaybeLocal::<String_>::ToLocalChecked(&raw mut maybe_type);
    if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const type_) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"minor".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).type_ = gc_type::kMinor;
    } else if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const type_) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"major".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).type_ = gc_type::kMajor;
    } else if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const type_) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"major-snapshot".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).type_ = gc_type::kMajorWithSnapshot;
    }
}

pub unsafe fn ParseExecution(
    isolate: *mut Isolate,
    mut maybe_execution: MaybeLocal<String_>,
    options: *mut GCOptions,
    found_options_object: *mut bool,
) {
    if maybe_execution.IsEmpty() {
        return;
    }
    let type_ = MaybeLocal::<String_>::ToLocalChecked(&raw mut maybe_execution);
    if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const type_) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"async".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).execution = execution_type::kAsync;
    } else if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const type_) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"sync".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).execution = execution_type::kSync;
    }
}

pub unsafe fn ParseFlavor(
    isolate: *mut Isolate,
    mut maybe_execution: MaybeLocal<String_>,
    options: *mut GCOptions,
    found_options_object: *mut bool,
) {
    if maybe_execution.IsEmpty() {
        return;
    }
    let type_ = MaybeLocal::<String_>::ToLocalChecked(&raw mut maybe_execution);
    if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const type_) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"regular".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).flavor = flavor::kRegular;
    } else if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const type_) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"last-resort".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        *found_options_object = true;
        (*options).flavor = flavor::kLastResort;
    }
}

pub unsafe fn Parse(ret: *mut Maybe<GCOptions>, isolate: *mut Isolate, info: *const FunctionCallbackInfo<Value>) {
    // Default values.
    let mut options = rt::room!(GCOptions);
    GCOptions::GetDefault(&raw mut options);
    let _options = rt::guard(&raw mut options);
    // This will only ever transition to true if one property is found. It will
    // never toggle.
    let mut found_options_object = false;
    if Value::IsObject(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info, 0)))
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ctx = Isolate::GetCurrentContext(isolate);
        let param = Local::<Object>::v8_Cast_T_416_d5435::<Value>(FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0));
        rt::local!(catch_block, TryCatch);
        TryCatch::ctor(catch_block, isolate);
        let _catch_block = rt::guard(catch_block);
        ParseType(
            isolate,
            ReadProperty(isolate, ctx, param, c"type".as_ptr()),
            &raw mut options,
            &raw mut found_options_object,
        );
        if TryCatch::HasCaught(catch_block) {
            TryCatch::ReThrow(catch_block);
            Nothing_GCOptions(ret);
            return;
        }
        ParseExecution(
            isolate,
            ReadProperty(isolate, ctx, param, c"execution".as_ptr()),
            &raw mut options,
            &raw mut found_options_object,
        );
        if TryCatch::HasCaught(catch_block) {
            TryCatch::ReThrow(catch_block);
            Nothing_GCOptions(ret);
            return;
        }
        ParseFlavor(
            isolate,
            ReadProperty(isolate, ctx, param, c"flavor".as_ptr()),
            &raw mut options,
            &raw mut found_options_object,
        );
        if TryCatch::HasCaught(catch_block) {
            TryCatch::ReThrow(catch_block);
            Nothing_GCOptions(ret);
            return;
        }
        if options.type_ == gc_type::kMajorWithSnapshot {
            let maybe_filename = ReadProperty(isolate, ctx, param, c"filename".as_ptr());
            if TryCatch::HasCaught(catch_block) {
                TryCatch::ReThrow(catch_block);
                Nothing_GCOptions(ret);
                return;
            }
            let mut filename = Local::<String_>::new();
            if MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(&raw const maybe_filename, &raw mut filename) {
                let buffer_size =
                    String_::Utf8Length(Local::<String_>::op_arrow(&raw const filename), isolate).wrapping_add(1);
                let mut buffer =
                    unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(buffer_size, 0)) as *mut i8);
                let _buffer = rt::guard(&raw mut buffer);
                String_::WriteUtf8(
                    Local::<String_>::op_arrow(&raw const filename),
                    isolate,
                    buffer.get(),
                    buffer_size,
                    String__WriteFlags::kNullTerminate as i32,
                    std::ptr::null_mut::<usize>(),
                );
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_2.p(), buffer.get(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut options.filename, t_2.live());
                }
                // Not setting found_options_object as the option only makes sense with
                // properly set type anyways.
                rt::check!(found_options_object, V8_Fatal, c"found_options_object");
            }
        }
    }
    // If the parameter is not an object or if it does not define any relevant
    // options, default to legacy behavior.
    if !found_options_object {
        {
            rt::temp!(t_3, GCOptions);
            GCOptions::GetDefaultForTruthyWithoutOptionsBag(t_3.p());
            Just_GCOptions_148(ret, t_3.live());
        }
        return;
    }
    Just_GCOptions(ret, &raw const options);
}

pub unsafe fn InvokeGC(isolate: *mut Isolate, gc_options: *mut GCOptions) {
    let heap = crate::src::execution::isolate::Isolate::heap(isolate as *mut crate::src::execution::isolate::Isolate);
    rt::local!(stack_scope, EmbedderStackStateScope);
    EmbedderStackStateScope::ctor(
        stack_scope,
        heap,
        if (*gc_options).execution == execution_type::kAsync {
            embedder_stack_state_origin::kImplicitThroughTask
        } else {
            embedder_stack_state_origin::kExplicitInvocation
        },
        if (*gc_options).execution == execution_type::kAsync {
            embedder_stack_state::kNoHeapPointers
        } else {
            embedder_stack_state::kMayContainHeapPointers
        },
    );
    let _stack_scope = rt::guard(stack_scope);
    match (*gc_options).type_ {
        gc_type::kMinor => {
            Heap::CollectGarbage(
                heap,
                NEW_SPACE,
                garbage_collection_reason::kTesting,
                kGCCallbackFlagForced,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
            );
        }
        gc_type::kMajor => match (*gc_options).flavor {
            flavor::kRegular => {
                Heap::PreciseCollectAllGarbage(
                    heap,
                    <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
                    garbage_collection_reason::kTesting,
                    kGCCallbackFlagForced,
                );
            }
            flavor::kLastResort => {
                Heap::CollectAllAvailableGarbage(heap, garbage_collection_reason::kTesting);
            }
            _ => {}
        },
        gc_type::kMajorWithSnapshot => {
            Heap::PreciseCollectAllGarbage(
                heap,
                <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
                garbage_collection_reason::kTesting,
                kGCCallbackFlagForced,
            );
            let heap_profiler = Heap::heap_profiler(heap);
            {
                rt::temp!(t_1, basic_string<i8>);
                HeapProfiler::TakeSnapshotToFile(
                    heap_profiler,
                    HeapProfiler::GetDefaultHeapSnapshotOptionsForTestingUsage(),
                    {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*gc_options).filename);
                        t_1.live()
                    },
                );
            }
        }
        _ => {}
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGC {
    pub base: CancelableTask,
    pub isolate_: *mut Isolate,
    /// We use Persistent and not Global here because d8 can terminate the main
    /// thread prematurely (with `d8.terminate()`) while an AsyncGC task is still
    /// scheduled. In such a case we must not destroy the Persistent below.
    pub ctx_: Persistent<Context>,
    pub resolver_: Persistent<Promise_Resolver>,
    pub options_: GCOptions,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGC_vtable {
    pub destroy: unsafe fn(*mut AsyncGC),
    pub delete: unsafe fn(*mut AsyncGC),
    pub Run: unsafe fn(*mut AsyncGC),
    pub RunInternal: unsafe fn(*mut AsyncGC),
}

pub static AsyncGC_VTABLE: rt::Const<(rt::VTable<AsyncGC_vtable>, rt::VTable<Task_vtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncGC_vtable {
            destroy: AsyncGC::dtor,
            delete: |p0| unsafe {
                AsyncGC::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: AsyncGC::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AsyncGC, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                AsyncGC::dtor((p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_Task)) as *mut AsyncGC)
            },
            delete: |p0| unsafe {
                AsyncGC::dtor((p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_Task)) as *mut AsyncGC);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(AsyncGC, base.base_Task)) as *mut rt::c_void);
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
        },
    },
));

impl AsyncGC {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        resolver: Local<Promise_Resolver>,
        options: *mut GCOptions,
    ) {
        CancelableTask::ctor(this as *mut CancelableTask, isolate as *mut crate::src::execution::isolate::Isolate);
        (*this).base.base_Cancelable.vptr = &raw const AsyncGC_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const AsyncGC_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).ctx_ = Persistent::<Context>::new_Isolate_ptr(isolate, Isolate::GetCurrentContext(isolate));
        (*this).resolver_ = Persistent::<Promise_Resolver>::new_Isolate_ptr(isolate, resolver);
        GCOptions::local_ctor_GCOptions_ref_336c7(&raw mut (*this).options_, options);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Check if the task was running and not cancelled.
        let mut previous: Cancelable_Status = 0;
        if Cancelable::TryRun(this as *mut Cancelable, &raw mut previous) || previous == Cancelable::kRunning {
            PersistentBase::<Context>::Reset(&raw mut (*this).ctx_.base);
            PersistentBase::<Promise_Resolver>::Reset(&raw mut (*this).resolver_.base);
        } else {
            // The task is never cancelled manually but only on Isolate tear down
            // which destroyes the handles unconditionally. As such, this doesn't
            // create leaks.
        }
        GCOptions::dtor(&raw mut (*this).options_);
        Persistent::<Promise_Resolver>::dtor(&raw mut (*this).resolver_);
        Persistent::<Context>::dtor(&raw mut (*this).ctx_);
        CancelableTask::dtor(this as *mut CancelableTask);
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        {
            rt::temp!(t_1, GCOptions);
            InvokeGC((*this).isolate_, {
                GCOptions::local_ctor_GCOptions_ref_336c7(t_1.p(), &raw const (*this).options_);
                t_1.live()
            });
        }
        let resolver =
            Local::<Promise_Resolver>::v8_New_Isolate_ptr_T_4951b((*this).isolate_, &raw const (*this).resolver_.base);
        let ctx = Local::<Context>::v8_New_Isolate_ptr_T_4951b((*this).isolate_, &raw const (*this).ctx_.base);
        rt::local!(microtasks_scope, MicrotasksScope);
        MicrotasksScope::ctor(microtasks_scope, ctx, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasks_scope = rt::guard(microtasks_scope);
        Maybe::<bool>::v8_ToChecked_const_dd023(&Promise_Resolver::Resolve(
            Local::<Promise_Resolver>::op_arrow(&raw const resolver),
            ctx,
            Local::<Value>::new_T_373::<Primitive>(Undefined((*this).isolate_)),
        ));
    }
}

impl GCExtension {
    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String_>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::New(
            isolate,
            Some(Self::GC),
            Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kThrow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }

    pub unsafe fn GC(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        // Immediate bailout if no arguments are provided.
        if FunctionCallbackInfo::<Value>::Length(info) == 0 {
            {
                rt::temp!(t_1, GCOptions);
                GCOptions::GetDefault(t_1.p());
                InvokeGC(isolate, t_1.live());
            }
            return;
        }
        rt::local!(options, GCOptions);
        GCOptions::ctor(options);
        let _options = rt::guard(options);
        if {
            rt::temp!(t_2, Maybe<GCOptions>);
            Parse(t_2.p(), isolate, info);
            !Maybe::<GCOptions>::To_GCOptions_ptr(t_2.live(), options)
        } {
            // Parsing ran into an exception. Just bail out without GC in this case.
            return;
        }
        match (*options).execution {
            execution_type::kSync => {
                rt::temp!(t_3, GCOptions);
                GCOptions::local_ctor_GCOptions_ref_336c7(t_3.p(), options);
                InvokeGC(isolate, t_3.live());
            }
            execution_type::kAsync => {
                let _scope = rt::scoped(HandleScope::new(isolate));
                let resolver = MaybeLocal::<Promise_Resolver>::ToLocalChecked(&mut Promise_Resolver::New(
                    Isolate::GetCurrentContext(isolate),
                ));
                ReturnValue::<Value>::Set_T::<Promise>(
                    &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                    >(info),
                    Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(&raw const resolver)),
                );
                let mut task_runner = Platform::GetForegroundTaskRunner(V8::GetCurrentPlatform(), isolate);
                let _task_runner = rt::guard(&raw mut task_runner);
                let this_4 = task_runner.op_arrow() as *const TaskRunner;
                rt::check!(
                    ((**(this_4 as *const *const TaskRunner_vtable)).NonNestableTasksEnabled)(this_4),
                    V8_Fatal,
                    c"task_runner->NonNestableTasksEnabled()"
                );
                TaskRunner::PostNonNestableTask(
                    task_runner.op_arrow(),
                    __Cr_unique_ptr_Task_abff1::new_AsyncGC_2c18(
                        &mut rt::scoped(make_unique_AsyncGC_54d8(isolate, resolver, options)).0,
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ad48a.p() }),
                );
            }
            _ => {}
        }
    }
}

/// Provides garbage collection on invoking |fun_name|(options), where
/// - options is a dictionary like object. See supported properties below.
/// - no parameter defaults to options:
///   {type: 'major', execution: 'sync'}.
/// - truthy parameter that is not setting any options:
///   {type: 'minor', execution: 'sync'}.
///
/// Exceptions that occur during parsing the options bag are preserved and result
/// in skipping the GC call.
///
/// Supported options:
/// - type:
///     - 'major': Full GC.
///     - 'minor': Young generation GC.
///     - 'major-snapshot': Full GC with taking a heap snapshot at the same time.
/// - execution: 'sync' or 'async' for synchronous and asynchronous
///   execution, respectively.
/// - flavor:
///     - 'regular': A regular GC.
///     - 'last-resort': A last resort GC.
/// - filename: Filename for the snapshot in case the type was
///   'major-snapshot'.
///
/// Returns a Promise that resolves when GC is done when asynchronous execution
/// is requested, and undefined otherwise.
///
/// Frequent use cases (assuming --expose-gc):
/// 1. Just perform a GC to check whether things improve: `gc()`
/// 2. Test that certain objects indeed are reclaimed:
///   `await gc({type:'major', execution:'async'})`
/// 3. Same as 2. but with checking why things did go wrong in a snapshot:
///   `await gc({type:'major-snapshot', execution:'async'})`
/// 4. Synchronous last resort GC:
///   `gc({type:'major',execution:'sync',flavor:'last-resort'})`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCExtension_vtable {
    pub destroy: unsafe fn(*mut GCExtension),
    pub delete: unsafe fn(*mut GCExtension),
    pub GetNativeFunctionTemplate: unsafe fn(*mut GCExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCExtension {
    pub vptr: *const rt::Table,
    pub name_: *const i8,
    pub source_: *mut String__ExternalOneByteStringResource,
    pub dep_count_: i32,
    pub deps_: *mut *const i8,
    pub auto_enable_: bool,
    pub buffer_: [i8; 50],
}

pub static GCExtension_VTABLE: rt::Const<(rt::VTable<GCExtension_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCExtension_vtable {
        destroy: GCExtension::dtor,
        delete: |p0| unsafe {
            GCExtension::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetNativeFunctionTemplate: |p0, p1, p2| unsafe {
            GCExtension::GetNativeFunctionTemplate(p0, p1, rt::same_bytes(p2))
        },
    },
},));

impl GCExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Extension::dtor(this as *mut Extension); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, fun_name: *const i8) {
        (*this).vptr = &raw const GCExtension_VTABLE.0.0.slots as *const rt::Table;
        Extension::ctor(
            this as *mut Extension,
            c"v8/gc".as_ptr(),
            Self::BuildSource(&raw mut (*this).buffer_ as *mut i8, size_of::<[i8; 50]>(), fun_name),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).vptr = &raw const GCExtension_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn BuildSource(buf: *mut i8, size: usize, fun_name: *const i8) -> *const i8 {
        SNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_usize_439_06eeb(buf, size),
            c"native function %s();".as_ptr(),
            rt::va!(fun_name),
        );
        buf
    }
}
