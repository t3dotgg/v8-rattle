// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-init-expr.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kSimd128Size;
use crate::src::copies::lib::array::array_u8_16;
use crate::src::copies::lib::initializer_list::initializer_list_WasmInitExpr;
use crate::src::wasm::value_type::{
    HeapType, ModuleTypeIndex, ValueType, kBottom, kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef, kRefNull, kS128,
    kTop, kVoid,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_WasmInitExpr;

// Representation of an constant expression. Unlike {ConstantExpression}, this
// does not use {WireBytesRef}, i.e., it does not depend on a wasm module's
// bytecode representation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInitExpr {
    pub immediate_: WasmInitExpr_Immediate,
    pub kind_: WasmInitExpr_Operator,
    pub operands_: *const ZoneVector_WasmInitExpr,
}

pub type WasmInitExpr_Operator = u32;
impl WasmInitExpr {
    pub const kGlobalGet: WasmInitExpr_Operator = 0;
    pub const kI32Const: WasmInitExpr_Operator = 1;
    pub const kI64Const: WasmInitExpr_Operator = 2;
    pub const kF32Const: WasmInitExpr_Operator = 3;
    pub const kF64Const: WasmInitExpr_Operator = 4;
    pub const kS128Const: WasmInitExpr_Operator = 5;
    pub const kI32Add: WasmInitExpr_Operator = 6;
    pub const kI32Sub: WasmInitExpr_Operator = 7;
    pub const kI32Mul: WasmInitExpr_Operator = 8;
    pub const kI64Add: WasmInitExpr_Operator = 9;
    pub const kI64Sub: WasmInitExpr_Operator = 10;
    pub const kI64Mul: WasmInitExpr_Operator = 11;
    pub const kRefNullConst: WasmInitExpr_Operator = 12;
    pub const kRefFuncConst: WasmInitExpr_Operator = 13;
    pub const kStructNew: WasmInitExpr_Operator = 14;
    pub const kStructNewDefault: WasmInitExpr_Operator = 15;
    pub const kStructNewDesc: WasmInitExpr_Operator = 16;
    pub const kStructNewDefaultDesc: WasmInitExpr_Operator = 17;
    pub const kArrayNew: WasmInitExpr_Operator = 18;
    pub const kArrayNewDefault: WasmInitExpr_Operator = 19;
    pub const kArrayNewFixed: WasmInitExpr_Operator = 20;
    pub const kRefI31: WasmInitExpr_Operator = 21;
    pub const kStringConst: WasmInitExpr_Operator = 22;
    pub const kAnyConvertExtern: WasmInitExpr_Operator = 23;
    pub const kExternConvertAny: WasmInitExpr_Operator = 24;
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct WasmInitExpr_Immediate {
    pub s128_const: array_u8_16,
}

impl WasmInitExpr_Immediate {
    #[inline(always)]
    pub unsafe fn i32_const(&self) -> *mut i32 { &raw const *self as *mut i32 }

    #[inline(always)]
    pub unsafe fn i64_const(&self) -> *mut isize { &raw const *self as *mut isize }

    #[inline(always)]
    pub unsafe fn f32_const(&self) -> *mut f32 { &raw const *self as *mut f32 }

    #[inline(always)]
    pub unsafe fn f64_const(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn index(&self) -> *mut u32 { &raw const *self as *mut u32 }

    #[inline(always)]
    pub unsafe fn heap_type_(&self) -> *mut u32 { &raw const *self as *mut u32 }
}

impl WasmInitExpr {
    #[inline]
    pub unsafe fn new_i32(v: i32) -> Self {
        let mut this = Self {
            immediate_: rt::room!(WasmInitExpr_Immediate),
            kind_: Self::kI32Const,
            operands_: std::ptr::null::<ZoneVector_WasmInitExpr>(),
        };
        *this.immediate_.i32_const() = v;
        this
    }

