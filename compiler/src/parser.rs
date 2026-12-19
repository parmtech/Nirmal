// SPDX-License-Identifier: Apache-2.0
//! Parser for the single-file Nirmal prototype.
use crate::{lex, Kind, Token};
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Ty {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    // Pointer-width integers. The only current target is x86-64, so these
    // lower to i64; they stay distinct types (no implicit conversion).
    Isize,
    Usize,
    F32,
    F64,
    Char,
    /// &T / &ਬਦਲ T (v0.4). The u8 indexes the scalar inner type in
    /// Ty::SCALARS; references to text/unit/references are not in the
    /// first subset. A reference is a native pointer: no allocation,
    /// no runtime borrow bookkeeping (checking is fully static).
    Shared(u8),
    Exclusive(u8),
    /// *T / *ਬਦਲ T raw pointers (v0.4; v0.12-36 widens the
    /// inner type). Copyable, may be null (ਖਾਲੀਪਤਾ), prove
    /// nothing about liveness/alignment/bounds. Dereference,
    /// arithmetic and conversion to a reference are allowed
    /// only inside ਅਸੁਰੱਖਿਅਤ { } (unsafe) blocks; taking the
    /// address of a ਲਿਖਤ/plain-ਬਣਤਰ local is unsafe-only too
    /// (scalar address-of stays safe). Lowering is a plain
    /// native pointer, same as references: zero bookkeeping.
    /// The u16 packs the inner type: 0..14 indexes
    /// Ty::SCALARS, 14 is ਲਿਖਤ, 100+i is ਬਣਤਰ struct index i.
    /// Enum/reference/unit/function-pointer/DMA inners have
    /// no code and stay rejected; a droppable (ਸਫਾਈ) or
    /// ਸੀਬਣਤਰ struct inner is rejected by the checker, which
    /// is the first stage that knows those declarations.
    RawShared(u16),
    RawExclusive(u16),
    /// ਬਣਤਰ (struct) type; u8 indexes Module.structs in declaration
    /// order. Fields are scalars in the first subset, so the value
    /// is copyable, passed by value, and lowers to a native LLVM
    /// struct type: no allocation, no boxing, cache-dense layout.
    Struct(u8),
    /// ਚੋਣ (enum/tagged union) type; u8 indexes Module.enums.
    /// Scalar payloads only in the first subset; lowers to a native
    /// LLVM tagged struct { i8, iN } (N = widest payload, rounded
    /// to 8/16/32/64): no allocation, no boxing, tag dispatch is a
    /// plain switch. Copyable, passed/returned by value.
    Enum(u8),
    /// ਕੰਮਪਤਾ(params) -> result function pointer (v0.5-16). The
    /// scalar signature is packed into the u32 (count, up to 4
    /// scalar params, scalar-or-unit result), so no registry is
    /// needed and incompatible signatures are distinct types.
    /// Lowering is a plain native code pointer: indirect call, no
    /// allocation, no dispatch table. Never null in safe code.
    FnPtr(u32),
    /// ਬੰਦਕੰਮ<captures>(params) -> result closure value
    /// (v0.12-39 slice 1, v0.12-42 slice 2, spelling
    /// PROPOSED). One or two explicit captures, each
    /// ਪੂਰਨ੩੨ or ਲਿਖਤ in any combination/order, copied by
    /// value at construction (ਲਿਖਤ copies the {ptr, i32}
    /// view, not the bytes); captures + scalar call params
    /// <= 6 (so up to 5 params with one capture, 4 with
    /// two), scalar/unit result. Packed like FnPtr with
    /// the captures first (capture nibble 2 = ਪੂਰਨ੩੨ scalar
    /// index, 14 = ਲਿਖਤ); bit 31 marks the two-capture
    /// form so it never aliases a one-capture type with
    /// the same worker signature. Lowering is the pair
    /// {worker code pointer, capture} or the triple
    /// {worker code pointer, capture, capture}: no
    /// allocation, no dispatch table. The value may live
    /// only in locals/parameters and be called indirectly;
    /// returning, storing in an aggregate/storage or
    /// crossing an extern/C boundary is rejected (no
    /// escape).
    Closure(u32),
    /// ਡੀਐਮਏ<T> (v0.6-19): buffer ownership transferred to a device.
    /// Move-only token over the same native pointer; while it lives
    /// the CPU cannot safely reuse the buffer — only
    /// ਡੀਐਮਏਮੁਕੰਮਲ (completion synchronization) returns &ਬਦਲ T.
    /// No runtime bookkeeping: checking is fully static.
    Dma(u8),
    Bool,
    Text,
    Unit,
}

impl Ty {
    /// (signed, width in bits) for integer types.
    pub fn int_info(self) -> Option<(bool, u32)> {
        Some(match self {
            Ty::I8 => (true, 8),
            Ty::I16 => (true, 16),
            Ty::I32 => (true, 32),
            Ty::I64 | Ty::Isize => (true, 64),
            Ty::U8 => (false, 8),
            Ty::U16 => (false, 16),
            Ty::U32 => (false, 32),
            Ty::U64 | Ty::Usize => (false, 64),
            Ty::F32
            | Ty::F64
            | Ty::Char
            | Ty::Bool
            | Ty::Text
            | Ty::Unit
            | Ty::Shared(_)
            | Ty::Exclusive(_)
            | Ty::RawShared(_)
            | Ty::RawExclusive(_)
            | Ty::Struct(_)
            | Ty::Enum(_)
            | Ty::FnPtr(_)
            | Ty::Closure(_)
            | Ty::Dma(_) => return None,
        })
    }
    pub fn is_int(self) -> bool {
        self.int_info().is_some()
    }
    pub fn is_float(self) -> bool {
        matches!(self, Ty::F32 | Ty::F64)
    }
    /// Types that support + - * / % and ordering comparisons.
    pub fn is_numeric(self) -> bool {
        self.is_int() || self.is_float()
    }
    /// Inclusive literal range for integer types.
    pub fn int_range(self) -> Option<(i128, i128)> {
        let (signed, width) = self.int_info()?;
        Some(if signed {
            (-(1i128 << (width - 1)), (1i128 << (width - 1)) - 1)
        } else {
            (0, (1i128 << width) - 1)
        })
    }
    const SCALARS: [Ty; 14] = [
        Ty::I8,
        Ty::I16,
        Ty::I32,
        Ty::I64,
        Ty::U8,
        Ty::U16,
        Ty::U32,
        Ty::U64,
        Ty::Isize,
        Ty::Usize,
        Ty::F32,
        Ty::F64,
        Ty::Char,
        Ty::Bool,
    ];
    pub fn shared(inner: Ty) -> Option<Ty> {
        Self::SCALARS
            .iter()
            .position(|t| *t == inner)
            .map(|i| Ty::Shared(i as u8))
    }
    pub fn exclusive(inner: Ty) -> Option<Ty> {
        Self::SCALARS
            .iter()
            .position(|t| *t == inner)
            .map(|i| Ty::Exclusive(i as u8))
    }
    /// Packed raw-pointer inner code (v0.12-36): scalar index,
    /// 14 for ਲਿਖਤ, 100+i for ਬਣਤਰ index i; anything else
    /// (ਚੋਣ, reference, ਖਾਲੀ, ਕੰਮਪਤਾ, ਡੀਐਮਏ, raw pointer)
    /// has no code and is rejected, never guessed.
    fn raw_code(inner: Ty) -> Option<u16> {
        match inner {
            Ty::Text => Some(14),
            Ty::Struct(i) => Some(100 + i as u16),
            _ => Self::SCALARS
                .iter()
                .position(|t| *t == inner)
                .map(|i| i as u16),
        }
    }
    pub fn raw_shared(inner: Ty) -> Option<Ty> {
        Self::raw_code(inner).map(Ty::RawShared)
    }
    pub fn raw_exclusive(inner: Ty) -> Option<Ty> {
        Self::raw_code(inner).map(Ty::RawExclusive)
    }
    pub fn dma(inner: Ty) -> Option<Ty> {
        Self::SCALARS
            .iter()
            .position(|t| *t == inner)
            .map(|i| Ty::Dma(i as u8))
    }
    pub fn dma_inner(self) -> Option<Ty> {
        match self {
            Ty::Dma(i) => Self::SCALARS.get(i as usize).copied(),
            _ => None,
        }
    }
    pub fn is_dma(self) -> bool {
        matches!(self, Ty::Dma(_))
    }
    pub fn ref_inner(self) -> Option<Ty> {
        match self {
            Ty::Shared(i) | Ty::Exclusive(i) => Self::SCALARS.get(i as usize).copied(),
            _ => None,
        }
    }
    pub fn raw_inner(self) -> Option<Ty> {
        match self {
            Ty::RawShared(i) | Ty::RawExclusive(i) => match i {
                14 => Some(Ty::Text),
                100..=355 => Some(Ty::Struct((i - 100) as u8)),
                _ => Self::SCALARS.get(i as usize).copied(),
            },
            _ => None,
        }
    }
    /// Inner type of any pointer-like type (reference or raw pointer).
    pub fn ptr_inner(self) -> Option<Ty> {
        self.ref_inner().or_else(|| self.raw_inner())
    }
    pub fn is_ref(self) -> bool {
        matches!(self, Ty::Shared(_) | Ty::Exclusive(_))
    }
    pub fn is_raw(self) -> bool {
        matches!(self, Ty::RawShared(_) | Ty::RawExclusive(_))
    }
    pub fn is_exclusive_ref(self) -> bool {
        matches!(self, Ty::Exclusive(_))
    }
    pub fn is_exclusive_ptr(self) -> bool {
        matches!(self, Ty::Exclusive(_) | Ty::RawExclusive(_))
    }
    /// Pack a scalar function signature (<=6 params, the u32
    /// packing limit: 3-bit count + 4 bits per scalar + 4-bit result)
    /// into FnPtr.
    pub fn fn_ptr(params: &[Ty], result: Ty) -> Option<Ty> {
        if params.len() > 6 {
            return None;
        }
        let mut code = params.len() as u32;
        for (i, param) in params.iter().enumerate() {
            let idx = Self::SCALARS.iter().position(|t| t == param)? as u32;
            code |= idx << (3 + 4 * i);
        }
        let result_idx = if result == Ty::Unit {
            15
        } else {
            Self::SCALARS.iter().position(|t| *t == result)? as u32
        };
        code |= result_idx << (3 + 4 * params.len());
        Some(Ty::FnPtr(code))
    }
    /// (params, result) of a FnPtr type. A packed code that
    /// `fn_ptr` could never produce (count > 6, a param/result
    /// nibble naming no scalar, or bits above the result nibble)
    /// is not a signature: `None`, never a panic. The AST is a
    /// public value other stages construct, so a crafted code
    /// must fail as data, not crash the compiler.
    pub fn fn_sig(self) -> Option<(Vec<Ty>, Ty)> {
        let Ty::FnPtr(code) = self else { return None };
        let count = (code & 0b111) as usize;
        if count > 6 || code >> (7 + 4 * count) != 0 {
            return None;
        }
        let mut params = Vec::with_capacity(count);
        for i in 0..count {
            let idx = ((code >> (3 + 4 * i)) & 0xf) as usize;
            params.push(*Self::SCALARS.get(idx)?);
        }
        let result_idx = ((code >> (3 + 4 * count)) & 0xf) as usize;
        let result = if result_idx == 15 {
            Ty::Unit
        } else {
            *Self::SCALARS.get(result_idx)?
        };
        Some((params, result))
    }
    /// Pack a closure signature (v0.12-39, two captures
    /// v0.12-42): one or two ਪੂਰਨ੩੨/ਲਿਖਤ captures first,
    /// then scalar call params (captures + params <= 6,
    /// the FnPtr packing limit) and a scalar/unit result.
    /// Bit 31 is the two-capture marker: without it
    /// ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() and ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨)
    /// would pack identically although their call arity
    /// and representation differ.
    pub fn closure(captures: &[Ty], params: &[Ty], result: Ty) -> Option<Ty> {
        if captures.is_empty() || captures.len() > 2 || captures.len() + params.len() > 6 {
            return None;
        }
        let count = captures.len() + params.len();
        let mut code = count as u32;
        if captures.len() == 2 {
            code |= 1 << 31;
        }
        for (i, capture) in captures.iter().enumerate() {
            let capture_idx = match capture {
                Ty::I32 => 2,
                Ty::Text => 14,
                _ => return None,
            };
            code |= capture_idx << (3 + 4 * i);
        }
        for (i, param) in params.iter().enumerate() {
            let idx = Self::SCALARS.iter().position(|t| t == param)? as u32;
            code |= idx << (3 + 4 * (captures.len() + i));
        }
        let result_idx = if result == Ty::Unit {
            15
        } else {
            Self::SCALARS.iter().position(|t| *t == result)? as u32
        };
        code |= result_idx << (3 + 4 * count);
        Some(Ty::Closure(code))
    }
    /// (captures, call params, result) of a Closure type;
    /// a packed code `closure` could never produce (no
    /// captures, two-capture marker with count < 2, a
    /// capture nibble that is not ਪੂਰਨ੩੨/ਲਿਖਤ, bits above
    /// the result nibble other than the marker) is `None`,
    /// never a panic (crafted AST fails as data).
    pub fn closure_sig(self) -> Option<(Vec<Ty>, Vec<Ty>, Ty)> {
        let Ty::Closure(code) = self else { return None };
        let count = (code & 0b111) as usize;
        let captures = if code >> 31 == 1 { 2 } else { 1 };
        if count < captures || count > 6 || (code & !(1 << 31)) >> (7 + 4 * count) != 0 {
            return None;
        }
        let mut capture_tys = Vec::with_capacity(captures);
        for i in 0..captures {
            capture_tys.push(match (code >> (3 + 4 * i)) & 0xf {
                2 => Ty::I32,
                14 => Ty::Text,
                _ => return None,
            });
        }
        let mut params = Vec::with_capacity(count - captures);
        for i in captures..count {
            let idx = ((code >> (3 + 4 * i)) & 0xf) as usize;
            params.push(*Self::SCALARS.get(idx)?);
        }
        let result_idx = ((code >> (3 + 4 * count)) & 0xf) as usize;
        let result = if result_idx == 15 {
            Ty::Unit
        } else {
            *Self::SCALARS.get(result_idx)?
        };
        Some((capture_tys, params, result))
    }
    pub fn is_closure(self) -> bool {
        matches!(self, Ty::Closure(_))
    }
    /// Whether this type value is one the parser can produce:
    /// every packed scalar index names a scalar and every FnPtr
    /// code is canonical. Struct/Enum indexes are module-relative,
    /// so any u8 is well-formed here; the checker bounds them
    /// against the module's declarations.
    pub fn is_valid(self) -> bool {
        match self {
            Ty::Shared(i) | Ty::Exclusive(i) | Ty::Dma(i) => {
                (i as usize) < Self::SCALARS.len()
            }
            // Raw codes: scalar, ਲਿਖਤ (14), ਬਣਤਰ (100..=355).
            Ty::RawShared(i) | Ty::RawExclusive(i) => {
                (i as usize) <= Self::SCALARS.len() || (100..=355).contains(&i)
            }
            Ty::FnPtr(_) => self.fn_sig().is_some(),
            Ty::Closure(_) => self.closure_sig().is_some(),
            _ => true,
        }
    }
    pub fn is_fn_ptr(self) -> bool {
        matches!(self, Ty::FnPtr(_))
    }
    pub fn spelling(self) -> String {
        // Diagnostics print types; an invalid packed value must
        // read as invalid, never panic and never pose as a type.
        if !self.is_valid() {
            return format!("ਅਵੈਧਕਿਸਮ({self:?})");
        }
        if let Ty::Struct(i) = self {
            return format!("ਬਣਤਰ#{i}");
        }
        if let Ty::Enum(i) = self {
            return format!("ਚੋਣ#{i}");
        }
        if let Some((params, result)) = self.fn_sig() {
            let params: Vec<String> = params.iter().map(|t| t.spelling()).collect();
            return format!("ਕੰਮਪਤਾ({}) -> {}", params.join(", "), result.spelling());
        }
        if let Some((captures, params, result)) = self.closure_sig() {
            let captures: Vec<String> = captures.iter().map(|t| t.spelling()).collect();
            let params: Vec<String> = params.iter().map(|t| t.spelling()).collect();
            return format!(
                "ਬੰਦਕੰਮ<{}>({}) -> {}",
                captures.join(", "),
                params.join(", "),
                result.spelling()
            );
        }
        if let Some(inner) = self.dma_inner() {
            return format!("ਡੀਐਮਏ<{}>", inner.spelling());
        }
        if let Some(inner) = self.ref_inner() {
            return if self.is_exclusive_ref() {
                format!("&ਬਦਲ {}", inner.spelling())
            } else {
                format!("&{}", inner.spelling())
            };
        }
        if let Some(inner) = self.raw_inner() {
            return if self.is_exclusive_ptr() {
                format!("*ਬਦਲ {}", inner.spelling())
            } else {
                format!("*{}", inner.spelling())
            };
        }
        match self {
            Ty::I8 => "ਪੂਰਨ੮",
            Ty::I16 => "ਪੂਰਨ੧੬",
            Ty::I32 => "ਪੂਰਨ੩੨",
            Ty::I64 => "ਪੂਰਨ੬੪",
            Ty::U8 => "ਕੁਦਰਤੀ੮",
            Ty::U16 => "ਕੁਦਰਤੀ੧੬",
            Ty::U32 => "ਕੁਦਰਤੀ੩੨",
            Ty::U64 => "ਕੁਦਰਤੀ੬੪",
            Ty::Isize => "ਪੂਰਨਆਕਾਰ",
            Ty::Usize => "ਕੁਦਰਤੀਆਕਾਰ",
            Ty::F32 => "ਦਸ਼ਮਲਵ੩੨",
            Ty::F64 => "ਦਸ਼ਮਲਵ੬੪",
            Ty::Char => "ਅੱਖਰ",
            Ty::Bool => "ਤਰਕ",
            Ty::Text => "ਲਿਖਤ",
            Ty::Unit => "ਖਾਲੀ",
            Ty::Shared(_)
            | Ty::Exclusive(_)
            | Ty::RawShared(_)
            | Ty::RawExclusive(_)
            | Ty::Struct(_)
            | Ty::Enum(_)
            | Ty::FnPtr(_)
            | Ty::Closure(_)
            // Valid packed types return above; this arm is only a
            // panic-free fallback if that ever stops being true.
            | Ty::Dma(_) => "ਅਵੈਧਕਿਸਮ",
        }
        .to_string()
    }
}
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Expr {
    Int(i128),
    /// IEEE-754 binary64 bit pattern; narrowed to ਦਸ਼ਮਲਵ੩੨ in context.
    Float(u64),
    Char(char),
    /// &name / &ਬਦਲ name — borrow of a local binding; &*name /
    /// &ਬਦਲ *name — reborrow through a reference binding (third
    /// field, syntax PROPOSED): the parent reference is suspended
    /// while the child borrow lives. In a raw pointer context
    /// (*T / *ਬਦਲ T) it is the address-of that creates the raw
    /// pointer; scalar creation itself is safe, while
    /// aggregate/text creation (v0.12-36) and dereferencing
    /// the result need ਅਸੁਰੱਖਿਅਤ.
    Borrow(String, bool, bool),
    /// ਖਾਲੀਪਤਾ — null raw pointer; type comes from context and must
    /// be a raw pointer type (a safe reference is never null).
    NullPtr,
    /// ਨਾਂ { ਖੇਤਰ: ਮੁੱਲ, ... } struct construction; every field
    /// exactly once (checked), any order.
    StructLit(String, Vec<(String, Expr)>),
    /// ਆਕਾਰ(ਕਿਸਮ) sizeof / ਸਥਿਤੀ(ਕਿਸਮ, ਖੇਤਰ) offsetof:
    /// compile-time ਕੁਦਰਤੀਆਕਾਰ constants (aliases ਮਾਪ / ਥਾਂ).
    /// The argument is a type, not a value: scalar, ਲਿਖਤ,
    /// plain ਬਣਤਰ, ਸੀਬਣਤਰ, ਚੋਣ, pointer-like, a generic
    /// instantiation, or a generic parameter T (substituted
    /// at monomorphization, so the checker only ever sees a
    /// concrete type). Plain ਬਣਤਰ layout is defined (v0.12-24):
    /// fields in declaration order, each at its natural
    /// alignment, tail padding to the struct alignment — the
    /// same layout the LLVM struct type already had. ਸੀਬਣਤਰ
    /// keeps the identical numbers, additionally promising
    /// they match the target C ABI. ਖਾਲੀ (unit) has no size
    /// and is rejected, never guessed.
    LayoutSize(Ty),
    LayoutOffset(Ty, String),
    /// expr.ਖੇਤਰ field access.
    Field(Box<Expr>, String),
    /// ਨਾਂ::ਰੂਪ / ਨਾਂ::ਰੂਪ(ਮੁੱਲ) — enum variant construction. The
    /// linker rewrites it to a module call when ਨਾਂ is an imported
    /// module (single-argument qualified call, v0.5 modules).
    Variant(String, String, Option<Box<Expr>>),
    /// ਮੋਡੀਊਲ::ਕੰਮ(args) with 0 or 2+ arguments — qualified module
    /// call (v0.5). Resolved by modules::link; unlinked it is an
    /// error (missing import / not linked), never guessed.
    QualifiedCall(String, String, Vec<Expr>, usize),
    Bool(bool),
    Text(String),
    /// ਬੰਦਕੰਮ(worker, captures...) closure construction
    /// (v0.12-39, two captures v0.12-42, spelling
    /// PROPOSED): a bare named worker whose first one or
    /// two parameters are the captures, paired with the
    /// by-value capture expressions in order. The
    /// anonymous literal
    /// ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ... }
    /// desugars at parse time to this node plus a lifted
    /// top-level worker, so no implicit capture can occur:
    /// any other outer local is simply unknown in the body.
    /// The closure type (and so the capture count) comes
    /// from context, never guessed; a capture-expression
    /// count that disagrees with it is rejected.
    ClosurePair(String, Vec<Expr>, usize),
    /// Name/call/index carry the byte offset of the name (diagnostic span).
    Name(String, usize),
    Index(String, Box<Expr>, usize),
    Call(String, Vec<Expr>, usize),
    Unary(String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
}
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Stmt {
    Bind(bool, String, Option<Ty>, Expr, usize),
    Assign(String, Expr, usize),
    /// *name = expr — write through an exclusive reference or raw pointer.
    DerefAssign(String, Expr),
    Store(String, Expr, Expr, usize),
    Return(Option<Expr>, usize),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    Break,
    Continue,
    Eval(Expr),
    /// ਅਸੁਰੱਖਿਅਤ { ... } — unsafe block. Permits raw pointer
    /// dereference/arithmetic and raw-to-reference conversion;
    /// ordinary type checking still applies inside.
    Unsafe(Vec<Stmt>),
    /// ਨਾਂ.ਖੇਤਰ = ਮੁੱਲ — field assignment on a mutable binding.
    FieldAssign(String, String, Expr),
    /// ਮਿਲਾਨ expr { ਰੂਪ(x) => { ... } ਰੂਪ => { ... } } —
    /// exhaustive match on an enum; every variant exactly once,
    /// no wildcard in this subset (non-exhaustive is rejected).
    Match(Expr, Vec<(String, Option<String>, Vec<Stmt>)>),
}
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Function {
    pub name: String,
    /// ਜਨਤਕ (alias ਸਾਂਝਾ) — exported from its module (v0.5).
    /// Default is private to the defining module.
    pub public: bool,
    /// ਰੁਕਾਵਟ (alias ਵਿਘਨ) — interrupt handler (v0.6-15): distinct
    /// x86_intrcc ABI, never callable through the ordinary call ABI.
    pub interrupt: bool,
    /// ਸਫਾਈ (alias ਛੱਡੋ) destructor for a ਬਣਤਰ (v0.4-16):
    /// index into Module.structs. Syntax PROPOSED:
    /// ਸਫਾਈ ਕੰਮ ਨਾਂ(ਆਪ: ਨਾਂ) { ... } — runs exactly once when a
    /// live owner leaves scope (normal exit, early return,
    /// break/continue), reverse declaration order.
    pub drop_for: Option<u8>,
    /// ਬਾਹਰੀ ਕੰਮ (alias ਬਾਹਰਲਾ) interface declaration for
    /// separate compilation (v0.5-20): signature only, no body;
    /// the definition lives in another module/object. Syntax
    /// PROPOSED: ਬਾਹਰੀ ਕੰਮ ਮੋਡੀਊਲ::ਨਾਂ(params) -> result;
    pub extern_decl: bool,
    pub params: Vec<(String, Ty)>,
    pub result: Ty,
    pub body: Vec<Stmt>,
}
/// Explicit zero-initialized, fixed-length scalar storage
/// shared by one module. Element type is any scalar
/// (integer widths, float, bool, char, text); aggregates,
/// references and pointers stay rejected (no hidden layout).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Storage {
    pub name: String,
    pub len: usize,
    pub elem: Ty,
}
/// ਬਣਤਰ declaration: nominal record, scalar fields (first subset).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct StructDecl {
    pub name: String,
    pub fields: Vec<(String, Ty)>,
    /// ਸੀਬਣਤਰ (alias ਸੀਢਾਂਚਾ): field order + padding follow the
    /// target C ABI (v0.3-19/v0.6-13), so ਆਕਾਰ/ਸਥਿਤੀ answers match
    /// a C fixture. Plain ਬਣਤਰ uses the same field-order /
    /// natural-alignment layout (defined v0.12-24) without the
    /// C-ABI promise.
    pub c_layout: bool,
    /// A ਸਫਾਈ destructor is declared: owners are move-only and
    /// destroyed exactly once at scope exit (v0.4-16).
    pub has_drop: bool,
}
impl StructDecl {
    /// C ABI (size, align, field offsets) on x86-64: scalar size =
    /// alignment (bool 1, ਅੱਖਰ 4, widths 1/2/4/8), fields in
    /// declaration order, tail padding to struct alignment.
    pub fn c_layout_info(&self) -> (u64, u64, Vec<u64>) {
        let mut offset = 0u64;
        let mut align = 1u64;
        let mut offsets = Vec::new();
        for (_, ty) in &self.fields {
            let (size, field_align) = match ty {
                Ty::Bool => (1, 1),
                Ty::Char | Ty::F32 => (4, 4),
                Ty::F64 => (8, 8),
                // Raw pointer field: native pointer.
                t if t.is_raw() => (8, 8),
                // Text field: {ptr, i32} view, tail-padded to 16.
                Ty::Text => (16, 8),
                _ => {
                    let bytes = ty.int_info().map_or(8, |(_, w)| (w / 8) as u64);
                    (bytes, bytes)
                }
            };
            align = align.max(field_align);
            offset = offset.div_ceil(field_align) * field_align;
            offsets.push(offset);
            offset += size;
        }
        (offset.div_ceil(align) * align, align, offsets)
    }
}
/// Defined layout (size, alignment) in bytes on x86-64 for
/// every type ਆਕਾਰ accepts (v0.12-24), or None when the type
/// has no defined size: ਖਾਲੀ, an invalid packed type, an
/// out-of-range struct/enum index, an empty placeholder
/// declaration awaiting the linker, a recursive-by-value
/// struct, or a size that overflows u64. Scalars: size =
/// alignment = width (ਤਰਕ 1, ਅੱਖਰ/ਦਸ਼ਮਲਵ੩੨ 4); ਲਿਖਤ is the
/// {ptr, i32} view, 16/8; references, raw pointers, function
/// pointers and DMA tokens are native pointers, 8/8. A struct
/// (plain or ਸੀਬਣਤਰ) lays fields out in declaration order at
/// natural alignment with tail padding; a ਚੋਣ is {i8 tag, iN
/// payload} with N the widest payload rounded to 8/16/32/64.
/// These are exactly the LLVM types lowering already emits,
/// so the answer describes the real representation.
pub fn layout_info(ty: Ty, structs: &[StructDecl], enums: &[EnumDecl]) -> Option<(u64, u64)> {
    fn inner(
        ty: Ty,
        structs: &[StructDecl],
        enums: &[EnumDecl],
        visiting: &mut [bool],
    ) -> Option<(u64, u64)> {
        if !ty.is_valid() {
            return None;
        }
        if let Some((_, width)) = ty.int_info() {
            let bytes = (width / 8) as u64;
            return Some((bytes, bytes));
        }
        match ty {
            Ty::Bool => Some((1, 1)),
            Ty::Char | Ty::F32 => Some((4, 4)),
            Ty::F64 => Some((8, 8)),
            Ty::Text => Some((16, 8)),
            Ty::Shared(_)
            | Ty::Exclusive(_)
            | Ty::RawShared(_)
            | Ty::RawExclusive(_)
            | Ty::FnPtr(_)
            | Ty::Dma(_) => Some((8, 8)),
            Ty::Struct(index) => {
                let (size, align, _) =
                    struct_layout_inner(index as usize, structs, enums, visiting)?;
                Some((size, align))
            }
            Ty::Enum(index) => {
                let decl = enums.get(index as usize)?;
                if decl.variants.is_empty()
                    || decl.variants.iter().any(|(_, payload)| {
                        payload.is_some_and(|t| {
                            !(t.is_numeric() || matches!(t, Ty::Bool | Ty::Char) || t.is_raw())
                        })
                    })
                {
                    return None;
                }
                let payload = (decl.payload_bits() / 8) as u64;
                let size = align_up(1, payload)?.checked_add(payload)?;
                Some((align_up(size, payload)?, payload))
            }
            Ty::Unit => None,
            _ => None,
        }
    }
    fn align_up(value: u64, align: u64) -> Option<u64> {
        value.checked_add(align - 1).map(|v| v / align * align)
    }
    fn struct_layout_inner(
        index: usize,
        structs: &[StructDecl],
        enums: &[EnumDecl],
        visiting: &mut [bool],
    ) -> Option<(u64, u64, Vec<u64>)> {
        let decl = structs.get(index)?;
        if decl.fields.is_empty() || visiting[index] {
            return None;
        }
        visiting[index] = true;
        let mut offset = 0u64;
        let mut align = 1u64;
        let mut offsets = Vec::new();
        let mut result = Some(());
        for (_, field_ty) in &decl.fields {
            match inner(*field_ty, structs, enums, visiting) {
                Some((size, field_align)) => {
                    align = align.max(field_align);
                    match align_up(offset, field_align)
                        .and_then(|start| start.checked_add(size).map(|end| (start, end)))
                    {
                        Some((start, end)) => {
                            offsets.push(start);
                            offset = end;
                        }
                        None => {
                            result = None;
                            break;
                        }
                    }
                }
                None => {
                    result = None;
                    break;
                }
            }
        }
        visiting[index] = false;
        result?;
        Some((align_up(offset, align)?, align, offsets))
    }
    let mut visiting = vec![false; structs.len()];
    inner(ty, structs, enums, &mut visiting)
}

