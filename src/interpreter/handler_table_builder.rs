// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/handler-table-builder.cc, src/interpreter/handler-table-builder.h

use crate::src::codegen::handler_table::{HandlerTable, HandlerTable_CatchPrediction};
use crate::src::common::globals::allocation_type;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl HandlerTableBuilder {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).entries_ = ZoneVector::<HandlerTableBuilder_Entry>::new(zone);
    }

    /// Builds the actual handler table by copying the current values into a heap
    /// object. Any further mutations to the builder won't be reflected.
    pub unsafe fn ToHandlerTable_Isolate(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<TrustedByteArray> {
        let mut effective_size: u32 = 0;
        for entry in rt::each(
            ZoneVector::<HandlerTableBuilder_Entry>::begin(&raw mut (*this).entries_),
            ZoneVector::<HandlerTableBuilder_Entry>::end(&raw mut (*this).entries_),
        ) {
            if !(*entry).dropped {
                effective_size = effective_size.wrapping_add(1);
            }
        }
        let table_byte_array = DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                HandlerTable::LengthForRange(effective_size),
                allocation_type::kTrusted,
            ),
        );
        rt::local!(table, HandlerTable);
        HandlerTable::ctor_Tagged_TrustedByteArray(table, table_byte_array.internal_op_deref_const_6bcd5());
        let mut table_index: u32 = 0;
        let mut i: usize = 0;
        while i < ZoneVector::<HandlerTableBuilder_Entry>::size(&raw const (*this).entries_) {
            'next: {
                let entry = ZoneVector::<HandlerTableBuilder_Entry>::op_index(&raw mut (*this).entries_, i);
                if (*entry).dropped {
                    break 'next;
                }
                let pred = (*entry).catch_prediction_;
                HandlerTable::SetRangeStart(table, table_index, (*entry).offset_start);
                HandlerTable::SetRangeEnd(table, table_index, (*entry).offset_end);
                HandlerTable::SetRangeHandler(table, table_index, (*entry).offset_target, pred);
                HandlerTable::SetRangeData(table, table_index, (*entry).context.index());
                table_index = table_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        table_byte_array
    }

    pub unsafe fn ToHandlerTable_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle<TrustedByteArray> {
        let mut effective_size: u32 = 0;
        for entry in rt::each(
            ZoneVector::<HandlerTableBuilder_Entry>::begin(&raw mut (*this).entries_),
            ZoneVector::<HandlerTableBuilder_Entry>::end(&raw mut (*this).entries_),
        ) {
            if !(*entry).dropped {
                effective_size = effective_size.wrapping_add(1);
            }
        }
        let table_byte_array = DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewTrustedByteArray_u32_AllocationType_dcfcd(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                HandlerTable::LengthForRange(effective_size),
                allocation_type::kTrusted,
            ),
        );
        rt::local!(table, HandlerTable);
        HandlerTable::ctor_Tagged_TrustedByteArray(table, table_byte_array.internal_op_deref_const_6bcd5());
        let mut table_index: u32 = 0;
        let mut i: usize = 0;
        while i < ZoneVector::<HandlerTableBuilder_Entry>::size(&raw const (*this).entries_) {
            'next: {
                let entry = ZoneVector::<HandlerTableBuilder_Entry>::op_index(&raw mut (*this).entries_, i);
                if (*entry).dropped {
                    break 'next;
                }
                let pred = (*entry).catch_prediction_;
                HandlerTable::SetRangeStart(table, table_index, (*entry).offset_start);
                HandlerTable::SetRangeEnd(table, table_index, (*entry).offset_end);
                HandlerTable::SetRangeHandler(table, table_index, (*entry).offset_target, pred);
                HandlerTable::SetRangeData(table, table_index, (*entry).context.index());
                table_index = table_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        table_byte_array
    }

    /// Creates a new handler table entry and returns a {hander_id} identifying the
    /// entry, so that it can be referenced by below setter functions.
    pub unsafe fn NewHandlerEntry(this: *mut Self) -> i32 {
        let handler_id = ZoneVector::<HandlerTableBuilder_Entry>::size(&raw const (*this).entries_) as i32;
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
        ZoneVector::<HandlerTableBuilder_Entry>::internal_push_back_T_8c5cf(
            &raw mut (*this).entries_,
            &raw const entry,
        );
        handler_id
    }

    /// Setter functions that modify certain values within the handler table entry
    /// being referenced by the given {handler_id}. All values will be encoded by
    /// the resulting {HandlerTable} class when copied into the heap.
    pub unsafe fn SetTryRegionStart(this: *mut Self, handler_id: i32, offset: usize) {
        (*ZoneVector::<HandlerTableBuilder_Entry>::op_index(&raw mut (*this).entries_, handler_id as usize))
            .offset_start = offset as i32;
    }

    pub unsafe fn SetTryRegionEnd(this: *mut Self, handler_id: i32, offset: usize) {
        (*ZoneVector::<HandlerTableBuilder_Entry>::op_index(&raw mut (*this).entries_, handler_id as usize))
            .offset_end = offset as i32;
    }

    pub unsafe fn SetHandlerTarget(this: *mut Self, handler_id: i32, offset: usize) {
        (*ZoneVector::<HandlerTableBuilder_Entry>::op_index(&raw mut (*this).entries_, handler_id as usize))
            .offset_target = offset as i32;
    }

    pub unsafe fn SetPrediction(this: *mut Self, handler_id: i32, prediction: HandlerTable_CatchPrediction) {
        (*ZoneVector::<HandlerTableBuilder_Entry>::op_index(&raw mut (*this).entries_, handler_id as usize))
            .catch_prediction_ = prediction;
    }

    pub unsafe fn SetContextRegister(this: *mut Self, handler_id: i32, reg: Register) {
        (*ZoneVector::<HandlerTableBuilder_Entry>::op_index(&raw mut (*this).entries_, handler_id as usize)).context =
            reg;
    }

    pub unsafe fn DropHandlerEntry(this: *mut Self, handler_id: i32) {
        (*ZoneVector::<HandlerTableBuilder_Entry>::op_index(&raw mut (*this).entries_, handler_id as usize)).dropped =
            true;
    }
}

/// A helper class for constructing exception handler tables for the interpreter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerTableBuilder {
    pub entries_: ZoneVector<HandlerTableBuilder_Entry>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerTableBuilder_Entry {
    /// Bytecode offset starting try-region.
    pub offset_start: i32,
    /// Bytecode offset ending try-region.
    pub offset_end: i32,
    /// Bytecode offset of handler target.
    pub offset_target: i32,
    /// Register holding context for handler.
    /// Optimistic prediction for handler.
    pub context: Register,
    pub catch_prediction_: HandlerTable_CatchPrediction,
    pub dropped: bool,
}
