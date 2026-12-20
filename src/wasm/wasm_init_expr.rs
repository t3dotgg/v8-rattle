// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-init-expr.h

use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::SIMD128_SIZE;
use crate::src::wasm::value_type::{HeapType, ModuleTypeIndex, ValueKind, ValueType};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// Representation of an constant expression. Unlike {ConstantExpression}, this
/// does not use {WireBytesRef}, i.e., it does not depend on a wasm module's
/// bytecode representation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInitExpr {
    pub immediate: WasmInitExprImmediate,
    pub kind: WasmInitExprOperator,
    pub operands: *const ZoneVector<WasmInitExpr>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmInitExprOperator {
    GlobalGet,
    I32Const,
    I64Const,
    F32Const,
    F64Const,
    S128Const,
    I32Add,
    I32Sub,
    I32Mul,
    I64Add,
    I64Sub,
    I64Mul,
    RefNullConst,
    RefFuncConst,
    StructNew,
    StructNewDefault,
    StructNewDesc,
    StructNewDefaultDesc,
    ArrayNew,
    ArrayNewDefault,
    ArrayNewFixed,
    RefI31,
    StringConst,
    AnyConvertExtern,
    ExternConvertAny,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct WasmInitExprImmediate {
    pub s128_const: array<u8, 16>,
}

impl WasmInitExprImmediate {
    #[inline(always)]
    pub unsafe fn i32_const(&self) -> *mut i32 { &raw const self.s128_const as *mut i32 }

    #[inline(always)]
    pub unsafe fn i64_const(&self) -> *mut isize { &raw const self.s128_const as *mut isize }

    #[inline(always)]
    pub unsafe fn f32_const(&self) -> *mut f32 { &raw const self.s128_const as *mut f32 }

    #[inline(always)]
    pub unsafe fn f64_const(&self) -> *mut f64 { &raw const self.s128_const as *mut f64 }

    #[inline(always)]
    pub unsafe fn index(&self) -> *mut u32 { &raw const self.s128_const as *mut u32 }

    /// Read with {heap_type()}.
    #[inline(always)]
    pub unsafe fn heap_type(&self) -> *mut u32 { &raw const self.s128_const as *mut u32 }
}

impl WasmInitExpr {
    #[inline]
    pub unsafe fn new(v: i32) -> Self {
        let mut this = Self {
            immediate: rt::room!(WasmInitExprImmediate),
            kind: WasmInitExprOperator::I32Const,
            operands: std::ptr::null::<ZoneVector<Self>>(),
        };
        *this.immediate.i32_const() = v;
        this
    }

    #[inline]
    pub unsafe fn from_isize(v: isize) -> Self {
        let mut this = Self {
            immediate: rt::room!(WasmInitExprImmediate),
            kind: WasmInitExprOperator::I64Const,
            operands: std::ptr::null::<ZoneVector<Self>>(),
        };
        *this.immediate.i64_const() = v;
        this
    }

    #[inline]
    pub unsafe fn from_f32(v: f32) -> Self {
        let mut this = Self {
            immediate: rt::room!(WasmInitExprImmediate),
            kind: WasmInitExprOperator::F32Const,
            operands: std::ptr::null::<ZoneVector<Self>>(),
        };
        *this.immediate.f32_const() = v;
        this
    }

    #[inline]
    pub unsafe fn from_f64(v: f64) -> Self {
        let mut this = Self {
            immediate: rt::room!(WasmInitExprImmediate),
            kind: WasmInitExprOperator::F64Const,
            operands: std::ptr::null::<ZoneVector<Self>>(),
        };
        *this.immediate.f64_const() = v;
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, v: *mut u8) {
        (*this).kind = WasmInitExprOperator::S128Const;
        (*this).operands = std::ptr::null::<ZoneVector<Self>>();
        rt::memcpy_inline(
            array::<u8, 16>::data(&raw mut (*this).immediate.s128_const) as *mut rt::c_void,
            v as *const rt::c_void,
            SIMD128_SIZE as usize,
        );
    }

    #[inline]
    pub unsafe fn heap_type(this: *const Self) -> HeapType { HeapType::from_bits(*(*this).immediate.heap_type()) }

    #[inline]
    pub unsafe fn binop(zone: *mut Zone, op: WasmInitExprOperator, lhs: Self, rhs: Self) -> Self {
        Self::with_zone(
            zone,
            op,
            initializer_list::<Self> { __begin: &[lhs, rhs] as *const [Self; 2] as *const Self, __size: 2 },
        )
    }

    #[inline]
    pub unsafe fn global_get(index: u32) -> Self {
        let mut expr = Self::from_wasm_init_expr_operator(WasmInitExprOperator::GlobalGet);
        *expr.immediate.index() = index;
        expr
    }

    #[inline]
    pub unsafe fn ref_func_const(index: u32) -> Self {
        let mut expr = Self::from_wasm_init_expr_operator(WasmInitExprOperator::RefFuncConst);
        *expr.immediate.index() = index;
        expr
    }

    #[inline]
    pub unsafe fn ref_null_const(heap_type: HeapType) -> Self {
        let mut expr = Self::from_wasm_init_expr_operator(WasmInitExprOperator::RefNullConst);
        *expr.immediate.heap_type() = heap_type.base.raw_bit_field();
        expr
    }

    #[inline]
    pub unsafe fn struct_new(index: ModuleTypeIndex, elements: *mut ZoneVector<Self>) -> Self {
        let mut expr = Self::with_kind(WasmInitExprOperator::StructNew, elements);
        *expr.immediate.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn struct_new_desc(index: ModuleTypeIndex, elements: *mut ZoneVector<Self>) -> Self {
        let mut expr = Self::with_kind(WasmInitExprOperator::StructNewDesc, elements);
        *expr.immediate.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn struct_new_default(index: ModuleTypeIndex) -> Self {
        let mut expr = Self::from_wasm_init_expr_operator(WasmInitExprOperator::StructNewDefault);
        *expr.immediate.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn struct_new_default_desc(zone: *mut Zone, index: ModuleTypeIndex, descriptor: Self) -> Self {
        let mut expr = Self::with_zone(
            zone,
            WasmInitExprOperator::StructNewDefaultDesc,
            initializer_list::<Self> { __begin: &[descriptor] as *const [Self; 1] as *const Self, __size: 1 },
        );
        *expr.immediate.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn array_new(zone: *mut Zone, index: ModuleTypeIndex, initial: Self, length: Self) -> Self {
        let mut expr = Self::with_zone(
            zone,
            WasmInitExprOperator::ArrayNew,
            initializer_list::<Self> { __begin: &[initial, length] as *const [Self; 2] as *const Self, __size: 2 },
        );
        *expr.immediate.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn array_new_default(zone: *mut Zone, index: ModuleTypeIndex, length: Self) -> Self {
        let mut expr = Self::with_zone(
            zone,
            WasmInitExprOperator::ArrayNewDefault,
            initializer_list::<Self> { __begin: &[length] as *const [Self; 1] as *const Self, __size: 1 },
        );
        *expr.immediate.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn array_new_fixed(index: ModuleTypeIndex, elements: *mut ZoneVector<Self>) -> Self {
        let mut expr = Self::with_kind(WasmInitExprOperator::ArrayNewFixed, elements);
        *expr.immediate.index() = index.base.index;
        expr
    }

    #[inline]
    pub unsafe fn ref_i31(zone: *mut Zone, value: Self) -> Self {
        let expr = Self::with_zone(
            zone,
            WasmInitExprOperator::RefI31,
            initializer_list::<Self> { __begin: &[value] as *const [Self; 1] as *const Self, __size: 1 },
        );
        expr
    }

    #[inline]
    pub unsafe fn any_convert_extern(zone: *mut Zone, arg: Self) -> Self {
        Self::with_zone(
            zone,
            WasmInitExprOperator::AnyConvertExtern,
            initializer_list::<Self> { __begin: &[arg] as *const [Self; 1] as *const Self, __size: 1 },
        )
    }

    #[inline]
    pub unsafe fn extern_convert_any(zone: *mut Zone, arg: Self) -> Self {
        Self::with_zone(
            zone,
            WasmInitExprOperator::ExternConvertAny,
            initializer_list::<Self> { __begin: &[arg] as *const [Self; 1] as *const Self, __size: 1 },
        )
    }

    #[inline]
    pub unsafe fn immediate(this: *const Self) -> WasmInitExprImmediate { (*this).immediate }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> WasmInitExprOperator { (*this).kind }

    #[inline]
    pub unsafe fn operands(this: *const Self) -> *const ZoneVector<Self> { (*this).operands }

    #[inline]
    pub unsafe fn default_value(type_: ValueType) -> Self {
        // No initializer, emit a default value.
        match type_.base.kind() {
            ValueKind::I8 | ValueKind::I16 | ValueKind::I32 => Self::new(0),
            ValueKind::I64 => Self::from_isize(0),
            ValueKind::F16 | ValueKind::F32 => Self::from_f32(0.0),
            ValueKind::F64 => Self::from_f64(0.0),
            ValueKind::RefNull => Self::ref_null_const(type_.heap_type()),
            ValueKind::S128 => {
                let mut value: [u8; SIMD128_SIZE as usize] = [0; SIMD128_SIZE as usize];
                {
                    rt::local!(v = Self::construct(&raw mut value as *mut u8));
                    *v
                }
            }
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom | ValueKind::Ref => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn with_kind(kind: WasmInitExprOperator, operands: *const ZoneVector<Self>) -> Self {
        Self { immediate: rt::room!(WasmInitExprImmediate), kind, operands }
    }

    #[inline]
    pub unsafe fn from_wasm_init_expr_operator(kind: WasmInitExprOperator) -> Self {
        Self { immediate: rt::room!(WasmInitExprImmediate), kind, operands: std::ptr::null::<ZoneVector<Self>>() }
    }

    #[inline]
    pub unsafe fn with_zone(zone: *mut Zone, kind: WasmInitExprOperator, operands: initializer_list<Self>) -> Self {
        Self {
            immediate: rt::room!(WasmInitExprImmediate),
            kind,
            operands: Zone::make::<ZoneVector<Self>>(zone, ZoneVector::<Self>::with_list(operands, zone)),
        }
    }
}