/// (size, alignment, field offsets) for one struct declaration
/// by index, under the same defined layout as `layout_info`.
pub fn struct_layout_info(
    index: usize,
    structs: &[StructDecl],
    enums: &[EnumDecl],
) -> Option<(u64, u64, Vec<u64>)> {
    let decl = structs.get(index)?;
    let index_u8 = u8::try_from(index).ok()?;
    let (size, align) = layout_info(Ty::Struct(index_u8), structs, enums)?;
    // Recompute offsets field by field; layout_info above has
    // already proven every field has a defined layout and the
    // struct is not recursive, so each step succeeds.
    let mut offset = 0u64;
    let mut offsets = Vec::new();
    for (_, field_ty) in &decl.fields {
        let (field_size, field_align) = layout_info(*field_ty, structs, enums)?;
        offset = offset.div_ceil(field_align) * field_align;
        offsets.push(offset);
        offset += field_size;
    }
    Some((size, align, offsets))
}

/// ਚੋਣ declaration: nominal tagged union, scalar payloads (first
/// subset). Syntax PROPOSED (v0.5 spec leaves it to an RFC):
/// ਚੋਣ ਨਾਂ { ਰੂਪ(ਕਿਸਮ), ਰੂਪ } — ਚੁਣਾਅ is the dialect alias
/// for the ਚੋਣ keyword, same canonical meaning.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct EnumDecl {
    pub name: String,
    pub variants: Vec<(String, Option<Ty>)>,
}
impl EnumDecl {
    /// Payload storage width in bits: widest scalar payload rounded
    /// up to 8/16/32/64 (minimum 8, so unit variants still carry a
    /// zero payload slot and extraction stays uniform).
    pub fn payload_bits(&self) -> u32 {
        let widest = self
            .variants
            .iter()
            .filter_map(|(_, ty)| *ty)
            .map(|ty| match ty.int_info() {
                Some((_, width)) => width,
                None => match ty {
                    Ty::F32 | Ty::Char => 32,
                    Ty::F64 => 64,
                    // Raw-pointer payloads (v0.4-17 allocation
                    // result) store the native address in i64.
                    t if t.is_raw() || t.is_fn_ptr() => 64,
                    _ => 1,
                },
            })
            .max()
            .unwrap_or(1);
        [8, 16, 32, 64]
            .into_iter()
            .find(|width| *width >= widest)
            .unwrap_or(64)
    }
}
/// Generic template exported to the module linker (E91
/// cross-module generic): kind 0 function, 1 struct, 2 enum.
/// Patterns are (parameter/field/variant name, direct
/// type-parameter index) for E90 inference at a qualified
/// bare use in another module.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct GenericTemplate {
    pub name: String,
    pub public: bool,
    pub kind: u8,
    pub type_params: Vec<String>,
    pub patterns: Vec<(String, Option<usize>)>,
}
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Module {
    /// ਮੋਡੀਊਲ ਨਾਂ; (alias ਇਕਾਈ) — one logical module per file.
    pub name: Option<String>,
    /// ਵਰਤ ਨਾਂ; (alias ਲਿਆਓ) — explicit imports, no wildcards.
    pub imports: Vec<String>,
    pub storage: Vec<Storage>,
    pub structs: Vec<StructDecl>,
    pub enums: Vec<EnumDecl>,
    pub functions: Vec<Function>,
    /// Generic templates declared here (E91); the linker
    /// instantiates them for qualified uses in other modules.
    pub generic_templates: Vec<GenericTemplate>,
    /// Original source, retained so the linker can re-parse
    /// this module with a cross-module instantiation request.
    pub source: String,
    /// A qualified type/generic placeholder (`ਮੋਡ::ਨਾਂ...`)
    /// awaits linker resolution (E91).
    pub qualified_uses: bool,
}

