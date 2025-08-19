#include "asmjit/x86.h"
#include "asmjit/a64.h"
#include "asmjit_ffi.hpp"
#include <iostream>
#include <map>
#include <memory>
#include <sstream>
#include <string>

/// X86/X64 AsmJit based JitCompiler.
/// Runs program in just-in-time (JIT) compiled X86 code.
struct X86Compiler : JitCompiler {
    using CompiledFunction = double (*)(const double x, const double y);
    CompiledFunction compiledFunction;
    double run(const double x, const double y) const override {
        return compiledFunction(x, y);
    }
    static std::unique_ptr<JitCompiler> compile(const Operation *ast) {
        std::cout << "Compiling..." << ast->getKind() << std::endl;
        // return std::make_unique<X86Compiler>();

        asmjit::CodeHolder code;
        code.init(runtime().environment(), runtime().cpuFeatures());

// #if SGL_LOG_JIT_ASSEMBLY
        // log_info("Compiling x86 program for converting from {} to {}", src_struct.to_string(), dst_struct.to_string());
        // log_info("Compiling x86 program of root node");
        asmjit::StringLogger logger;
        logger.setFlags(asmjit::FormatFlags::kMachineCode);
        code.setLogger(&logger);
// #endif
        asmjit::x86::Compiler c(&code);

        // Builder builder(c);
        // builder.build(src_struct, dst_struct);

        asmjit::Error err = c.finalize();
        if (err != asmjit::kErrorOk) {
            // SGL_THROW("AsmJit failed: {}", asmjit::DebugUtils::errorAsString(err));
        }

// #if SGL_LOG_JIT_ASSEMBLY
        // log_info(logger.content().data());
// #endif

        CompiledFunction compiledFunction;
        runtime().add(&compiledFunction, &code);

        auto program = std::make_unique<X86Compiler>();
        program->compiledFunction = compiledFunction;
        return program;
    }

private:
    // Runtime for X86 code.
    static asmjit::JitRuntime& runtime() {
        static asmjit::JitRuntime instance;
        return instance;
    }

    // Builder for X86 code.
    struct X86CodeEmitter {
        asmjit::x86::Compiler& c;
        bool has_avx;
        bool has_f16c;

        // A register holds either 64-bit integer or 64-bit floating point value.
        struct Register {
            uint32_t idx;
            asmjit::x86::Gp gp;
            asmjit::x86::Vec xmm;

            Register(uint32_t idx) : idx(idx), gp(), xmm() {}
        };

        std::map<uint32_t, Register> registers;

        X86CodeEmitter(asmjit::x86::Compiler& c): c(c) {
            has_avx = runtime().cpuFeatures().x86().hasAVX();
            has_f16c = runtime().cpuFeatures().x86().hasF16C();
        }

        Register& get_register(uint32_t regId) {
            auto it = registers.find(regId);
            if (it != registers.end())
                return it->second;
            auto [it2, inserted] = registers.emplace(regId, Register(regId));
            return it2->second;
        }

        /// Loads a constant value.
        asmjit::x86::Mem const_(double value) {
            return c.newDoubleConst(asmjit::ConstPoolScope::kGlobal, value);
        }

        /// Move operation (scalar double).
        template<typename X, typename Y>
        void movsd(const X& x, const Y& y) {
            has_avx ? c.vmovsd(x, y) : c.movsd(x, y);
        }

        void movsd(const asmjit::x86::Vec& x, const asmjit::x86::Vec& y) {
            has_avx ? c.vmovsd(x, x, y) : c.movsd(x, y);
        }

