// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/handler-table-builder.cc, src/interpreter/handler-table-builder.h

use crate::src::codegen::handler_table::{CatchPrediction, HandlerTable};
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::interpreter::bytecode_array_builder::ToHandlerTable;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

/// A helper class for constructing exception handler tables for the interpreter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerTableBuilder {
    pub entries: ZoneVector<HandlerTableBuilderEntry>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerTableBuilderEntry {
    /// Bytecode offset starting try-region.
    pub offset_start: i32,
    /// Bytecode offset ending try-region.
    pub offset_end: i32,
    /// Bytecode offset of handler target.
    pub offset_target: i32,
    /// Register holding context for handler.
    /// Optimistic prediction for handler.
    pub context: Register,
    pub catch_prediction: CatchPrediction,
    pub dropped: bool,
}

impl HandlerTableBuilder {
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().entries = ZoneVector::<HandlerTableBuilderEntry>::new(zone);
    }

    /// Builds the actual handler table by copying the current values into a heap
    /// object. Any further mutations to the builder won't be reflected.
    pub unsafe fn to_handler_table_isolate(&self, isolate: Ptr<Isolate>) -> DirectHandle<TrustedByteArray> {
        let mut effective_size: u32 = 0;
        for entry in rt::each(self.entries.begin_mut(), self.entries.end_mut()) {
            if !entry.dropped {
                effective_size = effective_size.wrapping_add(1);
            }
        }
        let table_byte_array = <DirectHandle<TrustedByteArray>>::from_handle(
            isolate
                .factory()
                .new_trusted_byte_array(HandlerTable::length_for_range(effective_size), AllocationType::Trusted),
        );
        rt::local!(table = HandlerTable::construct_from_trusted_byte_array(table_byte_array.deref()));
        let mut table_index: u32 = 0;
        let mut i: usize = 0;
        while i < self.entries.size() {
            'next: {
                let entry = self.entries.index_mut(i);
                if entry.dropped {
                    break 'next;
                }
                let pred = entry.catch_prediction;
                table.set_range_start(table_index, entry.offset_start);
                table.set_range_end(table_index, entry.offset_end);
                table.set_range_handler(table_index, entry.offset_target, pred);
                table.set_range_data(table_index, entry.context.index());
                table_index = table_index.wrapping_add(1);
            }
            i += 1;
        }
        table_byte_array
    }

    pub unsafe fn to_handler_table_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> DirectHandle<TrustedByteArray> {
        let mut effective_size: u32 = 0;
        for entry in rt::each(self.entries.begin_mut(), self.entries.end_mut()) {
            if !entry.dropped {
                effective_size = effective_size.wrapping_add(1);
            }
        }
        let table_byte_array = <DirectHandle<TrustedByteArray>>::from_handle(
            isolate
                .factory()
                .new_trusted_byte_array(HandlerTable::length_for_range(effective_size), AllocationType::Trusted),
        );
        rt::local!(table = HandlerTable::construct_from_trusted_byte_array(table_byte_array.deref()));
        let mut table_index: u32 = 0;
        let mut i: usize = 0;
        while i < self.entries.size() {
            'next: {
                let entry = self.entries.index_mut(i);
                if entry.dropped {
                    break 'next;
                }
                let pred = entry.catch_prediction;
                table.set_range_start(table_index, entry.offset_start);
                table.set_range_end(table_index, entry.offset_end);
                table.set_range_handler(table_index, entry.offset_target, pred);
                table.set_range_data(table_index, entry.context.index());
                table_index = table_index.wrapping_add(1);
            }
            i += 1;
        }
        table_byte_array
    }
}

rt::forward!(HandlerTableBuilder as ToHandlerTable<Isolate>: to_handler_table(&self, isolate: Ptr<Isolate>) -> DirectHandle<TrustedByteArray> = Self::to_handler_table_isolate);
rt::forward!(HandlerTableBuilder as ToHandlerTable<LocalIsolate>: to_handler_table(&self, isolate: Ptr<LocalIsolate>) -> DirectHandle<TrustedByteArray> = Self::to_handler_table_local_isolate);

impl HandlerTableBuilder {
    /// Creates a new handler table entry and returns a {hander_id} identifying the
    /// entry, so that it can be referenced by below setter functions.
    pub unsafe fn new_handler_entry(&self) -> i32 {
        let handler_id = self.entries.size() as i32;
        // Avoid unnecessary spaces
        // clang-format off
        let entry = HandlerTableBuilderEntry {
            offset_start: 0,
            offset_end: 0,
            offset_target: 0,
            context: Register::invalid_value(),
            catch_prediction: CatchPrediction::UNCAUGHT,
            dropped: false,
        };
        // clang-format on
        self.entries.push_back_copy(entry.p());
        handler_id
    }

    /// Setter functions that modify certain values within the handler table entry
    /// being referenced by the given {handler_id}. All values will be encoded by
    /// the resulting {HandlerTable} class when copied into the heap.
    pub unsafe fn set_try_region_start(&self, handler_id: i32, offset: usize) {
        // DCHECK(base::is_value_in_range_for_numeric_type<int>(offset));
        self.entries.index_mut(handler_id as usize).m().offset_start = offset as i32;
    }

    pub unsafe fn set_try_region_end(&self, handler_id: i32, offset: usize) {
        // DCHECK(base::is_value_in_range_for_numeric_type<int>(offset));
        self.entries.index_mut(handler_id as usize).m().offset_end = offset as i32;
    }

    pub unsafe fn set_handler_target(&self, handler_id: i32, offset: usize) {
        // DCHECK(base::is_value_in_range_for_numeric_type<int>(offset));
        self.entries.index_mut(handler_id as usize).m().offset_target = offset as i32;
    }

    pub unsafe fn set_prediction(&self, handler_id: i32, prediction: CatchPrediction) {
        self.entries.index_mut(handler_id as usize).m().catch_prediction = prediction;
    }

    pub unsafe fn set_context_register(&self, handler_id: i32, reg: Register) {
        self.entries.index_mut(handler_id as usize).m().context = reg;
    }

    pub unsafe fn drop_handler_entry(&self, handler_id: i32) {
        self.entries.index_mut(handler_id as usize).m().dropped = true;
    }
}