    #[inline]
    pub unsafe fn new_isize(v: isize) -> Self {
        let mut this = Self {
            immediate_: rt::room!(WasmInitExpr_Immediate),
            kind_: Self::kI64Const,
            operands_: std::ptr::null::<ZoneVector_WasmInitExpr>(),
        };
        *this.immediate_.i64_const() = v;
        this
    }

    #[inline]
    pub unsafe fn new(v: f32) -> Self {
        let mut this = Self {
            immediate_: rt::room!(WasmInitExpr_Immediate),
            kind_: Self::kF32Const,
            operands_: std::ptr::null::<ZoneVector_WasmInitExpr>(),
        };
        *this.immediate_.f32_const() = v;
        this
    }

    #[inline]
    pub unsafe fn new_f64(v: f64) -> Self {
        let mut this = Self {
            immediate_: rt::room!(WasmInitExpr_Immediate),
            kind_: Self::kF64Const,
            operands_: std::ptr::null::<ZoneVector_WasmInitExpr>(),
        };
        *this.immediate_.f64_const() = v;
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, v: *mut u8) {
        (*this).kind_ = Self::kS128Const;
        (*this).operands_ = std::ptr::null::<ZoneVector_WasmInitExpr>();
        rt::memcpy_inline(
            array_u8_16::data(&raw mut (*this).immediate_.s128_const) as *mut rt::c_void,
            v as *const rt::c_void,
            kSimd128Size as usize,
        );
    }

    #[inline]
    pub unsafe fn heap_type(this: *const Self) -> HeapType { HeapType::FromBits(*(*this).immediate_.heap_type_()) }

    #[inline]
    pub unsafe fn Binop(zone: *mut Zone, op: WasmInitExpr_Operator, lhs: Self, rhs: Self) -> Self {
        Self::new_Zone_ptr(
            zone,
            op,
            initializer_list_WasmInitExpr { __begin_: &[lhs, rhs] as *const [Self; 2] as *const Self, __size_: 2 },
        )
    }

    #[inline]
    pub unsafe fn GlobalGet(index: u32) -> Self {
        let mut expr = Self::new_Operator(Self::kGlobalGet);
        *expr.immediate_.index() = index;
        expr
    }

    #[inline]
    pub unsafe fn RefFuncConst(index: u32) -> Self {
        let mut expr = Self::new_Operator(Self::kRefFuncConst);
        *expr.immediate_.index() = index;
        expr
    }

    #[inline]
    pub unsafe fn RefNullConst(heap_type: HeapType) -> Self {
        let mut expr = Self::new_Operator(Self::kRefNullConst);
        *expr.immediate_.heap_type_() = heap_type.base.raw_bit_field();
        expr
    }

