// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/handler-table-builder.cc, src/interpreter/handler-table-builder.h

use crate::src::codegen::handler_table::{HandlerTable, HandlerTable_CatchPrediction};
use crate::src::common::globals::allocation_type;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::DirectHandle_TrustedByteArray;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneVector_Entry_a7731;

impl HandlerTableBuilder {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).entries_ = internal_ZoneVector_Entry_a7731::new(zone);
    }

    pub unsafe fn ToHandlerTable_Isolate(this: *mut Self, isolate: *mut Isolate) -> DirectHandle_TrustedByteArray {
        let mut effective_size: u32 = 0;
        for entry in rt::each(
            internal_ZoneVector_Entry_a7731::begin(&raw mut (*this).entries_),
            internal_ZoneVector_Entry_a7731::end(&raw mut (*this).entries_),
        ) {
            if !(*entry).dropped {
                effective_size = effective_size.wrapping_add(1);
            }
        }
        let table_byte_array =
            DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_Factory::NewTrustedByteArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                HandlerTable::LengthForRange(effective_size),
                allocation_type::kTrusted,
            ));
        let mut table = rt::room!(HandlerTable);
        HandlerTable::ctor_Tagged_TrustedByteArray(&raw mut table, table_byte_array.op_deref());
        let mut table_index: u32 = 0;
        let mut i: usize = 0;
        while i < internal_ZoneVector_Entry_a7731::size(&raw const (*this).entries_) {
            'next: {
                let entry: *mut HandlerTableBuilder_Entry =
                    internal_ZoneVector_Entry_a7731::op_index(&raw mut (*this).entries_, i);
                if (*entry).dropped {
                    break 'next;
                }
                let pred = (*entry).catch_prediction_;
                HandlerTable::SetRangeStart(&raw mut table, table_index, (*entry).offset_start);
                HandlerTable::SetRangeEnd(&raw mut table, table_index, (*entry).offset_end);
                HandlerTable::SetRangeHandler(&raw mut table, table_index, (*entry).offset_target, pred);
                HandlerTable::SetRangeData(&raw mut table, table_index, (*entry).context.index());
                table_index = table_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        table_byte_array
    }

    pub unsafe fn ToHandlerTable_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle_TrustedByteArray {
        let mut effective_size: u32 = 0;
        for entry in rt::each(
            internal_ZoneVector_Entry_a7731::begin(&raw mut (*this).entries_),
            internal_ZoneVector_Entry_a7731::end(&raw mut (*this).entries_),
        ) {
            if !(*entry).dropped {
                effective_size = effective_size.wrapping_add(1);
            }
        }
        let table_byte_array =
            DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_LocalFactory::NewTrustedByteArray(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                HandlerTable::LengthForRange(effective_size),
                allocation_type::kTrusted,
            ));
        let mut table = rt::room!(HandlerTable);
        HandlerTable::ctor_Tagged_TrustedByteArray(&raw mut table, table_byte_array.op_deref());
        let mut table_index: u32 = 0;
        let mut i: usize = 0;
        while i < internal_ZoneVector_Entry_a7731::size(&raw const (*this).entries_) {
            'next: {
                let entry: *mut HandlerTableBuilder_Entry =
                    internal_ZoneVector_Entry_a7731::op_index(&raw mut (*this).entries_, i);
                if (*entry).dropped {
                    break 'next;
                }
                let pred = (*entry).catch_prediction_;
                HandlerTable::SetRangeStart(&raw mut table, table_index, (*entry).offset_start);
                HandlerTable::SetRangeEnd(&raw mut table, table_index, (*entry).offset_end);
                HandlerTable::SetRangeHandler(&raw mut table, table_index, (*entry).offset_target, pred);
                HandlerTable::SetRangeData(&raw mut table, table_index, (*entry).context.index());
                table_index = table_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        table_byte_array
    }

    pub unsafe fn NewHandlerEntry(this: *mut Self) -> i32 {
        let handler_id = internal_ZoneVector_Entry_a7731::size(&raw const (*this).entries_) as i32;
        // Avoid unnecessary spaces
        // clang-format off
        let entry = HandlerTableBuilder_Entry {
            offset_start: 0,
            offset_end: 0,
            offset_target: 0,
            context: Register::invalid_value(),
            catch_prediction_: HandlerTable::UNCAUGHT,
            dropped: false,
        };
        // clang-format on
        internal_ZoneVector_Entry_a7731::push_back(&raw mut (*this).entries_, &raw const entry);
        handler_id
    }

    pub unsafe fn SetTryRegionStart(this: *mut Self, handler_id: i32, offset: usize) {
        (*internal_ZoneVector_Entry_a7731::op_index(&raw mut (*this).entries_, handler_id as usize)).offset_start =
            offset as i32;
    }

    pub unsafe fn SetTryRegionEnd(this: *mut Self, handler_id: i32, offset: usize) {
        (*internal_ZoneVector_Entry_a7731::op_index(&raw mut (*this).entries_, handler_id as usize)).offset_end =
            offset as i32;
    }

    pub unsafe fn SetHandlerTarget(this: *mut Self, handler_id: i32, offset: usize) {
        (*internal_ZoneVector_Entry_a7731::op_index(&raw mut (*this).entries_, handler_id as usize)).offset_target =
            offset as i32;
    }

    pub unsafe fn SetPrediction(this: *mut Self, handler_id: i32, prediction: HandlerTable_CatchPrediction) {
        (*internal_ZoneVector_Entry_a7731::op_index(&raw mut (*this).entries_, handler_id as usize))
            .catch_prediction_ = prediction;
    }

    pub unsafe fn SetContextRegister(this: *mut Self, handler_id: i32, reg: Register) {
        (*internal_ZoneVector_Entry_a7731::op_index(&raw mut (*this).entries_, handler_id as usize)).context = reg;
    }

    pub unsafe fn DropHandlerEntry(this: *mut Self, handler_id: i32) {
        (*internal_ZoneVector_Entry_a7731::op_index(&raw mut (*this).entries_, handler_id as usize)).dropped = true;
    }
}

// A helper class for constructing exception handler tables for the interpreter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerTableBuilder {
    pub entries_: internal_ZoneVector_Entry_a7731,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerTableBuilder_Entry {
    pub offset_start: i32,
    pub offset_end: i32,
    pub offset_target: i32,
    pub context: Register,
    // Optimistic prediction for handler.
    pub catch_prediction_: HandlerTable_CatchPrediction,
    pub dropped: bool,
}
