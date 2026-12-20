// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/pending-optimization-table.cc, src/codegen/pending-optimization-table.h

use crate::src::base::platform::mutex::MutexGuard;
use crate::src::common::globals::{AllocationType, MinimumCapacity};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, direct_handle_tagged_local_isolate, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::cast;
use crate::src::objects::hash_table::{HashTable, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined_object};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;

/// This class adds the functionality to properly test the optimized code. This
/// is only for use in tests. All these functions should only be called when
/// testing_d8_flag_for_tests is set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualOptimizationTable {
    pub _empty: u8,
}

impl ManualOptimizationTable {
    /// This function should be called before we mark the function for
    /// optimization. It should be called when |function| is already compiled and
    /// has a feedback vector allocated, and it blocks heuristic optimization.
    ///
    /// This also holds on to the bytecode strongly, preventing the bytecode from
    /// being flushed.
    pub unsafe fn mark_function_for_manual_optimization(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        is_compiled_scope: *mut IsCompiledScope,
    ) {
        let shared_info = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            isolate,
        );
        let mut table: Handle<ObjectHashTable> =
            if is_undefined_object(Heap::functions_marked_for_manual_optimization(Isolate::heap_mut(isolate))) {
                HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                    isolate,
                    1,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                )
            } else {
                handle::<Tagged<ObjectHashTable>, ObjectHashTable>(
                    cast::<TaggedObject, Tagged<ObjectHashTable>, ObjectHashTable, Object>(
                        Heap::functions_marked_for_manual_optimization(Isolate::heap_mut(isolate)),
                    ),
                    isolate,
                )
            };
        // We want to keep the function's BytecodeArray alive as bytecode flushing
        // may otherwise delete it. However, we can't directly store a reference to
        // the BytecodeArray inside the hash table as the BytecodeArray lives in
        // trusted space (outside of the main pointer compression cage) when the
        // sandbox is enabled. So instead, we reference the BytecodeArray's
        // in-sandbox wrapper object.
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
            isolate,
            table,
            DirectHandle::<Object>::from_direct_handle_shared_function_info(shared_info),
            DirectHandle::<Object>::from_direct_handle_bytecode_wrapper(direct_handle_tagged::<
                Tagged<BytecodeWrapper>,
                BytecodeWrapper,
            >(
                BytecodeArray::wrapper(
                    SharedFunctionInfo::get_bytecode_array_isolate(shared_info.arrow().arrow().arrow(), isolate)
                        .arrow(),
                ),
                isolate,
            )),
        );
        Heap::set_functions_marked_for_manual_optimization_2(
            Isolate::heap_mut(isolate),
            TaggedObject::from_tagged_impl(table.deref().base.base),
        );
    }

    /// Returns true if mark_function_for_manual_optimization was called with this
    /// function.
    pub unsafe fn is_marked_for_manual_optimization(isolate: *mut Isolate, function: Tagged<JSFunction>) -> bool {
        let table = DirectHandle::<Object>::with_object_object(
            Heap::functions_marked_for_manual_optimization(Isolate::heap_mut(isolate)),
            isolate,
        );
        let entry = DirectHandle::<Object>::with_object_object(
            if is_undefined_object(table.deref_object()) {
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base)
            } else {
                ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                    cast::<DirectHandle<Object>, DirectHandle<ObjectHashTable>, ObjectHashTable, Object>(table)
                        .arrow()
                        .arrow()
                        .arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                    DirectHandle::<Object>::from_direct_handle_shared_function_info(direct_handle_tagged::<
                        Tagged<SharedFunctionInfo>,
                        SharedFunctionInfo,
                    >(
                        JSFunction::shared(function.arrow()),
                        isolate,
                    )),
                )
            },
            isolate,
        );
        !is_the_hole_object(entry.deref_object())
    }

    /// Mark a function to disable eager inlining for it in optimizing compilers.
    pub unsafe fn mark_function_for_disabled_eager_inlining(isolate: *mut Isolate, function: DirectHandle<JSFunction>) {
        let _guard = rt::scoped(MutexGuard::new(Isolate::shared_function_info_access(isolate)));
        let shared_info = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            isolate,
        );
        let mut table: Handle<ObjectHashTable> =
            if is_undefined_object(Heap::functions_marked_for_disabled_eager_inlining(Isolate::heap_mut(isolate))) {
                HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                    isolate,
                    1,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                )
            } else {
                handle::<Tagged<ObjectHashTable>, ObjectHashTable>(
                    cast::<TaggedObject, Tagged<ObjectHashTable>, ObjectHashTable, Object>(
                        Heap::functions_marked_for_disabled_eager_inlining(Isolate::heap_mut(isolate)),
                    ),
                    isolate,
                )
            };
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
            isolate,
            table,
            DirectHandle::<Object>::from_direct_handle_shared_function_info(shared_info),
            DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
        );
        Heap::set_functions_marked_for_disabled_eager_inlining_2(
            Isolate::heap_mut(isolate),
            TaggedObject::from_tagged_impl(table.deref().base.base),
        );
    }

    /// Returns true if mark_function_for_disabled_eager_inlining was called with this
    /// function.
    pub unsafe fn is_marked_for_disabled_eager_inlining(
        isolate: *mut LocalIsolate,
        function: Tagged<SharedFunctionInfo>,
    ) -> bool {
        if !V8_FLAGS.allow_natives_syntax.to_bool() {
            return false;
        }
        rt::object!(
            mutex_guard = MutexGuardIfOffThread::construct(LocalIsolate::shared_function_info_access(isolate), isolate)
        );
        let table = Heap::functions_marked_for_disabled_eager_inlining(Isolate::heap_mut(
            LocalIsolate::get_main_thread_isolate_unsafe(isolate),
        ));
        if is_undefined_object(table) {
            return false;
        }
        let entry = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
            cast::<TaggedObject, Tagged<ObjectHashTable>, ObjectHashTable, Object>(table).arrow()
                as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
            DirectHandle::<Object>::from_direct_handle_shared_function_info(direct_handle_tagged_local_isolate::<
                Tagged<SharedFunctionInfo>,
                SharedFunctionInfo,
            >(function, isolate)),
        );
        !is_the_hole_object(entry)
    }
}