        void emit(const Program& program) {
            if (program.getNumOperations() <= 0) {
                throw std::runtime_error("No instructions found.");
            }
            auto comment = [this](std::string text) {
                text = "### " + text;
                c.comment(text.c_str());
            };

            auto func = c.addFunc(asmjit::FuncSignature::build<double, double, double>(asmjit::CallConvId::kCDecl));
            auto x_param = c.newXmm("x");
            auto y_param = c.newXmm("y");
            func->setArg(0, x_param);
            func->setArg(1, y_param);

            // Store input parameters in registers for VARIABLE operations
            Register& x_reg = get_register(UINT32_MAX - 1); // Special ID for x variable
            Register& y_reg = get_register(UINT32_MAX - 2); // Special ID for y variable
            x_reg.xmm = x_param;
            y_reg.xmm = y_param;

            auto size = program.getNumOperations();
            for (int i = 0; i < size; i++) {
                const auto& inst = program.getInstruction(i);
                auto idx = inst.getId();
                const auto& op = inst.getOperation();

                switch (op.getKind()) {
                    case Operation::OpKind::CONSTANT: {
                        Register& reg = get_register(idx);
                        const auto& constant = dynamic_cast<const Operation::Constant&>(op);
                        double value = constant.getValue();
                        comment("const (id=" + std::to_string(idx) + ", value=" + std::to_string(value) + ")");
                        reg.xmm = c.newXmm();
                        movsd(reg.xmm, const_(value));
                        break;
                    }
                    case Operation::OpKind::VARIABLE: {
                        Register& reg = get_register(idx);
                        const auto& variable = dynamic_cast<const Operation::Variable&>(op);
                        std::string name = variable.getName();
                        comment("var (id=" + std::to_string(idx) + ", name=" + name + ")");
                        reg.xmm = c.newXmm();
                        if (name.find("x") != std::string::npos) {
                            movsd(reg.xmm, x_param);
                        } else if (name.find("y") != std::string::npos) {
                            movsd(reg.xmm, y_param);
                        } else {
                            throw std::runtime_error("Unknown variable: " + name);
                        }
                        break;
                    }
                    case Operation::OpKind::ADD: {
                        const auto& add = dynamic_cast<const Operation::Add&>(op);
                        Register& left_reg = get_register(add.getLeftId());
                        Register& right_reg = get_register(add.getRightId());
                        Register& result_reg = get_register(idx);
                        comment("add (id=" + std::to_string(idx) + ", leftId=" + std::to_string(add.getLeftId()) +
                            ", rightId=" + std::to_string(add.getRightId()) + ")");
                        result_reg.xmm = c.newXmm();
                        movsd(result_reg.xmm, left_reg.xmm);
                        has_avx ? c.vaddsd(result_reg.xmm, result_reg.xmm, right_reg.xmm) : c.addsd(result_reg.xmm, right_reg.xmm);
                        break;
                    }
                    case Operation::OpKind::SUB: {
                        const auto& sub = dynamic_cast<const Operation::Sub&>(op);
                        Register& left_reg = get_register(sub.getLeftId());
                        Register& right_reg = get_register(sub.getRightId());
                        Register& result_reg = get_register(idx);
                        comment("sub (id=" + std::to_string(idx) + ", left=" + std::to_string(sub.getLeftId()) +
                            ", right=" + std::to_string(sub.getRightId()) + ")");
                        result_reg.xmm = c.newXmm();
                        movsd(result_reg.xmm, left_reg.xmm);
                        has_avx ? c.vsubsd(result_reg.xmm, result_reg.xmm, right_reg.xmm)
                        : c.subsd(result_reg.xmm, right_reg.xmm);
                        break;
                    }
                    case Operation::OpKind::MUL: {
                        const auto& mulOp = dynamic_cast<const Operation::Mul&>(op);
                        Register& left_reg = get_register(mulOp.getLeft());
                        Register& right_reg = get_register(mulOp.getRight());
                        Register& result_reg = get_register(idx);
                        comment("mul (id=" + std::to_string(idx) + ", left=" + std::to_string(mulOp.getLeft()) +
                            ", right=" + std::to_string(mulOp.getRight()) + ")");
                        result_reg.xmm = c.newXmm();
                        movsd(result_reg.xmm, left_reg.xmm);
                        has_avx ? c.vmulsd(result_reg.xmm, result_reg.xmm, right_reg.xmm)
                        : c.mulsd(result_reg.xmm, right_reg.xmm);
                        break;
                    }
                    case Operation::OpKind::MIN: {
                        const auto& minOp = dynamic_cast<const Operation::Min&>(op);
                        Register& left_reg = get_register(minOp.getLeft());
                        Register& right_reg = get_register(minOp.getRight());
                        Register& result_reg = get_register(idx);
                        comment("min (id=" + std::to_string(idx) + ", left=" + std::to_string(minOp.getLeft()) +
                            ", right=" + std::to_string(minOp.getRight()) + ")");
                        result_reg.xmm = c.newXmm();
                        movsd(result_reg.xmm, left_reg.xmm);
                        has_avx ? c.vminsd(result_reg.xmm, result_reg.xmm, right_reg.xmm)
                        : c.minsd(result_reg.xmm, right_reg.xmm);
                        break;
                    }
                    case Operation::OpKind::MAX: {
                        const auto& maxOp = dynamic_cast<const Operation::Max&>(op);
                        Register& left_reg = get_register(maxOp.getLeft());
                        Register& right_reg = get_register(maxOp.getRight());
                        Register& result_reg = get_register(idx);
                        comment("max (id=" + std::to_string(idx) + ", left=" + std::to_string(maxOp.getLeft()) +
                            ", right=" + std::to_string(maxOp.getRight()) + ")");
                        result_reg.xmm = c.newXmm();
                        movsd(result_reg.xmm, left_reg.xmm);
                        has_avx ? c.vmaxsd(result_reg.xmm, result_reg.xmm, right_reg.xmm)
                        : c.maxsd(result_reg.xmm, right_reg.xmm);
                        break;
                    }
                    case Operation::OpKind::NEG: {
                        const auto& negOp = dynamic_cast<const Operation::Neg&>(op);
                        Register& operand_reg = get_register(negOp.getOperand());
                        Register& result_reg = get_register(idx);
                        comment("neg (id=" + std::to_string(idx) + ", operand=" + std::to_string(negOp.getOperand()) + ")");
                        result_reg.xmm = c.newXmm();
                        // Create -0.0 constant and XOR with operand to flip sign bit
                        auto neg_zero = c.newDoubleConst(asmjit::ConstPoolScope::kGlobal, -0.0);
                        movsd(result_reg.xmm, neg_zero);
                        has_avx ? c.vxorpd(result_reg.xmm, result_reg.xmm, operand_reg.xmm)
                        : c.xorpd(result_reg.xmm, operand_reg.xmm);
                        break;
                    }
                    case Operation::OpKind::SQUARE: {
                        const auto& sqOp = dynamic_cast<const Operation::Square&>(op);
                        Register& operand_reg = get_register(sqOp.getOperand());
                        Register& result_reg = get_register(idx);
                        comment("square (id=" + std::to_string(idx) + ", operand=" + std::to_string(sqOp.getOperand()) + ")");
                        result_reg.xmm = c.newXmm();
                        movsd(result_reg.xmm, operand_reg.xmm);
                        has_avx ? c.vmulsd(result_reg.xmm, result_reg.xmm, operand_reg.xmm)
                        : c.mulsd(result_reg.xmm, operand_reg.xmm);
                        break;
                    }
                    case Operation::OpKind::SQRT: {
                        const auto& sqrtOp = dynamic_cast<const Operation::Sqrt&>(op);
                        Register& operand_reg = get_register(sqrtOp.getOperand());
                        Register& result_reg = get_register(idx);
                        comment("sqrt (id=" + std::to_string(idx) + ", operand=" + std::to_string(sqrtOp.getOperand()) + ")");
                        result_reg.xmm = c.newXmm();
                        has_avx ? c.vsqrtsd(result_reg.xmm, operand_reg.xmm, operand_reg.xmm)
                        : c.sqrtsd(result_reg.xmm, operand_reg.xmm);
                        break;
                    }
                    default:
                        throw std::runtime_error("Unsupported operation");
                }
            }

            // Return the result of the last instruction
            auto last_idx = program.getInstruction(size - 1).getId();
            Register& result_reg = get_register(last_idx);
            c.ret(result_reg.xmm);
            c.endFunc();
        }

    };

};