    #[inline]
    pub unsafe fn StructNew(index: ModuleTypeIndex, elements: *mut ZoneVector_WasmInitExpr) -> Self {
        let mut expr = Self::new_Operator_ZoneVector_WasmInitExpr_ptr(Self::kStructNew, elements);
        *expr.immediate_.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn StructNewDesc(index: ModuleTypeIndex, elements: *mut ZoneVector_WasmInitExpr) -> Self {
        let mut expr = Self::new_Operator_ZoneVector_WasmInitExpr_ptr(Self::kStructNewDesc, elements);
        *expr.immediate_.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn StructNewDefault(index: ModuleTypeIndex) -> Self {
        let mut expr = Self::new_Operator(Self::kStructNewDefault);
        *expr.immediate_.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn StructNewDefaultDesc(zone: *mut Zone, index: ModuleTypeIndex, descriptor: Self) -> Self {
        let mut expr = Self::new_Zone_ptr(
            zone,
            Self::kStructNewDefaultDesc,
            initializer_list_WasmInitExpr { __begin_: &[descriptor] as *const [Self; 1] as *const Self, __size_: 1 },
        );
        *expr.immediate_.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn ArrayNew(zone: *mut Zone, index: ModuleTypeIndex, initial: Self, length: Self) -> Self {
        let mut expr = Self::new_Zone_ptr(
            zone,
            Self::kArrayNew,
            initializer_list_WasmInitExpr {
                __begin_: &[initial, length] as *const [Self; 2] as *const Self,
                __size_: 2,
            },
        );
        *expr.immediate_.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn ArrayNewDefault(zone: *mut Zone, index: ModuleTypeIndex, length: Self) -> Self {
        let mut expr = Self::new_Zone_ptr(
            zone,
            Self::kArrayNewDefault,
            initializer_list_WasmInitExpr { __begin_: &[length] as *const [Self; 1] as *const Self, __size_: 1 },
        );
        *expr.immediate_.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn ArrayNewFixed(index: ModuleTypeIndex, elements: *mut ZoneVector_WasmInitExpr) -> Self {
        let mut expr = Self::new_Operator_ZoneVector_WasmInitExpr_ptr(Self::kArrayNewFixed, elements);
        *expr.immediate_.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn RefI31(zone: *mut Zone, value: Self) -> Self {
        let expr = Self::new_Zone_ptr(
            zone,
            Self::kRefI31,
            initializer_list_WasmInitExpr { __begin_: &[value] as *const [Self; 1] as *const Self, __size_: 1 },
        );
        expr
    }

    #[inline]
    pub unsafe fn AnyConvertExtern(zone: *mut Zone, arg: Self) -> Self {
        Self::new_Zone_ptr(
            zone,
            Self::kAnyConvertExtern,
            initializer_list_WasmInitExpr { __begin_: &[arg] as *const [Self; 1] as *const Self, __size_: 1 },
        )
    }

    #[inline]
    pub unsafe fn ExternConvertAny(zone: *mut Zone, arg: Self) -> Self {
        Self::new_Zone_ptr(
            zone,
            Self::kExternConvertAny,
            initializer_list_WasmInitExpr { __begin_: &[arg] as *const [Self; 1] as *const Self, __size_: 1 },
        )
    }

    #[inline]
    pub unsafe fn immediate(this: *const Self) -> WasmInitExpr_Immediate { (*this).immediate_ }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> WasmInitExpr_Operator { (*this).kind_ }

    #[inline]
    pub unsafe fn operands(this: *const Self) -> *const ZoneVector_WasmInitExpr { (*this).operands_ }

    #[inline]
    pub unsafe fn DefaultValue(type_: ValueType) -> Self {
        // No initializer, emit a default value.
        match type_.base.kind() {
            kI8 | kI16 | kI32 => return Self::new_i32(0),
            kI64 => return Self::new_isize(0),
            kF16 | kF32 => return Self::new(0.0),
            kF64 => return Self::new_f64(0.0),
            kRefNull => return Self::RefNullConst(type_.heap_type()),
            kS128 => {
                let mut value: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
                return {
                    rt::large!(v_1, Self);
                    Self::ctor(v_1, &raw mut value as *mut u8);
                    *v_1
                };
            }
            kVoid | kTop | kBottom | kRef => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn new_Operator_ZoneVector_WasmInitExpr_ptr(
        kind: WasmInitExpr_Operator,
        operands: *const ZoneVector_WasmInitExpr,
    ) -> Self {
        Self { immediate_: rt::room!(WasmInitExpr_Immediate), kind_: kind, operands_: operands }
    }

    #[inline]
    pub unsafe fn new_Operator(kind: WasmInitExpr_Operator) -> Self {
        Self {
            immediate_: rt::room!(WasmInitExpr_Immediate),
            kind_: kind,
            operands_: std::ptr::null::<ZoneVector_WasmInitExpr>(),
        }
    }

    #[inline]
    pub unsafe fn new_Zone_ptr(
        mut zone: *mut Zone,
        kind: WasmInitExpr_Operator,
        mut operands: initializer_list_WasmInitExpr,
    ) -> Self {
        Self {
            immediate_: rt::room!(WasmInitExpr_Immediate),
            kind_: kind,
            operands_: Zone::New_7a38(zone, &raw mut operands, &raw mut zone),
        }
    }
}