fn reserved(word: &str) -> bool {
    matches!(
        word,
        "ਕੰਮ" | "ਰੱਖ"
            | "ਬਦਲ"
            | "ਅਸੁਰੱਖਿਅਤ"
            | "ਜੇ"
            | "ਨਹੀਂਤਾਂ"
            | "ਜਦਤੱਕ"
            | "ਵਾਪਸ"
            | "ਰੋਕ"
            | "ਜਾਰੀ"
            | "ਸੱਚ"
            | "ਝੂਠ"
            | "ਪੂਰਨ੮"
            | "ਪੂਰਨ8"
            | "ਪੂਰਨ੧੬"
            | "ਪੂਰਨ16"
            | "ਪੂਰਨ੩੨"
            | "ਪੂਰਨ32"
            | "ਪੂਰਨ੬੪"
            | "ਪੂਰਨ64"
            | "ਕੁਦਰਤੀ੮"
            | "ਕੁਦਰਤੀ8"
            | "ਕੁਦਰਤੀ੧੬"
            | "ਕੁਦਰਤੀ16"
            | "ਕੁਦਰਤੀ੩੨"
            | "ਕੁਦਰਤੀ32"
            | "ਕੁਦਰਤੀ੬੪"
            | "ਕੁਦਰਤੀ64"
            | "ਪੂਰਨਆਕਾਰ"
            | "ਕੁਦਰਤੀਆਕਾਰ"
            | "ਦਸ਼ਮਲਵ੩੨"
            | "ਦਸ਼ਮਲਵ32"
            | "ਦਸ਼ਮਲਵ੬੪"
            | "ਦਸ਼ਮਲਵ64"
            // ਅੱਖਰ is NOT reserved: it is an ordinary Punjabi word and
            // existing code names a function ਅੱਖਰ (kernel/user.nirmal).
            // It is a type only in type position.
            | "ਜਾਂਚਬਦਲੀ"
            | "ਪਰਖਬਦਲੀ"
            | "ਖਾਲੀਪਤਾ"
            | "ਬਣਤਰ"
            | "ਢਾਂਚਾ"
            | "ਸੀਬਣਤਰ"
            | "ਸੀਢਾਂਚਾ"
            | "ਚੋਣ"
            | "ਚੁਣਾਅ"
            | "ਮਿਲਾਨ"
            | "ਚੁਣੋ"
            | "ਮੋਡੀਊਲ"
            | "ਇਕਾਈ"
            | "ਵਰਤ"
            | "ਲਿਆਓ"
            | "ਜਨਤਕ"
            | "ਸਾਂਝਾ"
            | "ਰੁਕਾਵਟ"
            | "ਵਿਘਨ"
            | "ਸਫਾਈ"
            | "ਛੱਡੋ"
            | "ਬਾਹਰੀ"
            | "ਬਾਹਰਲਾ"
            // v0.6 hardware intrinsics + atomic order names (PROPOSED
            // spellings, canonical + dialect alias; see check.rs).
            | "ਅਸਥਿਰਪੜ੍ਹੋ"
            | "ਅਸਥਿਰਪੜ੍ਹ"
            | "ਅਸਥਿਰਲਿਖੋ"
            | "ਅਸਥਿਰਲਿਖ"
            | "ਪਰਮਾਣੂਪੜ੍ਹੋ"
            | "ਪਰਮਾਣੂਪੜ੍ਹ"
            | "ਪਰਮਾਣੂਲਿਖੋ"
            | "ਪਰਮਾਣੂਲਿਖ"
            | "ਪਰਮਾਣੂਵਧਾਓ"
            | "ਪਰਮਾਣੂਵਧਾ"
            | "ਪਰਮਾਣੂਬਦਲੋ"
            | "ਪਰਮਾਣੂਬਦਲ"
            | "ਪਰਮਾਣੂਘਟਾਓ"
            | "ਪਰਮਾਣੂਘਟਾ"
            | "ਪਰਮਾਣੂਬਿੱਟਅਤੇ"
            | "ਪਰਮਾਣੂਅਤੇ"
            | "ਪਰਮਾਣੂਬਿੱਟਜਾਂ"
            | "ਪਰਮਾਣੂਜਾਂ"
            | "ਪਰਮਾਣੂਬਿੱਟਵੱਖ"
            | "ਪਰਮਾਣੂਵੱਖ"
            | "ਪਰਮਾਣੂਬਿੱਟਨਾਂ"
            | "ਪਰਮਾਣੂਨਾਂਅਤੇ"
            | "ਪਰਮਾਣੂਘੱਟੋਘੱਟ"
            | "ਪਰਮਾਣੂਛੋਟਾ"
            | "ਪਰਮਾਣੂਵੱਧੋਵੱਧ"
            | "ਪਰਮਾਣੂਵੱਡਾ"
            | "ਪਰਮਾਣੂਤੁਲਨਾਬਦਲੋ"
            | "ਪਰਮਾਣੂਤੁਲਨਾਬਦਲ"
            | "ਪਰਮਾਣੂਕਮਜ਼ੋਰਤੁਲਨਾਬਦਲੋ"
            | "ਪਰਮਾਣੂਕਮਜ਼ੋਰਤੁਲਨਾਬਦਲ"
            | "ਧਾਗਾਚਲਾਓ"
            | "ਕੰਮਚਲਾਓ"
            | "ਧਾਗਾਉਡੀਕੋ"
            | "ਧਾਗਾਉਡੀਕ"
            | "ਡੀਐਮਏਸੌਂਪੋ"
            | "ਯੰਤਰਸੌਂਪੋ"
            | "ਡੀਐਮਏਮੁਕੰਮਲ"
            | "ਯੰਤਰਮੁਕੰਮਲ"
            | "ਅੜਿੱਕਾ"
            | "ਢਿੱਲਾ"
            | "ਨਰਮ"
            | "ਗ੍ਰਹਿਣ"
            | "ਫੜ"
            | "ਰਿਹਾਈ"
            | "ਮੁਕਤ"
            | "ਗ੍ਰਹਿਣਛੱਡ"
            | "ਕ੍ਰਮਬੱਧ"
            | "ਪੱਕਾ"
            | "ਕੰਮਪਤਾ"
            | "ਕਾਰਜਪਤਾ"
            | "ਬੰਦਕੰਮ"
            | "ਤਰਕ"
            | "ਲਿਖਤ"
            | "ਖਾਲੀ"
    )
}

// Module storage can also be supplied to the checker as an AST. Require
// the same single, canonical identifier that source parsing would produce.
pub(crate) fn valid_storage_name(name: &str) -> bool {
    !reserved(name)
        && lex(name).is_ok_and(
            |tokens| matches!(tokens.as_slice(), [Token { kind: Kind::Word(w), .. }] if w == name),
        )
}