/// ARM AsmJit based JitCompiler.
/// Runs program in just-in-time (JIT) compiled AArch64 code.
struct ArmCompiler : JitCompiler {
    using CompiledFunction = double (*)(const double x, const double y);
    CompiledFunction compiledFunction;
    double run(const double x, const double y) const override {
        return compiledFunction(x, y);
    }
    static std::unique_ptr<JitCompiler> compile(const Operation *ast) {
        std::cout << "Compiling..." << ast->getKind() << std::endl;
        // return std::make_unique<ArmCompiler>();

        // TODO: check cpu features, but for some reason these are all false
        bool supported = true;
        // supported &= runtime().cpuFeatures().arm().hasSVE();
        // supported &= runtime().cpuFeatures().arm().hasSVE_F32MM();
        // supported &= runtime().cpuFeatures().arm().hasSVE_F64MM();
        // supported &= runtime().cpuFeatures().arm().hasFRINT();
        // supported &= runtime().cpuFeatures().arm().hasFP16CONV();
        if (!supported) {
            // log_warn_once("DataStruct converter cannot use AArch64 JIT: unsupported CPU features");
            return nullptr;
        }

        asmjit::CodeHolder code;
        code.init(runtime().environment(), runtime().cpuFeatures());

// #if SGL_LOG_JIT_ASSEMBLY
        // log_info(
        //     "Compiling Aarch64 program for converting from {} to {}",
        //     src_struct.to_string(),
        //     dst_struct.to_string()
        // );
        asmjit::StringLogger logger;
        logger.setFlags(asmjit::FormatFlags::kMachineCode);
        code.setLogger(&logger);
// #endif
        asmjit::a64::Compiler c(&code);

        // Builder builder(c);
        // builder.build(src_struct, dst_struct);

        asmjit::Error err = c.finalize();
        if (err != asmjit::kErrorOk) {
            // SGL_THROW("AsmJit failed: {}", asmjit::DebugUtils::errorAsString(err));
        }

// #if SGL_LOG_JIT_ASSEMBLY
        // log_info(logger.content().data());
// #endif

        CompiledFunction compiledFunction;
        runtime().add(&compiledFunction, &code);

        auto program = std::make_unique<ArmCompiler>();
        program->compiledFunction = compiledFunction;
        return program;
    }

private:
    static asmjit::JitRuntime& runtime() {
        static asmjit::JitRuntime instance;
        return instance;
    }
};

extern "C" {

    // FFI functions

    JitCompiler* create_compiler(const Program *program) {
        if (!program) {
            return nullptr;
        }
        return nullptr;
    }

    double evaluate(const JitCompiler *jitCompiler, const double x, const double y) {
        return jitCompiler->run(x, y);
    }

    void destroy_compiler(const JitCompiler *jitCompiler) {
        delete jitCompiler;
    }

} // extern "C"
