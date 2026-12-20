// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/handler-table-builder.cc, src/interpreter/handler-table-builder.h

use crate::src::ast::ast_value_factory::Factory;
use crate::src::codegen::handler_table::{CatchPrediction, HandlerTable};
use crate::src::common::globals::AllocationType;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory_base::{FactoryBase, NewTrustedByteArray};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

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
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).entries = ZoneVector::<HandlerTableBuilderEntry>::new(zone);
    }

    /// Builds the actual handler table by copying the current values into a heap
    /// object. Any further mutations to the builder won't be reflected.
    pub unsafe fn to_handler_table<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
    ) -> DirectHandle<TrustedByteArray>
    where
        FactoryBase<T>: NewTrustedByteArray,
        IsolateT: Factory<T>,
    {
        let mut effective_size: u32 = 0;
        for entry in rt::each(
            ZoneVector::<HandlerTableBuilderEntry>::begin_mut(&raw mut (*this).entries),
            ZoneVector::<HandlerTableBuilderEntry>::end_mut(&raw mut (*this).entries),
        ) {
            if !(*entry).dropped {
                effective_size = effective_size.wrapping_add(1);
            }
        }
        let table_byte_array = DirectHandle::<TrustedByteArray>::from_handle(
            <FactoryBase<T> as NewTrustedByteArray>::new_trusted_byte_array(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                HandlerTable::length_for_range(effective_size),
                AllocationType::Trusted,
            ),
        );
        rt::local!(table = HandlerTable::construct_from_trusted_byte_array(table_byte_array.deref()));
        let mut table_index: u32 = 0;
        let mut i: usize = 0;
        while i < ZoneVector::<HandlerTableBuilderEntry>::size(&raw const (*this).entries) {
            'next: {
                let entry = ZoneVector::<HandlerTableBuilderEntry>::index_mut(&raw mut (*this).entries, i);
                if (*entry).dropped {
                    break 'next;
                }
                let pred = (*entry).catch_prediction;
                HandlerTable::set_range_start(table, table_index, (*entry).offset_start);
                HandlerTable::set_range_end(table, table_index, (*entry).offset_end);
                HandlerTable::set_range_handler(table, table_index, (*entry).offset_target, pred);
                HandlerTable::set_range_data(table, table_index, (*entry).context.index());
                table_index = table_index.wrapping_add(1);
            }
            i += 1;
        }
        table_byte_array
    }

    /// Creates a new handler table entry and returns a {hander_id} identifying the
    /// entry, so that it can be referenced by below setter functions.
    pub unsafe fn new_handler_entry(this: *mut Self) -> i32 {
        let handler_id = ZoneVector::<HandlerTableBuilderEntry>::size(&raw const (*this).entries) as i32;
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
        ZoneVector::<HandlerTableBuilderEntry>::push_back_copy(&raw mut (*this).entries, &raw const entry);
        handler_id
    }

    /// Setter functions that modify certain values within the handler table entry
    /// being referenced by the given {handler_id}. All values will be encoded by
    /// the resulting {HandlerTable} class when copied into the heap.
    pub unsafe fn set_try_region_start(this: *mut Self, handler_id: i32, offset: usize) {
        (*ZoneVector::<HandlerTableBuilderEntry>::index_mut(&raw mut (*this).entries, handler_id as usize))
            .offset_start = offset as i32;
    }

    pub unsafe fn set_try_region_end(this: *mut Self, handler_id: i32, offset: usize) {
        (*ZoneVector::<HandlerTableBuilderEntry>::index_mut(&raw mut (*this).entries, handler_id as usize))
            .offset_end = offset as i32;
    }

    pub unsafe fn set_handler_target(this: *mut Self, handler_id: i32, offset: usize) {
        (*ZoneVector::<HandlerTableBuilderEntry>::index_mut(&raw mut (*this).entries, handler_id as usize))
            .offset_target = offset as i32;
    }

    pub unsafe fn set_prediction(this: *mut Self, handler_id: i32, prediction: CatchPrediction) {
        (*ZoneVector::<HandlerTableBuilderEntry>::index_mut(&raw mut (*this).entries, handler_id as usize))
            .catch_prediction = prediction;
    }

    pub unsafe fn set_context_register(this: *mut Self, handler_id: i32, reg: Register) {
        (*ZoneVector::<HandlerTableBuilderEntry>::index_mut(&raw mut (*this).entries, handler_id as usize)).context =
            reg;
    }

    pub unsafe fn drop_handler_entry(this: *mut Self, handler_id: i32) {
        (*ZoneVector::<HandlerTableBuilderEntry>::index_mut(&raw mut (*this).entries, handler_id as usize)).dropped =
            true;
    }
}