/// User generic function template (C11, v0.5 user generics):
/// ਕੰਮ ਨਾਂ<T, U>(...) -> ... { ... } — syntax PROPOSED. The
/// template is monomorphized at parse time, exactly like the
/// built-in ਨਤੀਜਾ<T,E>/ਚੋਣਵਾਂ<T>: each explicit instantiation
/// ਨਾਂ<ਕਿਸਮ, ...>(args) re-parses the template token range with
/// the type parameters substituted, producing one ordinary
/// function per distinct type-argument list. Zero runtime cost,
/// no boxing, no dispatch; the checker and LLVM lowering only
/// ever see concrete types. Type arguments are explicit, or
/// inferred (E90) only from an exact-typed value (ਤਰਕ/ਲਿਖਤ/ਅੱਖਰ
/// literal, ordinary struct/enum construction) bound to a
/// direct type-parameter position; ambiguity, conflict or an
/// underdetermined parameter rejects — never guessed.
struct GenericFn {
    name: String,
    type_params: Vec<String>,
    public: bool,
    /// Token index of the ਕੰਮ keyword starting the declaration.
    start: usize,
}
/// User generic struct template (E87): ਬਣਤਰ ਨਾਂ<T, U> { ... } —
/// syntax PROPOSED, mirroring generic functions. Monomorphized
/// at parse time: ਨਾਂ<ਕਿਸਮ, ...> in type position and in
/// construction re-parses the template with substitution,
/// producing one ordinary struct per distinct type-argument
/// list. Explicit type arguments, or E90 exact-value inference
/// at construction; bare type use is never guessed.
struct GenericStruct {
    name: String,
    type_params: Vec<String>,
    /// Token index of the ਬਣਤਰ keyword starting the declaration.
    start: usize,
}
/// User generic enum template (E89): ਚੋਣ ਨਾਂ<T, U> { ... } —
/// syntax PROPOSED, mirroring generic structs. Monomorphized
/// at parse time: ਨਾਂ<ਕਿਸਮ, ...> in type position and
/// ਨਾਂ<ਕਿਸਮ, ...>::ਰੂਪ(...) construction re-parse the template
/// with substitution, producing one ordinary ਚੋਣ per distinct
/// type-argument list. Explicit type arguments, or E90
/// exact-value inference at construction; bare type use is
/// never guessed.
struct GenericEnum {
    name: String,
    type_params: Vec<String>,
    /// Token index of the ਚੋਣ keyword starting the declaration.
    start: usize,
}
struct Parser {
    t: Vec<Token>,
    pos: usize,
    end: usize,
    structs: Vec<StructDecl>,
    enums: Vec<EnumDecl>,
    generic_fns: Vec<GenericFn>,
    generic_structs: Vec<GenericStruct>,
    generic_enums: Vec<GenericEnum>,
    /// Mangled name for the struct instantiation being re-parsed.
    pending_struct_name: Option<String>,
    /// Mangled name for the enum instantiation being re-parsed.
    pending_enum_name: Option<String>,
    instantiations: Vec<Function>,
    /// Active type-parameter substitution while re-parsing a
    /// template for one instantiation.
    subst: Vec<(String, Ty)>,
    /// Mangled names currently being instantiated (recursion).
    in_progress: Vec<String>,
    /// Ordinary function names, for generic/ordinary collision.
    fn_names: Vec<String>,
    qualified_uses: bool,
    /// Closure literal nesting/total limits (v0.12-39):
    /// stmt() resets expression depth, so literal nesting
    /// needs its own counter; the total cap matches the
    /// self-hosted emitter's rewrite-pass cap.
    closure_nesting: usize,
    closure_count: usize,
}
impl Parser {
    fn peek(&self) -> Option<&Kind> {
        self.t.get(self.pos).map(|t| &t.kind)
    }
    fn at(&self, s: &str) -> bool {
        matches!(self.peek(),Some(Kind::Word(x)|Kind::Symbol(x)) if x==s)
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.at(s) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn err(&self, s: &str) -> String {
        format!(
            "{} at byte {}",
            s,
            self.t.get(self.pos).map_or(self.end, |t| t.start)
        )
    }
    fn need(&mut self, s: &str) -> Result<(), String> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(self.err(&format!("expected {s}")))
        }
    }
    fn name(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(Kind::Word(w)) if !reserved(w) => {
                let w = w.clone();
                self.pos += 1;
                Ok(w)
            }
            _ => Err(self.err("expected identifier")),
        }
    }
    fn name_span(&mut self) -> Result<(String, usize), String> {
        let start = self.t.get(self.pos).map_or(self.end, |t| t.start);
        Ok((self.name()?, start))
    }
    /// Close a generic type argument list. The lexer emits `>>`
    /// (shift) and `>=` as single symbols, so nested generics
    /// written without spaces (`ਚੋਣਵਾਂ<ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>>`, or a
    /// binding `ਰੱਖ x: ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>= ...`) must split the
    /// token: consume the first `>` and leave the remainder as
    /// the next token. Type position only — expression shifts
    /// and comparisons are untouched.
    fn need_gt(&mut self) -> Result<(), String> {
        if self.eat(">") {
            return Ok(());
        }
        if let Some(token) = self.t.get_mut(self.pos) {
            if let Kind::Symbol(s) = &token.kind {
                if s == ">>" || s == ">=" {
                    let rest = s[1..].to_string();
                    token.kind = Kind::Symbol(rest);
                    token.start += 1;
                    return Ok(());
                }
            }
        }
        Err(self.err("expected >"))
    }
    /// Type spelling with nominal names (not indices), so a
    /// qualified generic use can carry its type arguments to
    /// the linker as text (E91). Struct/enum spellings are the
    /// declaration names, including mangled/placeholder names.
    fn ty_spelling_named(&self, ty: Ty) -> String {
        match ty {
            Ty::Struct(i) => self
                .structs
                .get(i as usize)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| ty.spelling()),
            Ty::Enum(i) => self
                .enums
                .get(i as usize)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| ty.spelling()),
            _ => {
                if let Some(inner) = ty.ref_inner() {
                    let kw = if ty.is_exclusive_ref() { "&ਬਦਲ " } else { "&" };
                    return format!("{kw}{}", self.ty_spelling_named(inner));
                }
                if let Some(inner) = ty.raw_inner() {
                    let kw = if ty.is_exclusive_ptr() { "*ਬਦਲ " } else { "*" };
                    return format!("{kw}{}", self.ty_spelling_named(inner));
                }
                if let Some(inner) = ty.dma_inner() {
                    return format!("ਡੀਐਮਏ<{}>", self.ty_spelling_named(inner));
                }
                if let Some((params, result)) = ty.fn_sig() {
                    let params: Vec<String> =
                        params.iter().map(|t| self.ty_spelling_named(*t)).collect();
                    return format!(
                        "ਕੰਮਪਤਾ({}) -> {}",
                        params.join(","),
                        self.ty_spelling_named(result)
                    );
                }
                ty.spelling()
            }
        }
    }
    /// Placeholder declaration for a qualified type
    /// `ਮੋਡ::ਨਾਂ<...>` (E91): the linker replaces it with the
    /// defining module's concrete declaration/instantiation.
    fn placeholder_struct(&mut self, name: &str) -> Result<Ty, String> {
        self.qualified_uses = true;
        if let Some(i) = self.structs.iter().position(|d| d.name == name) {
            return Ok(Ty::Struct(i as u8));
        }
        if self.structs.len() >= 256 {
            return Err(self.err("struct declaration limit (256, u8 type index)"));
        }
        self.structs.push(StructDecl {
            name: name.to_owned(),
            fields: Vec::new(),
            c_layout: false,
            has_drop: false,
        });
        Ok(Ty::Struct((self.structs.len() - 1) as u8))
    }
    fn placeholder_enum(&mut self, name: &str) {
        self.qualified_uses = true;
        if !self.enums.iter().any(|d| d.name == name) && self.enums.len() < 256 {
            self.enums.push(EnumDecl {
                name: name.to_owned(),
                variants: Vec::new(),
            });
        }
    }
    /// Parse `<ਕਿਸਮ, ...>` (current token is `<`) and return
    /// the named spellings for the linker (E91).
    fn type_arg_spellings(&mut self, depth: usize) -> Result<Vec<String>, String> {
        self.need("<")?;
        let mut out = Vec::new();
        loop {
            let ty = self.ty_at(depth + 1)?;
            out.push(self.ty_spelling_named(ty));
            if !self.eat(",") {
                break;
            }
        }
        self.need_gt()?;
        Ok(out)
    }
    /// Built-in generic ਨਤੀਜਾ<T,E> / ਚੋਣਵਾਂ<T> (Option), monomorphized
    /// at parse time into a synthetic ਚੋਣ declaration: same native
    /// tagged layout, zero runtime cost. ਨਤੀਜਾ stays an ordinary
    /// identifier outside type position (existing code names a
    /// variable/function ਨਤੀਜਾ); it is generic only before '<'.
    fn generic_ty(&mut self, depth: usize) -> Option<Result<Ty, String>> {
        let word = match self.peek() {
            Some(Kind::Word(w)) if w == "ਨਤੀਜਾ" || w == "ਚੋਣਵਾਂ" || w == "ਡੀਐਮਏ" || w == "ਯੰਤਰਬਫਰ" => {
                w.clone()
            }
            _ => return None,
        };
        if !matches!(self.t.get(self.pos + 1).map(|t| &t.kind),
                     Some(Kind::Symbol(s)) if s == "<")
        {
            return None;
        }
        self.pos += 1;
        Some((|| {
            self.need("<")?;
            let first = self.ty_at(depth + 1)?;
            if word == "ਡੀਐਮਏ" || word == "ਯੰਤਰਬਫਰ" {
                // ਡੀਐਮਏ<T> canonical, ਯੰਤਰਬਫਰ dialect alias (v0.6-19).
                self.need_gt()?;
                return Ty::dma(first).ok_or_else(|| {
                    self.err("ਡੀਐਮਏ inner type must be a scalar (numeric, ਤਰਕ or ਅੱਖਰ)")
                });
            }
            let decl = if word == "ਨਤੀਜਾ" {
                self.need(",")?;
                let second = self.ty_at(depth + 1)?;
                self.need_gt()?;
                EnumDecl {
                    name: format!("ਨਤੀਜਾ<{},{}>", self.ty_spelling_named(first), self.ty_spelling_named(second)),
                    variants: vec![("ਸਫਲ".into(), Some(first)), ("ਅਸਫਲ".into(), Some(second))],
                }
            } else {
                self.need_gt()?;
                EnumDecl {
                    name: format!("ਚੋਣਵਾਂ<{}>", self.ty_spelling_named(first)),
                    variants: vec![("ਕੁਝ".into(), Some(first)), ("ਕੁਝਨਹੀਂ".into(), None)],
                }
            };
            if let Some(i) = self.enums.iter().position(|d| d.name == decl.name) {
                return Ok(Ty::Enum(i as u8));
            }
            if self.enums.len() >= 256 {
                return Err(self.err("enum declaration limit (256, u8 type index)"));
            }
            self.enums.push(decl);
            Ok(Ty::Enum((self.enums.len() - 1) as u8))
        })())
    }
    fn ty(&mut self) -> Result<Ty, String> {
        self.ty_at(0)
    }
    // Type nesting (`& & & ...`, `* * ...`, nested ਕੰਮਪਤਾ /
    // ਨਤੀਜਾ<...>) recurses like expressions and blocks, so it
    // carries the same 256 limit: adversarial input gets a
    // diagnostic, never a stack-overflow abort.
    fn ty_at(&mut self, depth: usize) -> Result<Ty, String> {
        if depth > 256 {
            return Err(self.err("type nesting limit"));
        }
        if let Some(Kind::Word(w)) = self.peek() {
            if let Some((_, ty)) = self.subst.iter().find(|(n, _)| n == w) {
                let ty = *ty;
                self.pos += 1;
                return Ok(ty);
            }
        }
        if let Some(generic) = self.generic_ty(depth) {
            return generic;
        }
        // Qualified type ਮੋਡ::ਨਾਂ / ਮੋਡ::ਨਾਂ<ਕਿਸਮ, ...> (E91
        // cross-module generic + ordinary nominal): placeholder
        // declaration, resolved by the linker against the
        // defining module. Bare generic type position stays
        // explicit — the linker rejects a bare generic name.
        if let (Some(Kind::Word(module)), Some(Kind::Symbol(sep)), Some(Kind::Word(_))) = (
            self.t.get(self.pos).map(|t| &t.kind),
            self.t.get(self.pos + 1).map(|t| &t.kind),
            self.t.get(self.pos + 2).map(|t| &t.kind),
        ) {
            if sep == "::" && !reserved(module) {
                let module = module.clone();
                self.pos += 2;
                let name = self.name()?;
                let full = if self.at("<") {
                    let args = self.type_arg_spellings(depth)?;
                    format!("{module}::{name}<{}>", args.join(","))
                } else {
                    format!("{module}::{name}")
                };
                return self.placeholder_struct(&full);
            }
        }
        if let Some(Kind::Word(w)) = self.peek() {
            if self.generic_structs.iter().any(|g| &g.name == w) {
                let name = w.clone();
                if !matches!(self.t.get(self.pos + 1).map(|t| &t.kind),
                             Some(Kind::Symbol(s)) if s == "<")
                {
                    return Err(self.err(&format!(
                        "generic struct '{name}' needs explicit type arguments {name}<...>; never guessed"
                    )));
                }
                self.pos += 1;
                self.need("<")?;
                let mut type_args = Vec::new();
                loop {
                    type_args.push(self.ty_at(depth + 1)?);
                    if !self.eat(",") {
                        break;
                    }
                }
                self.need_gt()?;
                let index = self.instantiate_struct(&name, &type_args)?;
                return Ok(Ty::Struct(index as u8));
            }
            if self.generic_enums.iter().any(|g| &g.name == w) {
                let name = w.clone();
                if !matches!(self.t.get(self.pos + 1).map(|t| &t.kind),
                             Some(Kind::Symbol(s)) if s == "<")
                {
                    return Err(self.err(&format!(
                        "generic enum '{name}' needs explicit type arguments {name}<...>; never guessed"
                    )));
                }
                self.pos += 1;
                self.need("<")?;
                let mut type_args = Vec::new();
                loop {
                    type_args.push(self.ty_at(depth + 1)?);
                    if !self.eat(",") {
                        break;
                    }
                }
                self.need_gt()?;
                let index = self.instantiate_enum(&name, &type_args)?;
                return Ok(Ty::Enum(index as u8));
            }
        }
        if let Some(Kind::Word(w)) = self.peek() {
            if let Some(i) = self.structs.iter().position(|d| &d.name == w) {
                self.pos += 1;
                return Ok(Ty::Struct(i as u8));
            }
            if let Some(i) = self.enums.iter().position(|d| &d.name == w) {
                self.pos += 1;
                return Ok(Ty::Enum(i as u8));
            }
        }
        if self.eat("*") {
            let exclusive = self.eat("ਬਦਲ");
            let inner = self.ty_at(depth + 1)?;
            let made = if exclusive {
                Ty::raw_exclusive(inner)
            } else {
                Ty::raw_shared(inner)
            };
            return made.ok_or_else(|| {
                self.err("raw pointer inner type must be a scalar, ਲਿਖਤ or a plain ਬਣਤਰ (ਚੋਣ/reference/ਖਾਲੀ/ਕੰਮਪਤਾ/ਡੀਐਮਏ inner types are rejected)")
            });
        }
        if self.eat("&") {
            let exclusive = self.eat("ਬਦਲ");
            let inner = self.ty_at(depth + 1)?;
            let made = if exclusive {
                Ty::exclusive(inner)
            } else {
                Ty::shared(inner)
            };
            return made.ok_or_else(|| {
                self.err("reference inner type must be a scalar (numeric, ਤਰਕ or ਅੱਖਰ)")
            });
        }
        if self.eat("ਕੰਮਪਤਾ") || self.eat("ਕਾਰਜਪਤਾ") {
            // ਕੰਮਪਤਾ(T, ...) -> R (alias ਕਾਰਜਪਤਾ), PROPOSED syntax.
            self.need("(")?;
            let mut params = Vec::new();
            if !self.at(")") {
                loop {
                    params.push(self.ty_at(depth + 1)?);
                    if !self.eat(",") {
                        break;
                    }
                }
            }
            self.need(")")?;
            let result = if self.eat("->") {
                self.ty_at(depth + 1)?
            } else {
                Ty::Unit
            };
            return Ty::fn_ptr(&params, result).ok_or_else(|| {
                self.err("function pointer signature must be scalar params (<=6) and scalar/unit result in this subset")
            });
        }
        if self.eat("ਬੰਦਕੰਮ") {
            // ਬੰਦਕੰਮ<captures>(params) -> result (v0.12-39,
            // two captures v0.12-42, spelling PROPOSED):
            // one or two ਪੂਰਨ੩੨/ਲਿਖਤ captures, scalar call
            // params (captures + params <= 6), scalar/unit
            // result.
            self.need("<")?;
            let mut captures = vec![self.ty_at(depth + 1)?];
            while self.eat(",") {
                captures.push(self.ty_at(depth + 1)?);
            }
            self.need_gt()?;
            self.need("(")?;
            let mut params = Vec::new();
            if !self.at(")") {
                loop {
                    params.push(self.ty_at(depth + 1)?);
                    if !self.eat(",") {
                        break;
                    }
                }
            }
            self.need(")")?;
            let result = if self.eat("->") {
                self.ty_at(depth + 1)?
            } else {
                Ty::Unit
            };
            return Ty::closure(&captures, &params, result).ok_or_else(|| {
                self.err("closure type must be ਬੰਦਕੰਮ<one or two ਪੂਰਨ੩੨/ਲਿਖਤ captures>(scalar params, captures+params <=6) -> scalar/unit in this subset (v0.12-42)")
            });
        }
        // Gurmukhi and ASCII width spellings resolve to the same primitive.
        let int_ty = [
            (Ty::I8, "ਪੂਰਨ੮", "ਪੂਰਨ8"),
            (Ty::I16, "ਪੂਰਨ੧੬", "ਪੂਰਨ16"),
            (Ty::I32, "ਪੂਰਨ੩੨", "ਪੂਰਨ32"),
            (Ty::I64, "ਪੂਰਨ੬੪", "ਪੂਰਨ64"),
            (Ty::U8, "ਕੁਦਰਤੀ੮", "ਕੁਦਰਤੀ8"),
            (Ty::U16, "ਕੁਦਰਤੀ੧੬", "ਕੁਦਰਤੀ16"),
            (Ty::U32, "ਕੁਦਰਤੀ੩੨", "ਕੁਦਰਤੀ32"),
            (Ty::U64, "ਕੁਦਰਤੀ੬੪", "ਕੁਦਰਤੀ64"),
        ]
        .into_iter()
        .find(|(_, g, a)| self.at(g) || self.at(a))
        .map(|(ty, _, _)| ty);
        if let Some(ty) = int_ty {
            self.pos += 1;
            Ok(ty)
        } else if self.eat("ਪੂਰਨਆਕਾਰ") {
            Ok(Ty::Isize)
        } else if self.eat("ਕੁਦਰਤੀਆਕਾਰ") {
            Ok(Ty::Usize)
        } else if self.eat("ਦਸ਼ਮਲਵ੩੨") || self.eat("ਦਸ਼ਮਲਵ32") {
            Ok(Ty::F32)
        } else if self.eat("ਦਸ਼ਮਲਵ੬੪") || self.eat("ਦਸ਼ਮਲਵ64") {
            Ok(Ty::F64)
        } else if self.eat("ਅੱਖਰ") {
            Ok(Ty::Char)
        } else if self.eat("ਤਰਕ") {
            Ok(Ty::Bool)
        } else if self.eat("ਲਿਖਤ") {
            Ok(Ty::Text)
        } else if self.eat("ਖਾਲੀ") {
            Ok(Ty::Unit)
        } else {
            Err(self.err("unsupported type"))
        }
    }
    fn storage(&mut self) -> Result<Storage, String> {
        self.need("ਅਸੁਰੱਖਿਅਤ")?;
        self.need("ਬਦਲ")?;
        let name = self.name()?;
        self.need(":")?;
        self.need("[")?;
        let elem = self.ty()?;
        if !(elem.is_numeric()
            || matches!(elem, Ty::Bool | Ty::Char | Ty::Text))
        {
            return Err(self.err(
                "storage elements must be scalar (integer, float, ਤਰਕ, ਅੱਖਰ, ਲਿਖਤ)",
            ));
        }
        self.need(";")?;
        let Some(Kind::Number(n)) = self.peek() else {
            return Err(self.err("expected a literal storage length"));
        };
        let len = usize::try_from(*n).map_err(|_| self.err("storage length out of range"))?;
        self.pos += 1;
        self.need("]")?;
        self.need(";")?;
        Ok(Storage { name, len, elem })
    }
    fn struct_decl(&mut self) -> Result<(), String> {
        // ਬਣਤਰ canonical, ਢਾਂਚਾ dialect alias: same canonical meaning.
        // ਸੀਬਣਤਰ / ਸੀਢਾਂਚਾ: C-layout variant (PROPOSED, v0.3-19).
        let start = self.pos;
        let c_layout = self.eat("ਸੀਬਣਤਰ") || self.eat("ਸੀਢਾਂਚਾ");
        if !c_layout && !self.eat("ਬਣਤਰ") && !self.eat("ਢਾਂਚਾ") {
            return Err(self.err("expected ਬਣਤਰ"));
        }
        let declared = self.name()?;
        if self.at("<") {
            // Generic struct template / instantiation re-parse.
            self.pos += 1;
            let mut type_params: Vec<String> = Vec::new();
            loop {
                let param = self.name()?;
                if type_params.contains(&param)
                    || self.structs.iter().any(|d| d.name == param)
                    || self.enums.iter().any(|d| d.name == param)
                    || self.generic_structs.iter().any(|g| g.name == param)
                    || self.generic_enums.iter().any(|g| g.name == param)
                {
                    return Err(self.err(&format!("duplicate type parameter '{param}'")));
                }
                type_params.push(param);
                if !self.eat(",") {
                    break;
                }
            }
            self.need_gt()?;
            if self.subst.is_empty() {
                if self.structs.iter().any(|d| d.name == declared)
                    || self.enums.iter().any(|d| d.name == declared)
                    || self.generic_structs.iter().any(|g| g.name == declared)
                    || self.generic_enums.iter().any(|g| g.name == declared)
                {
                    return Err(self.err(&format!("duplicate struct '{declared}'")));
                }
                // Skip the field block; parsed per instantiation.
                self.need("{")?;
                let mut depth = 1usize;
                loop {
                    match self.peek() {
                        None => return Err(self.err("unterminated generic struct")),
                        Some(Kind::Symbol(s)) if s == "{" => depth += 1,
                        Some(Kind::Symbol(s)) if s == "}" => {
                            depth -= 1;
                            if depth == 0 {
                                self.pos += 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    self.pos += 1;
                }
                self.generic_structs.push(GenericStruct {
                    name: declared,
                    type_params,
                    start,
                });
                return Ok(());
            }
            let subst_names: Vec<&str> = self.subst.iter().map(|(n, _)| n.as_str()).collect();
            if subst_names != type_params.iter().map(|n| n.as_str()).collect::<Vec<_>>() {
                return Err(self.err("generic type parameter mismatch"));
            }
        } else if self.generic_structs.iter().any(|g| g.name == declared)
            || self.generic_enums.iter().any(|g| g.name == declared)
        {
            return Err(self.err(&format!("duplicate struct '{declared}'")));
        }
        let name = self.pending_struct_name.take().unwrap_or(declared);
        if self.structs.iter().any(|d| d.name == name) || self.enums.iter().any(|d| d.name == name)
        {
            return Err(self.err(&format!("duplicate struct '{name}'")));
        }
        if self.structs.len() >= 256 {
            return Err(self.err("struct declaration limit (256, u8 type index)"));
        }
        self.need("{")?;
        let mut fields = Vec::new();
        while !self.eat("}") {
            let field = self.name()?;
            self.need(":")?;
            let ty = self.ty()?;
            if fields.iter().any(|(f, _)| f == &field) {
                return Err(self.err(&format!("duplicate field '{field}'")));
            }
            fields.push((field, ty));
            if !self.eat(",") {
                self.need("}")?;
                break;
            }
        }
        if fields.is_empty() {
            return Err(self.err("struct must have at least 1 field"));
        }
        self.structs.push(StructDecl {
            name,
            fields,
            c_layout,
            has_drop: false,
        });
        Ok(())
    }
    fn enum_decl(&mut self) -> Result<(), String> {
        // ਚੋਣ canonical, ਚੁਣਾਅ dialect alias: same canonical meaning.
        let start = self.pos;
        if !self.eat("ਚੋਣ") && !self.eat("ਚੁਣਾਅ") {
            return Err(self.err("expected ਚੋਣ"));
        }
        let declared = self.name()?;
        if self.at("<") {
            // Generic enum template / instantiation re-parse.
            self.pos += 1;
            let mut type_params: Vec<String> = Vec::new();
            loop {
                let param = self.name()?;
                if type_params.contains(&param)
                    || self.structs.iter().any(|d| d.name == param)
                    || self.enums.iter().any(|d| d.name == param)
                    || self.generic_structs.iter().any(|g| g.name == param)
                    || self.generic_enums.iter().any(|g| g.name == param)
                {
                    return Err(self.err(&format!("duplicate type parameter '{param}'")));
                }
                type_params.push(param);
                if !self.eat(",") {
                    break;
                }
            }
            self.need_gt()?;
            if self.subst.is_empty() {
                if self.structs.iter().any(|d| d.name == declared)
                    || self.enums.iter().any(|d| d.name == declared)
                    || self.generic_structs.iter().any(|g| g.name == declared)
                    || self.generic_enums.iter().any(|g| g.name == declared)
                {
                    return Err(self.err(&format!("duplicate enum '{declared}'")));
                }
                // Skip the variant block; parsed per instantiation.
                self.need("{")?;
                let mut depth = 1usize;
                loop {
                    match self.peek() {
                        None => return Err(self.err("unterminated generic enum")),
                        Some(Kind::Symbol(s)) if s == "{" => depth += 1,
                        Some(Kind::Symbol(s)) if s == "}" => {
                            depth -= 1;
                            if depth == 0 {
                                self.pos += 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    self.pos += 1;
                }
                self.generic_enums.push(GenericEnum {
                    name: declared,
                    type_params,
                    start,
                });
                return Ok(());
            }
            let subst_names: Vec<&str> = self.subst.iter().map(|(n, _)| n.as_str()).collect();
            if subst_names != type_params.iter().map(|n| n.as_str()).collect::<Vec<_>>() {
                return Err(self.err("generic type parameter mismatch"));
            }
        } else if self.generic_enums.iter().any(|g| g.name == declared)
            || self.generic_structs.iter().any(|g| g.name == declared)
        {
            return Err(self.err(&format!("duplicate enum '{declared}'")));
        }
        let name = self.pending_enum_name.take().unwrap_or(declared);
        if self.enums.iter().any(|d| d.name == name)
            || self.structs.iter().any(|d| d.name == name)
            || self.generic_structs.iter().any(|g| g.name == name)
            || self.generic_enums.iter().any(|g| g.name == name)
        {
            return Err(self.err(&format!("duplicate enum '{name}'")));
        }
        if self.enums.len() >= 256 {
            return Err(self.err("enum declaration limit (256, u8 type index)"));
        }
        self.need("{")?;
        let mut variants = Vec::new();
        while !self.eat("}") {
            let variant = self.name()?;
            let payload = if self.eat("(") {
                let ty = self.ty()?;
                self.need(")")?;
                Some(ty)
            } else {
                None
            };
            if variants.iter().any(|(v, _)| v == &variant) {
                return Err(self.err(&format!("duplicate variant '{variant}'")));
            }
            variants.push((variant, payload));
            if !self.eat(",") {
                self.need("}")?;
                break;
            }
        }
        if variants.is_empty() || variants.len() > 256 {
            return Err(self.err("enum must have 1..=256 variants (i8 tag)"));
        }
        self.enums.push(EnumDecl { name, variants });
        Ok(())
    }
    fn function(&mut self, public: bool, interrupt: bool) -> Result<Option<Function>, String> {
        let start = self.pos;
        self.need("ਕੰਮ")?;
        let name = self.name()?;
        if self.at("<") {
            // User generic function (C11): ਕੰਮ ਨਾਂ<T, U>(...) .
            self.pos += 1;
            let mut type_params: Vec<String> = Vec::new();
            loop {
                let param = self.name()?;
                if type_params.contains(&param)
                    || self.structs.iter().any(|d| d.name == param)
                    || self.enums.iter().any(|d| d.name == param)
                {
                    return Err(self.err(&format!("duplicate type parameter '{param}'")));
                }
                type_params.push(param);
                if !self.eat(",") {
                    break;
                }
            }
            self.need_gt()?;
            if self.subst.is_empty() {
                // Template definition: record the token range and
                // skip the body; it is parsed (and checked) once
                // per instantiation, never guessed at.
                if interrupt {
                    return Err(self.err("generic interrupt handler is not supported"));
                }
                if self.generic_fns.iter().any(|g| g.name == name)
                    || self.fn_names.contains(&name)
                {
                    return Err(self.err(&format!("duplicate function '{name}'")));
                }
                while !self.at("{") {
                    if self.peek().is_none() {
                        return Err(self.err("unterminated generic function"));
                    }
                    self.pos += 1;
                }
                let mut depth = 0usize;
                loop {
                    match self.peek() {
                        None => return Err(self.err("unterminated generic function")),
                        Some(Kind::Symbol(s)) if s == "{" => depth += 1,
                        Some(Kind::Symbol(s)) if s == "}" => {
                            depth -= 1;
                            if depth == 0 {
                                self.pos += 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    self.pos += 1;
                }
                self.generic_fns.push(GenericFn {
                    name,
                    type_params,
                    public,
                    start,
                });
                return Ok(None);
            }
            // Instantiation re-parse: parameters must match the
            // substitution the call site supplied.
            let subst_names: Vec<&str> = self.subst.iter().map(|(n, _)| n.as_str()).collect();
            if subst_names != type_params.iter().map(|n| n.as_str()).collect::<Vec<_>>() {
                return Err(self.err("generic type parameter mismatch"));
            }
        } else if self.subst.is_empty() {
            if self.generic_fns.iter().any(|g| g.name == name) {
                return Err(self.err(&format!("duplicate function '{name}'")));
            }
            self.fn_names.push(name.clone());
        }
        self.need("(")?;
        let mut params = Vec::new();
        if !self.at(")") {
            loop {
                let n = self.name()?;
                self.need(":")?;
                params.push((n, self.ty()?));
                if !self.eat(",") {
                    break;
                }
            }
        }
        self.need(")")?;
        let result = if self.eat("->") { self.ty()? } else { Ty::Unit };
        let body = self.block(0)?;
        Ok(Some(Function {
            name,
            public,
            interrupt,
            drop_for: None,
            extern_decl: false,
            params,
            result,
            body,
        }))
    }
    /// Monomorphize one explicit instantiation ਨਾਂ<ਕਿਸਮ...>: re-parse
    /// the template with substitution, rename to the mangled
    /// ਨਾਂ<spelling,...> and queue it as an ordinary function.
    /// Same type arguments reuse the one instantiation; a generic
    /// calling itself with the same arguments is plain recursion.
    /// True when tokens from here are `<...>(` — an explicit
    /// generic call, not a `<` comparison against a local that
    /// happens to share the generic function's name.
    fn generic_call_ahead(&self) -> bool {
        let mut depth = 0usize;
        let mut i = self.pos;
        while let Some(token) = self.t.get(i) {
            match &token.kind {
                Kind::Symbol(s) if s == "<" => depth += 1,
                Kind::Symbol(s) if s == ">" || s == ">>" => {
                    depth = depth.saturating_sub(s.len());
                    if depth == 0 {
                        return matches!(
                            self.t.get(i + 1).map(|t| &t.kind),
                            Some(Kind::Symbol(s)) if s == "("
                        );
                    }
                }
                Kind::Symbol(s) if s == ";" || s == "{" || s == "}" => return false,
                _ => {}
            }
            i += 1;
        }
        false
    }
    fn instantiate(&mut self, name: &str, type_args: &[Ty]) -> Result<String, String> {
        let Some(template) = self.generic_fns.iter().position(|g| g.name == name) else {
            return Err(self.err(&format!("unknown generic function '{name}'")));
        };
        if self.generic_fns[template].type_params.len() != type_args.len() {
            return Err(self.err(&format!(
                "generic function '{name}' takes {} type argument(s), got {}",
                self.generic_fns[template].type_params.len(),
                type_args.len()
            )));
        }
        let spellings: Vec<String> = type_args.iter().map(|t| self.ty_spelling_named(*t)).collect();
        let mangled = format!("{name}<{}>", spellings.join(","));
        if self.instantiations.iter().any(|f| f.name == mangled)
            || self.in_progress.contains(&mangled)
        {
            return Ok(mangled);
        }
        if self.in_progress.len() >= 64 {
            return Err(self.err("generic instantiation depth limit (64)"));
        }
        let (start, public, subst) = {
            let g = &self.generic_fns[template];
            (
                g.start,
                g.public,
                g.type_params
                    .iter()
                    .cloned()
                    .zip(type_args.iter().copied())
                    .collect::<Vec<_>>(),
            )
        };
        let saved_pos = self.pos;
        let saved_subst = std::mem::replace(&mut self.subst, subst);
        self.pos = start;
        self.in_progress.push(mangled.clone());
        let parsed = self.function(public, false);
        self.in_progress.pop();
        self.subst = saved_subst;
        self.pos = saved_pos;
        let mut function = parsed?
            .ok_or_else(|| self.err("generic instantiation produced no function"))?;
        function.name = mangled.clone();
        self.instantiations.push(function);
        Ok(mangled)
    }
    /// Monomorphize one generic struct instantiation; returns the
    /// concrete struct index. Same arguments reuse; a struct
    /// containing itself (directly or through another generic
    /// struct) is rejected, never infinitely expanded.
    fn instantiate_struct(&mut self, name: &str, type_args: &[Ty]) -> Result<usize, String> {
        let Some(template) = self.generic_structs.iter().position(|g| g.name == name) else {
            return Err(self.err(&format!("unknown generic struct '{name}'")));
        };
        if self.generic_structs[template].type_params.len() != type_args.len() {
            return Err(self.err(&format!(
                "generic struct '{name}' takes {} type argument(s), got {}",
                self.generic_structs[template].type_params.len(),
                type_args.len()
            )));
        }
        let spellings: Vec<String> = type_args.iter().map(|t| self.ty_spelling_named(*t)).collect();
        let mangled = format!("{name}<{}>", spellings.join(","));
        if let Some(i) = self.structs.iter().position(|d| d.name == mangled) {
            return Ok(i);
        }
        if self.in_progress.contains(&mangled) {
            return Err(self.err(&format!(
                "recursive generic struct '{name}' is not supported"
            )));
        }
        if self.in_progress.len() >= 64 {
            return Err(self.err("generic instantiation depth limit (64)"));
        }
        let (start, subst) = {
            let g = &self.generic_structs[template];
            (
                g.start,
                g.type_params
                    .iter()
                    .cloned()
                    .zip(type_args.iter().copied())
                    .collect::<Vec<_>>(),
            )
        };
        let saved_pos = self.pos;
        let saved_subst = std::mem::replace(&mut self.subst, subst);
        let saved_pending = self.pending_struct_name.replace(mangled.clone());
        self.pos = start;
        self.in_progress.push(mangled.clone());
        let parsed = self.struct_decl();
        self.in_progress.pop();
        self.subst = saved_subst;
        self.pending_struct_name = saved_pending;
        self.pos = saved_pos;
        parsed?;
        self.structs
            .iter()
            .position(|d| d.name == mangled)
            .ok_or_else(|| self.err("generic struct instantiation produced no struct"))
    }
    /// Monomorphize one generic enum instantiation; returns the
    /// concrete enum index. Same arguments reuse; an enum
    /// containing itself (directly or through another generic
    /// type) is rejected, never infinitely expanded.
    fn instantiate_enum(&mut self, name: &str, type_args: &[Ty]) -> Result<usize, String> {
        let Some(template) = self.generic_enums.iter().position(|g| g.name == name) else {
            return Err(self.err(&format!("unknown generic enum '{name}'")));
        };
        if self.generic_enums[template].type_params.len() != type_args.len() {
            return Err(self.err(&format!(
                "generic enum '{name}' takes {} type argument(s), got {}",
                self.generic_enums[template].type_params.len(),
                type_args.len()
            )));
        }
        let spellings: Vec<String> = type_args.iter().map(|t| self.ty_spelling_named(*t)).collect();
        let mangled = format!("{name}<{}>", spellings.join(","));
        if let Some(i) = self.enums.iter().position(|d| d.name == mangled) {
            return Ok(i);
        }
        if self.in_progress.contains(&mangled) {
            return Err(self.err(&format!(
                "recursive generic enum '{name}' is not supported"
            )));
        }
        if self.in_progress.len() >= 64 {
            return Err(self.err("generic instantiation depth limit (64)"));
        }
        let (start, subst) = {
            let g = &self.generic_enums[template];
            (
                g.start,
                g.type_params
                    .iter()
                    .cloned()
                    .zip(type_args.iter().copied())
                    .collect::<Vec<_>>(),
            )
        };
        let saved_pos = self.pos;
        let saved_subst = std::mem::replace(&mut self.subst, subst);
        let saved_pending = self.pending_enum_name.replace(mangled.clone());
        self.pos = start;
        self.in_progress.push(mangled.clone());
        let parsed = self.enum_decl();
        self.in_progress.pop();
        self.subst = saved_subst;
        self.pending_enum_name = saved_pending;
        self.pos = saved_pos;
        parsed?;
        self.enums
            .iter()
            .position(|d| d.name == mangled)
            .ok_or_else(|| self.err("generic enum instantiation produced no enum"))
    }

    /// E90 type-argument inference. A type parameter is bound
    /// only by an exact-typed value in a direct parameter
    /// position: ਤਰਕ/ਲਿਖਤ/ਅੱਖਰ literals and ordinary (non-
    /// generic) struct/enum constructions have one exact type.
    /// Integer/float literals are context-typed (width would be
    /// a guess), variables and calls carry no syntactic proof,
    /// and wrapper positions (ਜੋੜਾ<T>, &T) do not bind: those
    /// uses stay explicit. Conflict or any unbound parameter
    /// rejects with the explicit form named.
    fn exact_ty(&self, e: &Expr) -> Option<Ty> {
        match e {
            Expr::Bool(_) => Some(Ty::Bool),
            Expr::Text(_) => Some(Ty::Text),
            Expr::Char(_) => Some(Ty::Char),
            Expr::StructLit(name, _) if !name.contains('<') => self
                .structs
                .iter()
                .position(|d| &d.name == name)
                .map(|i| Ty::Struct(i as u8)),
            Expr::Variant(name, _, _) if !name.contains('<') => self
                .enums
                .iter()
                .position(|d| &d.name == name)
                .map(|i| Ty::Enum(i as u8)),
            _ => None,
        }
    }
    /// Token text at an index, for template signature scans.
    fn tok_text(&self, i: usize) -> Option<&str> {
        match self.t.get(i).map(|t| &t.kind) {
            Some(Kind::Word(w) | Kind::Symbol(w)) => Some(w),
            _ => None,
        }
    }
    /// Split the token range [a, b) at top-level commas.
    fn split_top(&self, a: usize, b: usize) -> Vec<(usize, usize)> {
        let mut parts = Vec::new();
        let mut depth = 0isize;
        let mut start = a;
        for i in a..b {
            match self.tok_text(i) {
                Some("<" | "(" | "[" | "{") => depth += 1,
                Some(">" | ")" | "]" | "}") => depth -= 1,
                Some(">>") => depth -= 2,
                Some(",") if depth == 0 => {
                    parts.push((start, i));
                    start = i + 1;
                }
                _ => {}
            }
        }
        if start < b {
            parts.push((start, b));
        }
        parts
    }
    /// Direct-parameter index of a type token range: Some(k)
    /// when the range is exactly the k-th type parameter name.
    fn direct_param(&self, params: &[String], a: usize, b: usize) -> Option<usize> {
        if b - a == 1 {
            if let Some(w) = self.tok_text(a) {
                return params.iter().position(|p| p == w);
            }
        }
        None
    }
    /// Matching close token for the opener at index i.
    fn match_close(&self, i: usize) -> Option<usize> {
        let (open, close) = match self.tok_text(i)? {
            "(" => ("(", ")"),
            "{" => ("{", "}"),
            "<" => ("<", ">"),
            _ => return None,
        };
        let mut depth = 0isize;
        let mut j = i;
        while j < self.t.len() {
            match self.tok_text(j) {
                Some(x) if x == open => depth += 1,
                Some(x) if x == close => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(j);
                    }
                }
                Some(">>") if close == ">" => {
                    depth -= 2;
                    if depth <= 0 {
                        return Some(j);
                    }
                }
                _ => {}
            }
            j += 1;
        }
        None
    }
    /// Bind type parameters from (pattern, value) pairs.
    fn infer_bind(
        &self,
        name: &str,
        params: &[String],
        pairs: &[(Option<usize>, &Expr)],
    ) -> Result<Vec<Ty>, String> {
        let mut bound: Vec<Option<Ty>> = vec![None; params.len()];
        for (pattern, value) in pairs {
            if let (Some(k), Some(ty)) = (pattern, self.exact_ty(value)) {
                match bound[*k] {
                    None => bound[*k] = Some(ty),
                    Some(prev) if prev == ty => {}
                    Some(_) => {
                        return Err(self.err(&format!(
                            "cannot infer type arguments for '{name}': conflicting exact types for '{}'; write {name}<...> explicitly, never guessed",
                            params[*k]
                        )));
                    }
                }
            }
        }
        let mut out = Vec::new();
        for (k, slot) in bound.into_iter().enumerate() {
            match slot {
                Some(ty) => out.push(ty),
                None => {
                    return Err(self.err(&format!(
                        "cannot infer type argument '{}' for '{name}' from an exact-typed value; write {name}<...> explicitly, never guessed",
                        params[k]
                    )));
                }
            }
        }
        Ok(out)
    }
    /// Inference patterns for a generic function template: one
    /// entry per declared parameter, Some(k) when its declared
    /// type is exactly the k-th type parameter.
    fn fn_patterns(&self, template: usize) -> Vec<Option<usize>> {
        let g = &self.generic_fns[template];
        let mut i = g.start;
        // Skip to the parameter list '(' after ਨਾਂ<...>.
        while i < self.t.len() && self.tok_text(i) != Some("(") {
            i += 1;
        }
        let Some(close) = self.match_close(i) else {
            return Vec::new();
        };
        if close == i + 1 {
            return Vec::new();
        }
        self.split_top(i + 1, close)
            .into_iter()
            .map(|(a, b)| {
                let colon = (a..b).find(|&j| self.tok_text(j) == Some(":"));
                match colon {
                    Some(c) => self.direct_param(&g.type_params, c + 1, b),
                    None => None,
                }
            })
            .collect()
    }
    /// Inference patterns for a generic struct template: field
    /// name -> direct type-parameter index, if any.
    fn struct_patterns(&self, template: usize) -> Vec<(String, Option<usize>)> {
        let g = &self.generic_structs[template];
        let mut i = g.start;
        while i < self.t.len() && self.tok_text(i) != Some("{") {
            i += 1;
        }
        let Some(close) = self.match_close(i) else {
            return Vec::new();
        };
        if close == i + 1 {
            return Vec::new();
        }
        self.split_top(i + 1, close)
            .into_iter()
            .filter_map(|(a, b)| {
                let field = self.tok_text(a)?.to_string();
                let colon = (a..b).find(|&j| self.tok_text(j) == Some(":"))?;
                Some((field, self.direct_param(&g.type_params, colon + 1, b)))
            })
            .collect()
    }
    /// Inference pattern for one generic enum variant payload.
    fn enum_pattern(&self, template: usize, variant: &str) -> Option<Option<usize>> {
        let g = &self.generic_enums[template];
        let mut i = g.start;
        while i < self.t.len() && self.tok_text(i) != Some("{") {
            i += 1;
        }
        let close = self.match_close(i)?;
        if close == i + 1 {
            return None;
        }
        for (a, b) in self.split_top(i + 1, close) {
            if self.tok_text(a) == Some(variant) {
                if a + 1 < b && self.tok_text(a + 1) == Some("(") {
                    let pc = self.match_close(a + 1)?;
                    return Some(self.direct_param(&g.type_params, a + 2, pc));
                }
                return Some(None);
            }
        }
        None
    }
    /// At `::` in an expression: true when the shape is a
    /// qualified generic/ordinary type use (E91):
    /// `ਮੋਡ::ਨਾਂ<...>(` / `<...>{` / `<...>::`, bare
    /// `ਮੋਡ::ਨਾਂ{` construction, or `ਮੋਡ::ਨਾਂ::ਰੂਪ`.
    fn qualified_use_ahead(&self) -> bool {
        if self.tok_text(self.pos) != Some("::") {
            return false;
        }
        if !matches!(self.t.get(self.pos + 1).map(|t| &t.kind), Some(Kind::Word(_))) {
            return false;
        }
        match self.tok_text(self.pos + 2) {
            Some("{") | Some("::") => true,
            Some("<") => {
                let mut depth = 0isize;
                let mut i = self.pos + 2;
                while let Some(tok) = self.tok_text(i) {
                    match tok {
                        "<" => depth += 1,
                        ">" => {
                            depth -= 1;
                            if depth == 0 {
                                return matches!(
                                    self.tok_text(i + 1),
                                    Some("(") | Some("{") | Some("::")
                                );
                            }
                        }
                        ">>" => {
                            depth -= 2;
                            if depth <= 0 {
                                return matches!(
                                    self.tok_text(i + 1),
                                    Some("(") | Some("{") | Some("::")
                                );
                            }
                        }
                        ";" | "}" => return false,
                        _ => {}
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }
    fn extern_decl(&mut self) -> Result<Function, String> {
        // ਬਾਹਰੀ canonical, ਬਾਹਰਲਾ dialect alias (PROPOSED, v0.5-20).
        if !self.eat("ਬਾਹਰੀ") && !self.eat("ਬਾਹਰਲਾ") {
            return Err(self.err("expected ਬਾਹਰੀ"));
        }
        self.need("ਕੰਮ")?;
        let first = self.name()?;
        let name = if self.eat("::") {
            format!("{first}::{}", self.name()?)
        } else {
            first
        };
        self.need("(")?;
        let mut params = Vec::new();
        if !self.at(")") {
            loop {
                let n = self.name()?;
                self.need(":")?;
                params.push((n, self.ty()?));
                if !self.eat(",") {
                    break;
                }
            }
        }
        self.need(")")?;
        let result = if self.eat("->") { self.ty()? } else { Ty::Unit };
        self.need(";")?;
        Ok(Function {
            name,
            public: true,
            interrupt: false,
            drop_for: None,
            extern_decl: true,
            params,
            result,
            body: Vec::new(),
        })
    }
    fn drop_decl(&mut self) -> Result<Function, String> {
        // ਸਫਾਈ canonical, ਛੱਡੋ dialect alias (PROPOSED, v0.4-16).
        if !self.eat("ਸਫਾਈ") && !self.eat("ਛੱਡੋ") {
            return Err(self.err("expected ਸਫਾਈ"));
        }
        self.need("ਕੰਮ")?;
        let name = self.name()?;
        let Some(index) = self.structs.iter().position(|d| d.name == name) else {
            return Err(self.err(&format!(
                "ਸਫਾਈ for unknown struct '{name}': declare the ਬਣਤਰ first"
            )));
        };
        if self.structs[index].has_drop {
            return Err(self.err(&format!("duplicate ਸਫਾਈ destructor for '{name}'")));
        }
        self.need("(")?;
        let param = self.name()?;
        self.need(":")?;
        let ty = self.ty()?;
        if ty != Ty::Struct(index as u8) {
            return Err(self.err(&format!("ਸਫਾਈ parameter must have type {name}")));
        }
        self.need(")")?;
        if self.at("->") {
            return Err(self.err("ਸਫਾਈ destructor returns nothing (ਖਾਲੀ)"));
        }
        let body = self.block(0)?;
        self.structs[index].has_drop = true;
        Ok(Function {
            name: format!("ਸਫਾਈ::{name}"),
            public: false,
            interrupt: false,
            drop_for: Some(index as u8),
            extern_decl: false,
            params: vec![(param, ty)],
            result: Ty::Unit,
            body,
        })
    }
    fn block(&mut self, depth: usize) -> Result<Vec<Stmt>, String> {
        if depth > 256 {
            return Err(self.err("block nesting limit"));
        }
        self.need("{")?;
        let mut b = Vec::new();
        while !self.eat("}") {
            if self.peek().is_none() {
                return Err(self.err("unterminated block"));
            }
            b.push(self.stmt(depth)?);
        }
        Ok(b)
    }
    fn stmt(&mut self, d: usize) -> Result<Stmt, String> {
        if self.eat("ਅਸੁਰੱਖਿਅਤ") {
            return Ok(Stmt::Unsafe(self.block(d + 1)?));
        }
        let mutable = self.eat("ਬਦਲ");
        if mutable || self.eat("ਰੱਖ") {
            let (n, span) = self.name_span()?;
            let ty = if self.eat(":") {
                Some(self.ty()?)
            } else {
                None
            };
            self.need("=")?;
            let e = self.expr(0, 0)?;
            self.need(";")?;
            return Ok(Stmt::Bind(mutable, n, ty, e, span));
        }
        let return_span = self.t.get(self.pos).map_or(self.end, |t| t.start);
        if self.eat("ਵਾਪਸ") {
            let e = if self.at(";") {
                None
            } else {
                Some(self.expr(0, 0)?)
            };
            self.need(";")?;
            return Ok(Stmt::Return(e, return_span));
        }
        if self.eat("ਜੇ") {
            let e = self.expr(0, 0)?;
            let a = self.block(d + 1)?;
            let b = if self.eat("ਨਹੀਂਤਾਂ") {
                // Else-if chain (self-hosting shortcut gap): ਨਹੀਂਤਾਂ ਜੇ
                // desugars to a nested if in the else branch, same AST
                // and checker/codegen as the nested-brace form.
                if self.at("ਜੇ") {
                    vec![self.stmt(d + 1)?]
                } else {
                    self.block(d + 1)?
                }
            } else {
                Vec::new()
            };
            return Ok(Stmt::If(e, a, b));
        }
        if self.eat("ਮਿਲਾਨ") || self.eat("ਚੁਣੋ") {
            // ਮਿਲਾਨ canonical, ਚੁਣੋ dialect alias (ਮੇਲ is an ordinary
            // word: kernel/shell.nirmal names a variable ਮੇਲ). Exhaustive: every
            // variant exactly once (checked), no wildcard yet.
            let scrutinee = self.expr(0, 0)?;
            self.need("{")?;
            let mut arms = Vec::new();
            while !self.eat("}") {
                let variant = self.name()?;
                let binding = if self.eat("(") {
                    let bound = self.name()?;
                    self.need(")")?;
                    Some(bound)
                } else {
                    None
                };
                self.need("=>")?;
                let body = self.block(d + 1)?;
                arms.push((variant, binding, body));
            }
            if arms.is_empty() {
                return Err(self.err("ਮਿਲਾਨ needs at least one arm"));
            }
            return Ok(Stmt::Match(scrutinee, arms));
        }
        if self.eat("ਜਦਤੱਕ") {
            let e = self.expr(0, 0)?;
            return Ok(Stmt::While(e, self.block(d + 1)?));
        }
        if self.eat("ਰੋਕ") {
            self.need(";")?;
            return Ok(Stmt::Break);
        }
        if self.eat("ਜਾਰੀ") {
            self.need(";")?;
            return Ok(Stmt::Continue);
        }
        // Parse the target once, including any nested index expressions.
        let bare = matches!(self.peek(), Some(Kind::Word(_)));
        let e = self.expr(0, 0)?;
        let stmt = if self.at("=")
            && matches!(e, Expr::Field(ref base, _) if matches!(**base, Expr::Name(..)))
        {
            self.pos += 1;
            match e {
                Expr::Field(base, field) => match *base {
                    Expr::Name(name, _) => Stmt::FieldAssign(name, field, self.expr(0, 0)?),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }
        } else if self.at("=")
            && matches!(e, Expr::Unary(ref o, ref a) if o == "*" && matches!(**a, Expr::Name(..)))
        {
            self.pos += 1;
            match e {
                Expr::Unary(_, arg) => match *arg {
                    Expr::Name(name, _) => Stmt::DerefAssign(name, self.expr(0, 0)?),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }
        } else if bare && self.eat("=") {
            match e {
                Expr::Name(name, span) => Stmt::Assign(name, self.expr(0, 0)?, span),
                Expr::Index(name, index, span) => Stmt::Store(name, *index, self.expr(0, 0)?, span),
                _ => return Err(self.err("invalid assignment target")),
            }
        } else {
            Stmt::Eval(e)
        };
        self.need(";")?;
        Ok(stmt)
    }
    /// Closure construction (v0.12-39, two captures
    /// v0.12-42, spelling PROPOSED):
    /// ਬੰਦਕੰਮ(worker, captures...) pairs a bare named
    /// worker with one or two by-value captures; the
    /// anonymous literal
    /// ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { body }
    /// lifts the body to a top-level worker whose first
    /// parameters are the explicit captures in order.
    /// Capture list is explicit and one or two entries;
    /// borrow capture, implicit capture and three or more
    /// captures are rejected, never guessed. The pair
    /// form parses any capture-expression count and the
    /// checker rejects a count that disagrees with the
    /// contextual closure type.
    fn closure_expr(&mut self, d: usize) -> Result<(Expr, usize), String> {
        let span = self.t.get(self.pos).map_or(self.end, |t| t.start);
        self.need("ਬੰਦਕੰਮ")?;
        if self.eat("(") {
            let worker = self.name()?;
            let mut captures = Vec::new();
            let mut h = 0;
            while self.eat(",") {
                let (capture, ch) = self.expression(0, d + 1)?;
                captures.push(capture);
                h = h.max(ch);
            }
            self.need(")")?;
            return Ok((Expr::ClosurePair(worker, captures, span), h + 1));
        }
        self.need("[")?;
        let mut capture_list: Vec<(String, Ty, usize)> = Vec::new();
        loop {
            let (capture_name, capture_span) = self.name_span()?;
            self.need(":")?;
            let capture_ty = self.ty()?;
            capture_list.push((capture_name, capture_ty, capture_span));
            if !self.eat(",") {
                break;
            }
        }
        self.need("]")?;
        self.need("(")?;
        let mut params: Vec<(String, Ty)> = Vec::new();
        if !self.at(")") {
            loop {
                let n = self.name()?;
                self.need(":")?;
                params.push((n, self.ty()?));
                if !self.eat(",") {
                    break;
                }
            }
        }
        self.need(")")?;
        let result = if self.eat("->") { self.ty()? } else { Ty::Unit };
        let param_tys: Vec<Ty> = params.iter().map(|(_, t)| *t).collect();
        let capture_tys: Vec<Ty> = capture_list.iter().map(|(_, t, _)| *t).collect();
        if Ty::closure(&capture_tys, &param_tys, result).is_none() {
            return Err(self.err(
                "closure literal must capture one or two ਪੂਰਨ੩੨/ਲਿਖਤ by value with scalar params (captures+params <=6) and scalar/unit result in this subset (v0.12-42)",
            ));
        }
        if capture_list
            .iter()
            .enumerate()
            .any(|(i, (n, _, _))| capture_list[..i].iter().any(|(m, _, _)| m == n))
            || params
                .iter()
                .any(|(n, _)| capture_list.iter().any(|(m, _, _)| m == n))
            || params
                .iter()
                .enumerate()
                .any(|(i, (n, _))| params[..i].iter().any(|(m, _)| m == n))
        {
            return Err(self.err("duplicate closure capture/parameter name"));
        }
        self.closure_count += 1;
        if self.closure_count > 256 {
            return Err(self.err("closure literal limit (256)"));
        }
        self.closure_nesting += 1;
        if self.closure_nesting > 32 {
            self.closure_nesting -= 1;
            return Err(self.err("closure literal nesting limit (32)"));
        }
        let body = self.block(0);
        self.closure_nesting -= 1;
        let body = body?;
        // Unspellable lifted name; the substitution spellings
        // keep one literal span distinct per generic
        // instantiation that re-parses it.
        let mut lifted = format!("ਬੰਦਕੰਮ#{span}");
        if !self.subst.is_empty() {
            let args: Vec<String> = self
                .subst
                .iter()
                .map(|(_, ty)| self.ty_spelling_named(*ty))
                .collect();
            lifted = format!("{lifted}<{}>", args.join(","));
        }
        let mut worker_params: Vec<(String, Ty)> = capture_list
            .iter()
            .map(|(n, t, _)| (n.clone(), *t))
            .collect();
        worker_params.extend(params);
        self.instantiations.push(Function {
            name: lifted.clone(),
            public: false,
            interrupt: false,
            drop_for: None,
            extern_decl: false,
            params: worker_params,
            result,
            body,
        });
        Ok((
            Expr::ClosurePair(
                lifted,
                capture_list
                    .into_iter()
                    .map(|(n, _, s)| Expr::Name(n, s))
                    .collect(),
                span,
            ),
            1,
        ))
    }
    fn expr(&mut self, min: u8, d: usize) -> Result<Expr, String> {
        self.expression(min, d).map(|(expr, _)| expr)
    }
    // Limit both parser recursion and the height of the resulting tree.
    // Left-associative chains inside parentheses compound the two depths.
    fn expression(&mut self, min: u8, d: usize) -> Result<(Expr, usize), String> {
        if d > 256 {
            return Err(self.err("expression nesting limit"));
        }
        let mut height = 0;
        let mut lhs = if self.eat("&") {
            let exclusive = self.eat("ਬਦਲ");
            let reborrow = self.eat("*");
            let name = self.name()?;
            height = 1;
            Expr::Borrow(name, exclusive, reborrow)
        } else if self.eat("*") {
            let (arg, h) = self.expression(110, d + 1)?;
            height = h + 1;
            Expr::Unary("*".into(), Box::new(arg))
        } else if self.eat("-") {
            let (arg, h) = self.expression(110, d + 1)?;
            height = h + 1;
            Expr::Unary("-".into(), Box::new(arg))
        } else if self.eat("~") {
            let (arg, h) = self.expression(110, d + 1)?;
            height = h + 1;
            Expr::Unary("~".into(), Box::new(arg))
        } else if self.eat("!") {
            let (arg, h) = self.expression(110, d + 1)?;
            height = h + 1;
            Expr::Unary("!".into(), Box::new(arg))
        } else if self.eat("(") {
            let (e, h) = self.expression(0, d + 1)?;
            height = h;
            self.need(")")?;
            e
        } else if self.eat("ਖਾਲੀਪਤਾ") {
            Expr::NullPtr
        } else if self.eat("ਸੱਚ") {
            Expr::Bool(true)
        } else if self.eat("ਝੂਠ") {
            Expr::Bool(false)
        } else if let Some(Kind::Number(n)) = self.peek() {
            let n = *n;
            self.pos += 1;
            Expr::Int(n)
        } else if let Some(Kind::Float(bits)) = self.peek() {
            let bits = *bits;
            self.pos += 1;
            Expr::Float(bits)
        } else if let Some(Kind::Char(c)) = self.peek() {
            let c = *c;
            self.pos += 1;
            Expr::Char(c)
        } else if let Some(Kind::Text(text)) = self.peek() {
            let text = text.clone();
            self.pos += 1;
            Expr::Text(text)
        } else if self.at("ਬੰਦਕੰਮ") {
            let (e, h) = self.closure_expr(d)?;
            height = h;
            e
        } else {
            // Intrinsic names (ਜਾਂਚਬਦਲੀ, v0.6 hardware) and atomic
            // order names are reserved so users cannot declare
            // them, but they parse here: intrinsics as calls,
            // orders as bare names the checker validates.
            let span = self.t.get(self.pos).map_or(self.end, |t| t.start);
            let n = if matches!(
                self.peek(),
                Some(Kind::Word(w)) if matches!(
                    w.as_str(),
                    "ਜਾਂਚਬਦਲੀ" | "ਪਰਖਬਦਲੀ"
                        | "ਅਸਥਿਰਪੜ੍ਹੋ" | "ਅਸਥਿਰਪੜ੍ਹ" | "ਅਸਥਿਰਲਿਖੋ" | "ਅਸਥਿਰਲਿਖ"
                        | "ਪਰਮਾਣੂਪੜ੍ਹੋ" | "ਪਰਮਾਣੂਪੜ੍ਹ" | "ਪਰਮਾਣੂਲਿਖੋ" | "ਪਰਮਾਣੂਲਿਖ"
                        | "ਪਰਮਾਣੂਵਧਾਓ" | "ਪਰਮਾਣੂਵਧਾ"
                        | "ਪਰਮਾਣੂਬਦਲੋ" | "ਪਰਮਾਣੂਬਦਲ"
                        | "ਪਰਮਾਣੂਘਟਾਓ" | "ਪਰਮਾਣੂਘਟਾ"
                        | "ਪਰਮਾਣੂਬਿੱਟਅਤੇ" | "ਪਰਮਾਣੂਅਤੇ"
                        | "ਪਰਮਾਣੂਬਿੱਟਜਾਂ" | "ਪਰਮਾਣੂਜਾਂ"
                        | "ਪਰਮਾਣੂਬਿੱਟਵੱਖ" | "ਪਰਮਾਣੂਵੱਖ"
                        | "ਪਰਮਾਣੂਬਿੱਟਨਾਂ" | "ਪਰਮਾਣੂਨਾਂਅਤੇ"
                        | "ਪਰਮਾਣੂਘੱਟੋਘੱਟ" | "ਪਰਮਾਣੂਛੋਟਾ"
                        | "ਪਰਮਾਣੂਵੱਧੋਵੱਧ" | "ਪਰਮਾਣੂਵੱਡਾ"
                        | "ਪਰਮਾਣੂਤੁਲਨਾਬਦਲੋ" | "ਪਰਮਾਣੂਤੁਲਨਾਬਦਲ"
                        | "ਪਰਮਾਣੂਕਮਜ਼ੋਰਤੁਲਨਾਬਦਲੋ" | "ਪਰਮਾਣੂਕਮਜ਼ੋਰਤੁਲਨਾਬਦਲ"
                        | "ਧਾਗਾਚਲਾਓ" | "ਕੰਮਚਲਾਓ" | "ਧਾਗਾਉਡੀਕੋ" | "ਧਾਗਾਉਡੀਕ"
                        | "ਡੀਐਮਏਸੌਂਪੋ" | "ਯੰਤਰਸੌਂਪੋ" | "ਡੀਐਮਏਮੁਕੰਮਲ" | "ਯੰਤਰਮੁਕੰਮਲ"
                        | "ਅੜਿੱਕਾ" | "ਰੁਕਾਵਟ"
                        | "ਢਿੱਲਾ" | "ਨਰਮ" | "ਗ੍ਰਹਿਣ" | "ਫੜ" | "ਰਿਹਾਈ" | "ਮੁਕਤ"
                        | "ਗ੍ਰਹਿਣਛੱਡ" | "ਕ੍ਰਮਬੱਧ" | "ਪੱਕਾ"
                )
            ) {
                let n = match self.peek() {
                    Some(Kind::Word(w)) => w.clone(),
                    _ => unreachable!(),
                };
                self.pos += 1;
                n
            } else {
                self.name()?
            };
            if self.at("<") && self.generic_enums.iter().any(|g| g.name == n) {
                // Generic enum construction ਨਾਂ<ਕਿਸਮ, ...>::ਰੂਪ(...).
                self.pos += 1;
                let mut type_args = Vec::new();
                loop {
                    type_args.push(self.ty()?);
                    if !self.eat(",") {
                        break;
                    }
                }
                self.need_gt()?;
                let index = self.instantiate_enum(&n, &type_args)?;
                let mangled = self.enums[index].name.clone();
                self.need("::")?;
                let variant = self.name()?;
                if self.eat("(") {
                    let (arg, h) = self.expression(0, d + 1)?;
                    height = height.max(h + 1);
                    self.need(")")?;
                    Expr::Variant(mangled, variant, Some(Box::new(arg)))
                } else {
                    Expr::Variant(mangled, variant, None)
                }
            } else if self.at("::") && self.generic_enums.iter().any(|g| g.name == n) {
                // Bare generic enum construction (E90): infer
                // type arguments from the exact-typed payload,
                // or reject naming the explicit form.
                self.pos += 1;
                let variant = self.name()?;
                let template = self
                    .generic_enums
                    .iter()
                    .position(|g| g.name == n)
                    .unwrap();
                let pattern = self.enum_pattern(template, &variant);
                let arg = if self.eat("(") {
                    let (arg, h) = self.expression(0, d + 1)?;
                    height = height.max(h + 1);
                    self.need(")")?;
                    Some(arg)
                } else {
                    None
                };
                let pairs: Vec<(Option<usize>, &Expr)> = match (&pattern, &arg) {
                    (Some(p), Some(a)) => vec![(*p, a)],
                    _ => Vec::new(),
                };
                let params = self.generic_enums[template].type_params.clone();
                let type_args = self.infer_bind(&n, &params, &pairs)?;
                let index = self.instantiate_enum(&n, &type_args)?;
                let mangled = self.enums[index].name.clone();
                Expr::Variant(mangled, variant, arg.map(Box::new))
            } else if self.at("<")
                && self.generic_structs.iter().any(|g| g.name == n)
            {
                // Generic struct construction ਨਾਂ<ਕਿਸਮ, ...> { ... }.
                self.pos += 1;
                let mut type_args = Vec::new();
                loop {
                    type_args.push(self.ty()?);
                    if !self.eat(",") {
                        break;
                    }
                }
                self.need_gt()?;
                let index = self.instantiate_struct(&n, &type_args)?;
                let mangled = self.structs[index].name.clone();
                self.need("{")?;
                let mut inits = Vec::new();
                while !self.eat("}") {
                    let field = self.name()?;
                    self.need(":")?;
                    let (value, h) = self.expression(0, d + 1)?;
                    height = height.max(h + 1);
                    inits.push((field, value));
                    if !self.eat(",") {
                        self.need("}")?;
                        break;
                    }
                }
                Expr::StructLit(mangled, inits)
            } else if self.at("<")
                && self.generic_fns.iter().any(|g| g.name == n)
                && self.generic_call_ahead()
            {
                // Explicit generic call ਨਾਂ<ਕਿਸਮ, ...>(args) (C11):
                // monomorphize now, call the concrete function.
                self.pos += 1;
                let mut type_args = Vec::new();
                loop {
                    type_args.push(self.ty()?);
                    if !self.eat(",") {
                        break;
                    }
                }
                self.need_gt()?;
                let mangled = self.instantiate(&n, &type_args)?;
                self.need("(")?;
                let mut a = Vec::new();
                if !self.at(")") {
                    loop {
                        let (arg, h) = self.expression(0, d + 1)?;
                        height = height.max(h + 1);
                        a.push(arg);
                        if !self.eat(",") {
                            break;
                        }
                    }
                }
                self.need(")")?;
                Expr::Call(mangled, a, span)
            } else if self.at("{")
                && self.generic_structs.iter().any(|g| g.name == n)
            {
                // Bare generic struct construction (E90): infer
                // type arguments from exact-typed field values,
                // or reject naming the explicit form.
                self.pos += 1;
                let mut inits = Vec::new();
                while !self.eat("}") {
                    let field = self.name()?;
                    self.need(":")?;
                    let (value, h) = self.expression(0, d + 1)?;
                    height = height.max(h + 1);
                    inits.push((field, value));
                    if !self.eat(",") {
                        self.need("}")?;
                        break;
                    }
                }
                let template = self
                    .generic_structs
                    .iter()
                    .position(|g| g.name == n)
                    .unwrap();
                let patterns = self.struct_patterns(template);
                let pairs: Vec<(Option<usize>, &Expr)> = inits
                    .iter()
                    .map(|(field, value)| {
                        let pattern = patterns
                            .iter()
                            .find(|(f, _)| f == field)
                            .and_then(|(_, p)| *p);
                        (pattern, value)
                    })
                    .collect();
                let params = self.generic_structs[template].type_params.clone();
                let type_args = self.infer_bind(&n, &params, &pairs)?;
                let index = self.instantiate_struct(&n, &type_args)?;
                let mangled = self.structs[index].name.clone();
                Expr::StructLit(mangled, inits)
            } else if self.at("(") && self.generic_fns.iter().any(|g| g.name == n) {
                // Bare generic call (E90): infer type arguments
                // from exact-typed arguments, or reject naming
                // the explicit form. Never guessed.
                self.pos += 1;
                let mut a = Vec::new();
                if !self.at(")") {
                    loop {
                        let (arg, h) = self.expression(0, d + 1)?;
                        height = height.max(h + 1);
                        a.push(arg);
                        if !self.eat(",") {
                            break;
                        }
                    }
                }
                self.need(")")?;
                let template = self
                    .generic_fns
                    .iter()
                    .position(|g| g.name == n)
                    .unwrap();
                let patterns = self.fn_patterns(template);
                if patterns.len() != a.len() {
                    return Err(self.err(&format!(
                        "generic function '{n}' takes {} argument(s), got {}",
                        patterns.len(),
                        a.len()
                    )));
                }
                let pairs: Vec<(Option<usize>, &Expr)> =
                    patterns.into_iter().zip(a.iter()).collect();
                let params = self.generic_fns[template].type_params.clone();
                let type_args = self.infer_bind(&n, &params, &pairs)?;
                let mangled = self.instantiate(&n, &type_args)?;
                Expr::Call(mangled, a, span)
            } else if matches!(n.as_str(), "ਆਕਾਰ" | "ਮਾਪ" | "ਸਥਿਤੀ" | "ਥਾਂ") && self.at("(")
            {
                // Layout query (PROPOSED): ਆਕਾਰ(ਕਿਸਮ) /
                // ਸਥਿਤੀ(ਕਿਸਮ, ਖੇਤਰ). The argument parses as a
                // type, so scalars, ਲਿਖਤ, plain/generic structs
                // and a substituted generic parameter T all
                // work; an unknown name is an unsupported type,
                // never guessed.
                self.pos += 1;
                let target = self.ty()?;
                if matches!(n.as_str(), "ਆਕਾਰ" | "ਮਾਪ") {
                    self.need(")")?;
                    Expr::LayoutSize(target)
                } else {
                    self.need(",")?;
                    let field = self.name()?;
                    self.need(")")?;
                    Expr::LayoutOffset(target, field)
                }
            } else if self.qualified_use_ahead() {
                // Qualified cross-module generic/ordinary use
                // (E91): ਮੋਡ::ਨਾਂ<ਕਿਸਮ>(args) call,
                // ਮੋਡ::ਨਾਂ<ਕਿਸਮ> { ... } / bare ਮੋਡ::ਨਾਂ { ... }
                // construction, ਮੋਡ::ਨਾਂ<ਕਿਸਮ>::ਰੂਪ(x) / bare
                // ਮੋਡ::ਨਾਂ::ਰੂਪ(x). Placeholder names carry the
                // type arguments to the linker; bare forms are
                // inferred there from exact-typed values (E90),
                // never guessed.
                self.pos += 1;
                let name2 = self.name()?;
                if self.at("<") {
                    let args = self.type_arg_spellings(0)?;
                    let joined = args.join(",");
                    if self.at("(") {
                        self.pos += 1;
                        let mut a = Vec::new();
                        if !self.at(")") {
                            loop {
                                let (arg, h) = self.expression(0, d + 1)?;
                                height = height.max(h + 1);
                                a.push(arg);
                                if !self.eat(",") {
                                    break;
                                }
                            }
                        }
                        self.need(")")?;
                        self.qualified_uses = true;
                        Expr::QualifiedCall(n, format!("{name2}<{joined}>"), a, span)
                    } else if self.eat("::") {
                        let full = format!("{n}::{name2}<{joined}>");
                        self.placeholder_enum(&full);
                        let variant = self.name()?;
                        if self.eat("(") {
                            let (arg, h) = self.expression(0, d + 1)?;
                            height = height.max(h + 1);
                            self.need(")")?;
                            Expr::Variant(full, variant, Some(Box::new(arg)))
                        } else {
                            Expr::Variant(full, variant, None)
                        }
                    } else {
                        let full = format!("{n}::{name2}<{joined}>");
                        self.placeholder_struct(&full)?;
                        self.need("{")?;
                        let mut inits = Vec::new();
                        while !self.eat("}") {
                            let field = self.name()?;
                            self.need(":")?;
                            let (value, h) = self.expression(0, d + 1)?;
                            height = height.max(h + 1);
                            inits.push((field, value));
                            if !self.eat(",") {
                                self.need("}")?;
                                break;
                            }
                        }
                        Expr::StructLit(full, inits)
                    }
                } else if self.at("{") {
                    let full = format!("{n}::{name2}");
                    self.placeholder_struct(&full)?;
                    self.pos += 1;
                    let mut inits = Vec::new();
                    while !self.eat("}") {
                        let field = self.name()?;
                        self.need(":")?;
                        let (value, h) = self.expression(0, d + 1)?;
                        height = height.max(h + 1);
                        inits.push((field, value));
                        if !self.eat(",") {
                            self.need("}")?;
                            break;
                        }
                    }
                    Expr::StructLit(full, inits)
                } else {
                    // ਮੋਡ::ਨਾਂ::ਰੂਪ — bare qualified enum.
                    let full = format!("{n}::{name2}");
                    self.placeholder_enum(&full);
                    self.need("::")?;
                    let variant = self.name()?;
                    if self.eat("(") {
                        let (arg, h) = self.expression(0, d + 1)?;
                        height = height.max(h + 1);
                        self.need(")")?;
                        Expr::Variant(full, variant, Some(Box::new(arg)))
                    } else {
                        Expr::Variant(full, variant, None)
                    }
                }
            } else if self.eat("::") {
                let variant = self.name()?;
                if self.eat("(") {
                    let mut a = Vec::new();
                    if !self.at(")") {
                        loop {
                            let (arg, h) = self.expression(0, d + 1)?;
                            height = height.max(h + 1);
                            a.push(arg);
                            if !self.eat(",") {
                                break;
                            }
                        }
                    }
                    self.need(")")?;
                    if a.len() == 1 {
                        Expr::Variant(n, variant, Some(Box::new(a.pop().unwrap())))
                    } else {
                        Expr::QualifiedCall(n, variant, a, span)
                    }
                } else {
                    Expr::Variant(n, variant, None)
                }
            } else if self.at("{") && self.structs.iter().any(|d| d.name == n) {
                self.pos += 1;
                let mut inits = Vec::new();
                while !self.eat("}") {
                    let field = self.name()?;
                    self.need(":")?;
                    let (value, h) = self.expression(0, d + 1)?;
                    height = height.max(h + 1);
                    inits.push((field, value));
                    if !self.eat(",") {
                        self.need("}")?;
                        break;
                    }
                }
                Expr::StructLit(n, inits)
            } else if self.eat("(") {
                let mut a = Vec::new();
                if !self.at(")") {
                    loop {
                        let (arg, h) = self.expression(0, d + 1)?;
                        height = height.max(h + 1);
                        a.push(arg);
                        if !self.eat(",") {
                            break;
                        }
                    }
                }
                self.need(")")?;
                Expr::Call(n, a, span)
            } else if self.eat("[") {
                let (index, h) = self.expression(0, d + 1)?;
                height = h + 1;
                self.need("]")?;
                Expr::Index(n, Box::new(index), span)
            } else {
                Expr::Name(n, span)
            }
        };
        while self.eat(".") {
            let field = self.name()?;
            height += 1;
            if height > 256 {
                return Err(self.err("expression height limit"));
            }
            lhs = Expr::Field(Box::new(lhs), field);
        }
        let mut compared = false;
        if height > 256 {
            return Err(self.err("expression height limit"));
        }
        while let Some(Kind::Symbol(s)) = self.peek() {
            let p = match s.as_str() {
                // Bitwise precedence is explicit and unlike C:
                // & ^ | bind tighter than comparisons, shifts
                // tighter than addition (PROPOSED, v0.3).
                "||" => 10,
                "&&" => 20,
                "==" | "!=" => 30,
                "<" | "<=" | ">" | ">=" => 40,
                "|" => 50,
                "^" => 60,
                "&" => 70,
                "+" | "-" => 80,
                "<<" | ">>" => 90,
                "*" | "/" | "%" => 100,
                _ => break,
            };
            let op = s.clone();
            if p < min {
                break;
            }
            if p == 40 {
                if compared {
                    return Err(self.err("chained comparison"));
                }
                compared = true
            }
            self.pos += 1;
            let (rhs, h) = self.expression(p + 1, d + 1)?;
            height = height.max(h) + 1;
            if height > 256 {
                return Err(self.err("expression height limit"));
            }
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok((lhs, height))
    }
}
pub fn parse(source: &str) -> Result<Vec<Function>, String> {
    let module = parse_module(source)?;
    if !module.storage.is_empty() {
        return Err("module storage requires explicit single-core mode".into());
    }
    if !module.structs.is_empty() {
        return Err("struct declarations require parse_module".into());
    }
    if !module.enums.is_empty() {
        return Err("enum declarations require parse_module".into());
    }
    Ok(module.functions)
}
pub fn parse_module(source: &str) -> Result<Module, String> {
    parse_module_seeded(source, Vec::new(), Vec::new(), &[])
}
/// Re-parse a defining module for cross-module generic
/// instantiation (E91): seed declarations are nominal types
/// from other modules usable as type arguments; requests are
/// (kind, template name, type-argument spellings) to
/// monomorphize in this module's own context, so the template
/// body resolves its own module's names exactly as a local
/// instantiation would.
pub fn parse_module_seeded(
    source: &str,
    seed_structs: Vec<StructDecl>,
    seed_enums: Vec<EnumDecl>,
    requests: &[(u8, String, Vec<String>)],
) -> Result<Module, String> {
    let mut p = Parser {
        t: lex(source)?,
        pos: 0,
        end: source.len(),
        structs: seed_structs,
        enums: seed_enums,
        generic_fns: Vec::new(),
        generic_structs: Vec::new(),
        generic_enums: Vec::new(),
        pending_struct_name: None,
        pending_enum_name: None,
        instantiations: Vec::new(),
        subst: Vec::new(),
        in_progress: Vec::new(),
        fn_names: Vec::new(),
        qualified_uses: false,
        closure_nesting: 0,
        closure_count: 0,
    };
    let mut storage = Vec::new();
    let mut functions = Vec::new();
    // ਮੋਡੀਊਲ canonical, ਇਕਾਈ dialect alias; ਵਰਤ canonical,
    // ਲਿਆਓ alias; ਜਨਤਕ canonical, ਸਾਂਝਾ alias — same canonical
    // meaning per the dialect alias layer. Syntax PROPOSED (v0.5).
    let mut name = None;
    let mut imports = Vec::new();
    if p.eat("ਮੋਡੀਊਲ") || p.eat("ਇਕਾਈ") {
        name = Some(p.name()?);
        p.need(";")?;
    }
    while p.eat("ਵਰਤ") || p.eat("ਲਿਆਓ") {
        imports.push(p.name()?);
        p.need(";")?;
    }
    while p.peek().is_some() {
        if p.at("ਅਸੁਰੱਖਿਅਤ") {
            storage.push(p.storage()?);
        } else if p.at("ਬਣਤਰ") || p.at("ਢਾਂਚਾ") || p.at("ਸੀਬਣਤਰ") || p.at("ਸੀਢਾਂਚਾ")
        {
            p.struct_decl()?;
        } else if p.at("ਚੋਣ") || p.at("ਚੁਣਾਅ") {
            p.enum_decl()?;
        } else if p.at("ਬਾਹਰੀ") || p.at("ਬਾਹਰਲਾ") {
            functions.push(p.extern_decl()?);
        } else if p.at("ਸਫਾਈ") || p.at("ਛੱਡੋ") {
            functions.push(p.drop_decl()?);
        } else {
            let public = p.eat("ਜਨਤਕ") || p.eat("ਸਾਂਝਾ");
            // ਰੁਕਾਵਟ canonical, ਵਿਘਨ dialect alias (PROPOSED, v0.6-15).
            let interrupt = p.eat("ਰੁਕਾਵਟ") || p.eat("ਵਿਘਨ");
            if let Some(function) = p.function(public, interrupt)? {
                functions.push(function);
            }
        }
    }
    // Cross-module instantiation requests (E91): parse each
    // type-argument spelling in this module's context (seeded
    // nominal types included), then monomorphize.
    for (kind, template, spellings) in requests {
        let mut type_args = Vec::new();
        for spelling in spellings {
            let saved_t = std::mem::replace(&mut p.t, lex(spelling)?);
            let saved_pos = p.pos;
            let saved_end = p.end;
            p.pos = 0;
            p.end = spelling.len();
            let parsed = p.ty();
            let trailing = p.peek().is_some();
            p.t = saved_t;
            p.pos = saved_pos;
            p.end = saved_end;
            let ty = parsed.map_err(|e| {
                format!("cross-module generic '{template}': bad type argument '{spelling}': {e}")
            })?;
            if trailing {
                return Err(format!(
                    "cross-module generic '{template}': bad type argument '{spelling}'"
                ));
            }
            type_args.push(ty);
        }
        match kind {
            0 => {
                p.instantiate(template, &type_args)?;
            }
            1 => {
                p.instantiate_struct(template, &type_args)?;
            }
            _ => {
                p.instantiate_enum(template, &type_args)?;
            }
        }
    }
    // Template metadata for the linker (E91).
    let mut generic_templates = Vec::new();
    for (i, g) in p.generic_fns.iter().enumerate() {
        let patterns = p.fn_patterns(i);
        // Parameter names, for pattern arity checks.
        let mut names = Vec::new();
        let mut j = g.start;
        while j < p.t.len() && p.tok_text(j) != Some("(") {
            j += 1;
        }
        if let Some(close) = p.match_close(j) {
            if close > j + 1 {
                for (a, _) in p.split_top(j + 1, close) {
                    names.push(p.tok_text(a).unwrap_or("").to_owned());
                }
            }
        }
        generic_templates.push(GenericTemplate {
            name: g.name.clone(),
            public: g.public,
            kind: 0,
            type_params: g.type_params.clone(),
            patterns: names.into_iter().zip(patterns).collect(),
        });
    }
    for (i, g) in p.generic_structs.iter().enumerate() {
        generic_templates.push(GenericTemplate {
            name: g.name.clone(),
            public: true,
            kind: 1,
            type_params: g.type_params.clone(),
            patterns: p.struct_patterns(i),
        });
    }
    for (i, g) in p.generic_enums.iter().enumerate() {
        let mut patterns = Vec::new();
        let mut j = g.start;
        while j < p.t.len() && p.tok_text(j) != Some("{") {
            j += 1;
        }
        if let Some(close) = p.match_close(j) {
            if close > j + 1 {
                for (a, _) in p.split_top(j + 1, close) {
                    if let Some(variant) = p.tok_text(a) {
                        let variant = variant.to_owned();
                        let pattern = p.enum_pattern(i, &variant).flatten();
                        patterns.push((variant, pattern));
                    }
                }
            }
        }
        generic_templates.push(GenericTemplate {
            name: g.name.clone(),
            public: true,
            kind: 2,
            type_params: g.type_params.clone(),
            patterns,
        });
    }
    // Monomorphized generic instantiations are ordinary functions.
    functions.append(&mut p.instantiations);
    Ok(Module {
        name,
        imports,
        storage,
        structs: p.structs,
        enums: p.enums,
        functions,
        generic_templates,
        source: source.to_owned(),
        qualified_uses: p.qualified_uses,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_is_an_expression_and_byte_lookup_is_an_ordinary_call() {
        let f = parse(
            r#"ਕੰਮ f(x: ਲਿਖਤ) -> ਲਿਖਤ {
                ਬਾਈਟ(("ਖ਼\n"), ੦);
                ਵਾਪਸ g("ਖ਼", x);
            }"#,
        )
        .unwrap();
        assert_eq!(f[0].params, [("x".into(), Ty::Text)]);
        assert_eq!(f[0].result, Ty::Text);
        assert_eq!(
            f[0].body,
            [
                Stmt::Eval(Expr::Call(
                    "ਬਾਈਟ".into(),
                    vec![Expr::Text("ਖ਼\n".into()), Expr::Int(0)],
                    63,
                )),
                Stmt::Return(
                    Some(Expr::Call(
                        "g".into(),
                        vec![Expr::Text("ਖ਼".into()), Expr::Name("x".into(), 134)],
                        122,
                    )),
                    109,
                ),
            ],
        );
    }

    #[test]
    fn reject_malformed_text_expressions_and_assignment_targets() {
        for expression in [
            r#""ਅ" "ਬ""#,
            r#""ਅ" = "ਬ""#,
            r#""ਅ"[0] = 1"#,
            r#"ਬਾਈਟ("ਅ",)"#,
            r#"ਬਾਈਟ("ਅ", 0) = 1"#,
        ] {
            assert!(
                parse(&format!("ਕੰਮ f() {{ {expression}; }}")).is_err(),
                "{expression}"
            );
        }
    }

    #[test]
    fn explicit_storage_and_indexed_statement_shapes() {
        let source = "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਹਾਲਤ: [ਪੂਰਨ੩੨; ੩੨_੭੬੮];
           ਕੰਮ f() { ਹਾਲਤ[1] = ਹਾਲਤ[0]; ਹਾਲਤ[1] == 7; }";
        assert!(parse(source).unwrap_err().contains("single-core"));
        let module = parse_module(source).unwrap();
        assert_eq!(
            module.storage,
            [Storage {
                name: "ਹਾਲਤ".into(),
                len: 32768,
                elem: Ty::I32
            }]
        );
        assert_eq!(
            module.functions[0].body[0],
            Stmt::Store(
                "ਹਾਲਤ".into(),
                Expr::Int(1),
                Expr::Index("ਹਾਲਤ".into(), Box::new(Expr::Int(0)), 137),
                119,
            )
        );
        assert!(matches!(
            module.functions[0].body[1],
            Stmt::Eval(Expr::Binary(..))
        ));
    }
    #[test]
    fn reject_implicit_or_malformed_storage() {
        for source in [
            "ਬਦਲ a: [ਪੂਰਨ32; 1];",
            "ਅਸੁਰੱਖਿਅਤ ਰੱਖ a: [ਪੂਰਨ32; 1];",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [&ਪੂਰਨ32; 1];",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [*ਪੂਰਨ32; 1];",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਖਾਲੀ; 1];",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ32; -1];",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ32; x];",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ32; 1 + 2];",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ32; 1] = 0;",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ32; 1]",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਕੰਮ: [ਪੂਰਨ32; 1];",
            "ਕੰਮ ਅਸੁਰੱਖਿਅਤ() {}",
            "ਕੰਮ f() { ਬਦਲ a: [ਪੂਰਨ32; 1]; }",
            "ਕੰਮ f() { a[]; }",
            "ਕੰਮ f() { a[1] = ; }",
            "ਕੰਮ f() { a[0] + 1 = 2; }",
            "ਕੰਮ f() { (a[0]) = 2; }",
            "ਕੰਮ f() { a[1][2]; }",
        ] {
            assert!(parse_module(source).is_err(), "{source}");
        }
    }
    #[test]
    fn depth_limits() {
        // Depth 256 needs the same large stack the CLI uses.
        std::thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn(depth_limits_inner)
            .unwrap()
            .join()
            .unwrap();
    }

    fn depth_limits_inner() {
        let chain = " + 1".repeat(200);
        let nested_text = |n| format!("{}\"ਅ\"{}", "f(".repeat(n), ")".repeat(n));
        parse(&format!("ਕੰਮ f() {{ {}; }}", nested_text(256))).unwrap();
        for e in [
            format!("(1{chain}){chain}"),
            format!("{}1{}", "(".repeat(257), ")".repeat(257)),
            format!("{}1", "-".repeat(257)),
            format!("{}1{}", "a[".repeat(257), "]".repeat(257)),
            format!("{}1{}", "ਬਾਈਟ(\"a\", ".repeat(257), ")".repeat(257)),
            nested_text(257),
            format!("{} == \"ਅ\"", nested_text(256)),
        ] {
            assert!(parse(&format!("ਕੰਮ f() {{ {e}; }}"))
                .unwrap_err()
                .contains("limit"));
        }
        let nested = format!("ਕੰਮ f() {{ {} {} }}", "ਜੇ ਸੱਚ {".repeat(257), "}".repeat(257));
        assert!(parse(&nested).unwrap_err().contains("limit"));
    }
    #[test]
    fn declaration_caps_are_representation_limits() {
        // Owner rule: only hardware/representation limits, no
        // artificial 16 caps. 20 structs, a 20-field struct and a
        // 20-variant enum all parse; FnPtr packs 6 params.
        let mut src = String::new();
        for n in 0..20 {
            src.push_str(&format!("ਬਣਤਰ S{n} {{ x: ਪੂਰਨ੩੨ }} "));
        }
        let fields: Vec<String> = (0..20).map(|n| format!("f{n}: ਪੂਰਨ੩੨")).collect();
        src.push_str(&format!("ਬਣਤਰ ਵੱਡਾ {{ {} }} ", fields.join(", ")));
        let variants: Vec<String> = (0..20).map(|n| format!("V{n}")).collect();
        src.push_str(&format!("ਚੋਣ ਵੱਡੀ {{ {} }} ", variants.join(", ")));
        src.push_str("ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }");
        parse_module(&src).unwrap();
        let six = [Ty::I32; 6];
        let packed = Ty::fn_ptr(&six, Ty::I32).unwrap();
        assert_eq!(packed.fn_sig().unwrap().0.len(), 6);
        assert!(Ty::fn_ptr(&[Ty::I32; 7], Ty::I32).is_none());
    }

    #[test]
    fn addition() {
        let f = parse("ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ32) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }").unwrap();
        assert_eq!(f[0].params.len(), 2);
        assert!(f[0].params.iter().all(|(_, t)| *t == Ty::I32));
        assert_eq!(f[0].result, Ty::I32);
    }
    #[test]
    fn precedence() {
        let f = parse("ਕੰਮ f(){ ਵਾਪਸ 2 + 3 * 4; }").unwrap();
        let product = Expr::Binary("*".into(), Box::new(Expr::Int(3)), Box::new(Expr::Int(4)));
        let sum = Expr::Binary("+".into(), Box::new(Expr::Int(2)), Box::new(product));
        assert_eq!(f[0].body[0], Stmt::Return(Some(sum), 15));
    }
    #[test]
    fn loops() {
        assert!(parse("ਕੰਮ f(){ ਬਦਲ ਗਿਣਤੀ = 1; ਜਦਤੱਕ ਗਿਣਤੀ < 5 { ਗਿਣਤੀ = ਗਿਣਤੀ + 1; } }").is_ok());
    }
    #[test]
    fn conditions() {
        assert!(parse("ਕੰਮ f(){ ਜੇ ਸੱਚ { ਵਾਪਸ; } ਨਹੀਂਤਾਂ { ਵਾਪਸ; } }").is_ok());
        // Else-if chain equals the nested-brace form.
        let chained = parse("ਕੰਮ f() -> ਪੂਰਨ32 { ਜੇ ਝੂਠ { ਵਾਪਸ 1; } ਨਹੀਂਤਾਂ ਜੇ ਸੱਚ { ਵਾਪਸ 2; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 3; } }").unwrap();
        let nested = parse("ਕੰਮ f() -> ਪੂਰਨ32 { ਜੇ ਝੂਠ { ਵਾਪਸ 1; } ਨਹੀਂਤਾਂ { ਜੇ ਸੱਚ { ਵਾਪਸ 2; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 3; } } }").unwrap();
        // Same shape; return spans differ by the two brace bytes.
        assert!(matches!(&chained[0].body[..],
            [Stmt::If(_, _, else_branch)] if matches!(&else_branch[..], [Stmt::If(_, _, _)])));
        assert!(matches!(&nested[0].body[..],
            [Stmt::If(_, _, else_branch)] if matches!(&else_branch[..], [Stmt::If(_, _, _)])));
    }
    #[test]
    fn calls() {
        assert!(parse("ਕੰਮ f(){ ਰੱਖ x = g(20, 22); }").is_ok());
    }
    #[test]
    fn user_generic_functions_monomorphize() {
        // C11: explicit type arguments, one concrete function per
        // distinct instantiation, reuse on repeat, nested generic
        // call inside a template, recursion with the same args.
        let m = parse_module(
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; } \
             ਕੰਮ ਦੋਵਾਰ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਪਛਾਣ<T>(ਪਛਾਣ<T>(ਮੁੱਲ)); } \
             ਕੰਮ ਚੁਣ<T, U>(ਅ: T, ਬ: U, ਪਹਿਲਾ: ਤਰਕ) -> T { ਜੇ ਪਹਿਲਾ { ਵਾਪਸ ਅ; } ਵਾਪਸ ਅ; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = ਦੋਵਾਰ<ਪੂਰਨ੩੨>(42); \
             ਰੱਖ y = ਪਛਾਣ<ਪੂਰਨ੩੨>(x); ਰੱਖ z = ਪਛਾਣ<ਤਰਕ>(ਸੱਚ); \
             ਜੇ z { ਵਾਪਸ ਚੁਣ<ਪੂਰਨ੩੨, ਤਰਕ>(y, ਝੂਠ, ਸੱਚ); } ਵਾਪਸ 0; }",
        )
        .unwrap();
        let names: Vec<&str> = m.functions.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "ਮੁੱਖ",
                "ਪਛਾਣ<ਪੂਰਨ੩੨>",
                "ਦੋਵਾਰ<ਪੂਰਨ੩੨>",
                "ਪਛਾਣ<ਤਰਕ>",
                "ਚੁਣ<ਪੂਰਨ੩੨,ਤਰਕ>"
            ]
        );
        // A local sharing the generic name still compares with <.
        assert!(parse_module(
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ ਪਛਾਣ = 1; ਜੇ ਪਛਾਣ < 2 { ਵਾਪਸ 42; } ਵਾਪਸ 0; }"
        )
        .is_ok());
        for bad in [
            // Wrong type-argument count.
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨, ਤਰਕ>(1); }",
            // Duplicate type parameter.
            "ਕੰਮ ਪਛਾਣ<T, T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }",
            // Generic/ordinary name collision, both orders.
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; } ਕੰਮ ਪਛਾਣ() {}",
            "ਕੰਮ ਪਛਾਣ() {} ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }",
            // Unknown type argument.
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਛਾਣ<ਅਣਜਾਣ>(1); }",
        ] {
            assert!(parse_module(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn missing_semicolon() {
        assert!(parse("ਕੰਮ f(){ ਵਾਪਸ 1 }").is_err());
    }
    #[test]
    fn missing_brace() {
        assert!(parse("ਕੰਮ f(){").is_err());
    }
    #[test]
    fn bad_type() {
        assert!(parse("ਕੰਮ f(x: bad){}").is_err());
    }
    #[test]
    fn chained() {
        assert!(parse("ਕੰਮ f(){ ਵਾਪਸ 1 < 2 < 3; }").is_err());
    }

    #[test]
    fn nested_generics_close_without_spaces() {
        // `>>` and `>=` lex as single symbols; in type position
        // the parser splits them, so unspaced nesting parses
        // exactly like the spaced form. (The checker still
        // rejects non-scalar payloads; this is grammar only.)
        let m = parse_module(
            "ਕੰਮ f(x: ਚੋਣਵਾਂ<ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>>) -> ਨਤੀਜਾ<ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>, ਪੂਰਨ੩੨> { ਵਾਪਸ ਨਤੀਜਾ::ਅਸਫਲ(42); }",
        )
        .unwrap();
        assert_eq!(m.functions[0].params[0].1, Ty::Enum(1));
        assert_eq!(m.enums.len(), 3);
        let f =
            parse_module("ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>= ਚੋਣਵਾਂ::ਕੁਝ(1); ਵਾਪਸ 42; }").unwrap();
        assert!(matches!(
            f.functions[0].body[0],
            Stmt::Bind(false, _, Some(Ty::Enum(0)), _, _)
        ));
        // Expression shift/comparison tokens are untouched.
        assert!(parse("ਕੰਮ f(a: ਪੂਰਨ੩੨) -> ਤਰਕ { ਵਾਪਸ a >> 1 >= 2; }").is_ok());
    }
    #[test]
    fn type_nesting_limit() {
        for ty in [
            format!("{}ਪੂਰਨ੩੨", "& ".repeat(10_000)),
            format!("{}ਪੂਰਨ੩੨", "* ".repeat(300)),
            format!("{}ਪੂਰਨ੩੨{}", "ਕੰਮਪਤਾ(".repeat(300), ")".repeat(300)),
            format!("{}ਪੂਰਨ੩੨{}", "ਚੋਣਵਾਂ<".repeat(300), ">".repeat(300)),
        ] {
            let err = parse(&format!("ਕੰਮ f(x: {ty}) {{}}")).unwrap_err();
            assert!(err.contains("type nesting limit"), "{err}");
        }
    }
    #[test]
    fn reserved() {
        assert!(parse("ਕੰਮ ਜੇ(){}").is_err());
        assert!(parse("ਕੰਮ ਲਿਖਤ(){}").is_err());
    }
    #[test]
    fn invalid_packed_types_fail_as_data_not_panics() {
        // Every packed scalar index: 0..14 valid, the rest invalid,
        // and spelling an invalid type never panics.
        for i in 0..=u8::MAX {
            for ty in [Ty::Shared(i), Ty::Exclusive(i), Ty::Dma(i)] {
                assert_eq!(ty.is_valid(), i < 14, "{ty:?}");
                assert_eq!(ty.spelling().contains("ਅਵੈਧਕਿਸਮ"), i >= 14, "{ty:?}");
            }
        }
        // Raw codes (v0.12-36): 0..=14 scalar/ਲਿਖਤ and
        // 100..=355 ਬਣਤਰ are valid; the gaps are invalid data.
        for i in 0..=u16::MAX {
            let valid = i <= 14 || (100..=355).contains(&i);
            for ty in [Ty::RawShared(i), Ty::RawExclusive(i)] {
                assert_eq!(ty.is_valid(), valid, "{ty:?}");
                assert_eq!(ty.spelling().contains("ਅਵੈਧਕਿਸਮ"), !valid, "{ty:?}");
                assert_eq!(ty.raw_inner().is_some(), valid, "{ty:?}");
            }
        }
        assert_eq!(Ty::raw_shared(Ty::Text).unwrap().raw_inner(), Some(Ty::Text));
        assert_eq!(
            Ty::raw_exclusive(Ty::Struct(3)).unwrap().raw_inner(),
            Some(Ty::Struct(3))
        );
        for inner in [Ty::Enum(0), Ty::Unit, Ty::Shared(2), Ty::RawShared(2)] {
            assert!(Ty::raw_shared(inner).is_none(), "{inner:?}");
            assert!(Ty::raw_exclusive(inner).is_none(), "{inner:?}");
        }
        // FnPtr codes fn_ptr could never produce.
        for code in [
            7,                   // count 7 > 6
            1 | (14 << 3),       // param nibble 14: no scalar
            1 | (15 << 3),       // param nibble 15: unit is result-only
            14 << 3,             // result nibble 14: no scalar
            (1 << 7) | (2 << 3), // bits above the result nibble
            u32::MAX,
        ] {
            let ty = Ty::FnPtr(code);
            assert!(!ty.is_valid(), "{code:#x}");
            assert!(ty.fn_sig().is_none(), "{code:#x}");
            assert!(ty.spelling().contains("ਅਵੈਧਕਿਸਮ"), "{code:#x}");
        }
        // Canonical codes round-trip: 0..=6 params, scalar and
        // unit results.
        for count in 0..=6 {
            let params: Vec<Ty> = Ty::SCALARS.iter().copied().cycle().take(count).collect();
            for result in [Ty::I32, Ty::Unit] {
                let ty = Ty::fn_ptr(&params, result).unwrap();
                assert!(ty.is_valid());
                assert_eq!(ty.fn_sig().unwrap(), (params.clone(), result));
            }
        }
    }
    #[test]
    fn v01239_closure_type_and_literal() {
        // Packed closure type: capture first, spelling round
        // trip, invalid codes fail as data.
        let ty = Ty::closure(&[Ty::I32], &[Ty::I32], Ty::I32).unwrap();
        assert_eq!(
            ty.closure_sig(),
            Some((vec![Ty::I32], vec![Ty::I32], Ty::I32))
        );
        assert_eq!(ty.spelling(), "ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨");
        assert!(Ty::closure(&[Ty::Text], &[], Ty::Unit).is_some());
        for bad in [
            Ty::closure(&[Ty::Bool], &[], Ty::Unit),
            Ty::closure(&[Ty::I64], &[], Ty::Unit),
            Ty::closure(&[Ty::I32], &[Ty::Text], Ty::Unit),
            Ty::closure(&[Ty::I32], &[], Ty::Text),
            Ty::closure(&[Ty::I32], &[Ty::I32; 6], Ty::Unit),
        ] {
            assert!(bad.is_none());
        }
        for code in [0u32, 7, 8, 0b1111, u32::MAX] {
            let crafted = Ty::Closure(code);
            if crafted.closure_sig().is_none() {
                assert!(!crafted.is_valid(), "{crafted:?}");
                assert!(crafted.spelling().contains("ਅਵੈਧਕਿਸਮ"));
            }
        }
        // Literal lifts to a worker; pair form stays a pair.
        let m = parse_module(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; \
             ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = \
             ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; \
             ਵਾਪਸ c(22); }",
        )
        .unwrap();
        assert_eq!(m.functions.len(), 2);
        assert!(m.functions[1].name.starts_with("ਬੰਦਕੰਮ#"));
        assert_eq!(m.functions[1].params.len(), 2);
        for bad in [
            // Three captures / borrow capture / no capture list.
            "ਕੰਮ f() { ਬਦਲ x = 1; ਬਦਲ y = 2; ਬਦਲ z = 3; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] () -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }; }",
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: &ਪੂਰਨ੩੨] () -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }; }",
            "ਕੰਮ f() { ਰੱਖ c: ਬੰਦਕੰਮ<ਤਰਕ>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਅਣਜਾਣ, ਸੱਚ); }",
            "ਕੰਮ ਬੰਦਕੰਮ() {}",
            "ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਲਿਖਤ) -> ਪੂਰਨ੩੨) {}",
            "ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) {}",
        ] {
            assert!(parse_module(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn v01242_closure_two_captures() {
        // Two captures in every ਪੂਰਨ੩੨/ਲਿਖਤ combination and
        // order pack distinctly; the two-capture marker
        // keeps ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() apart from
        // ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨), whose worker signature is
        // the same but whose call arity/representation is
        // not. Captures + params <= 6.
        for captures in [
            vec![Ty::I32, Ty::I32],
            vec![Ty::I32, Ty::Text],
            vec![Ty::Text, Ty::I32],
            vec![Ty::Text, Ty::Text],
        ] {
            let ty = Ty::closure(&captures, &[Ty::I32], Ty::I32).unwrap();
            assert_eq!(
                ty.closure_sig(),
                Some((captures, vec![Ty::I32], Ty::I32))
            );
            assert!(ty.is_valid());
        }
        let two = Ty::closure(&[Ty::I32, Ty::Text], &[], Ty::I32).unwrap();
        assert_eq!(two.spelling(), "ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>() -> ਪੂਰਨ੩੨");
        assert_ne!(
            Ty::closure(&[Ty::I32, Ty::I32], &[], Ty::I32).unwrap(),
            Ty::closure(&[Ty::I32], &[Ty::I32], Ty::I32).unwrap()
        );
        assert!(Ty::closure(&[Ty::I32, Ty::I32], &[Ty::I32; 4], Ty::Unit).is_some());
        for bad in [
            Ty::closure(&[], &[], Ty::Unit),
            Ty::closure(&[Ty::I32, Ty::I32, Ty::I32], &[], Ty::Unit),
            Ty::closure(&[Ty::I32, Ty::Bool], &[], Ty::Unit),
            Ty::closure(&[Ty::Text, Ty::I64], &[], Ty::Unit),
            Ty::closure(&[Ty::I32, Ty::I32], &[Ty::I32; 5], Ty::Unit),
            Ty::closure(&[Ty::I32, Ty::Text], &[Ty::Text], Ty::Unit),
            Ty::closure(&[Ty::I32, Ty::Text], &[], Ty::Text),
        ] {
            assert!(bad.is_none());
        }
        // Crafted codes: two-capture marker with count 1,
        // and a non-capture second nibble, fail as data.
        let one = Ty::closure(&[Ty::I32], &[], Ty::I32).unwrap();
        let Ty::Closure(code) = one else { panic!() };
        assert!(Ty::Closure(code | (1 << 31)).closure_sig().is_none());
        assert!(!Ty::Closure(code | (1 << 31)).is_valid());
        // Literal with two captures lifts to a worker whose
        // first two parameters are the captures in order.
        let m = parse_module(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਰੱਖ s = \"ਪੰਜਾਬੀ\"; \
             ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = \
             ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + ਲੰਬਾਈ(s) + y; }; \
             ਵਾਪਸ c(4); }",
        )
        .unwrap();
        assert_eq!(m.functions.len(), 2);
        assert_eq!(
            m.functions[1].params,
            vec![
                ("x".to_string(), Ty::I32),
                ("s".to_string(), Ty::Text),
                ("y".to_string(), Ty::I32)
            ]
        );
        for bad in [
            // Three capture types / three literal captures.
            "ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨) {}",
            // Duplicate capture name, capture = parameter.
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, x: ਪੂਰਨ੩੨] () -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }; }",
            "ਕੰਮ f() { ਬਦਲ x = 1; ਬਦਲ y = 2; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨] (x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }; }",
            // Borrow / bool second capture, five params.
            "ਕੰਮ f() { ਬਦਲ x = 1; ਬਦਲ y = 2; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, y: &ਪੂਰਨ੩੨] () -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }; }",
            "ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਤਰਕ>() -> ਪੂਰਨ੩੨) {}",
            "ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) {}",
        ] {
            assert!(parse_module(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn module_ast_is_a_cloneable_value() {
        // Whole-module AST values compare and clone like Expr/Stmt/
        // Function already did, so later stages can transform a
        // copy without disturbing the parsed original.
        let module = parse_module(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਚੋਣ ਰੰਗ { ਲਾਲ, ਨੀਲਾ(ਪੂਰਨ੩੨) } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
        )
        .unwrap();
        let copy = module.clone();
        assert_eq!(module, copy);
        assert_eq!(copy.structs[0].name, "ਬਿੰਦੂ");
        assert_eq!(copy.enums[0].variants.len(), 2);
    }
}
