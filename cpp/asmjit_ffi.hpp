#ifndef ASMJIT_FFI_H
#define ASMJIT_FFI_H

#include <stdbool.h>
#include <stdint.h>
#include <string>
#include <vector>

/// Operations in Prospero instruction.
class Operation {
public:
    virtual ~Operation() = default;
    enum OpKind {
        CONSTANT,
        VARIABLE,
        ADD,
        SUB,
        MUL,
        MIN,
        MAX,
        NEG,
        SQUARE,
        SQRT
    };
    /** Returns this operation kind */
    virtual OpKind getKind() const = 0;

    class Constant;
    class Variable;
    class Add;
    class Sub;
    class Mul;
    class Min;
    class Max;
    class Neg;
    class Square;
    class Sqrt;
};

class Operation::Constant : public Operation {
public:
    Constant(double value) : value(value) {
    }
    OpKind getKind() const {
        return CONSTANT;
    }
    double getValue() const {
        return value;
    }
private:
    double value;
};

class Operation::Variable : public Operation {
public:
    Variable(const std::string& variableName) : variableName(variableName) {
    }
    OpKind getKind() const {
        return VARIABLE;
    }
    const std::string& getName() const {
        return variableName;
    }
private:
    std::string variableName;
};

class Operation::Add : public Operation {
  public:
      Add(uint32_t left, uint32_t right) : left(left), right(right) {

      }
      OpKind getKind() const override {
          return ADD;
      }
      uint32_t getLeftId() const { return left; }
      uint32_t getRightId() const { return right; }
  private:
      uint32_t left, right;
  };

  class Operation::Sub : public Operation {
  public:
      Sub(uint32_t left, uint32_t right) : left(left), right(right) {}
      OpKind getKind() const override {
          return SUB;
      }
      uint32_t getLeftId() const { return left; }
      uint32_t getRightId() const { return right; }
  private:
      uint32_t left, right;
  };

  class Operation::Mul : public Operation {
  public:
      Mul(uint32_t left, uint32_t right) : left(left), right(right) {}
      OpKind getKind() const override {
          return MUL;
      }
      uint32_t getLeft() const { return left; }
      uint32_t getRight() const { return right; }
  private:
      uint32_t left, right;
  };

  class Operation::Min : public Operation {
  public:
      Min(uint32_t left, uint32_t right) : left(left), right(right) {}
      OpKind getKind() const override {
          return MIN;
      }
      uint32_t getLeft() const { return left; }
      uint32_t getRight() const { return right; }
  private:
      uint32_t left, right;
  };

  class Operation::Max : public Operation {
  public:
      Max(uint32_t left, uint32_t right) : left(left), right(right) {}
      OpKind getKind() const override {
          return MAX;
      }
      uint32_t getLeft() const { return left; }
      uint32_t getRight() const { return right; }
  private:
      uint32_t left, right;
  };

  class Operation::Neg : public Operation {
  public:
      Neg(uint32_t operand) : operand(operand) {}
      OpKind getKind() const override {
          return NEG;
      }
      uint32_t getOperand() const { return operand; }
  private:
      uint32_t operand;
  };

  class Operation::Square : public Operation {
  public:
      Square(uint32_t operand) : operand(operand) {}
      OpKind getKind() const override {
          return SQUARE;
      }
      uint32_t getOperand() const { return operand; }
  private:
      uint32_t operand;
  };

  class Operation::Sqrt : public Operation {
  public:
      Sqrt(uint32_t operand) : operand(operand) {}
      OpKind getKind() const override {
          return SQRT;
      }
      uint32_t getOperand() const { return operand; }
  private:
      uint32_t operand;
  };

/// Instructions in Prospero program.
class Instruction {
public:
    Instruction(const int id, const Operation *operation):id(id), operation(operation) {
    }
    ~Instruction() {
        delete operation;
    }
    // Delete copy constructor and copy assignment to fix deprecation warning
    Instruction(const Instruction&) = delete;
    Instruction& operator=(const Instruction&) = delete;
    // Allow move constructor and move assignment
    Instruction(Instruction&& other) noexcept : id(other.id), operation(other.operation) {
        other.operation = nullptr;
    }
    Instruction& operator=(Instruction&& other) noexcept {
        if (this != &other) {
            delete operation;
            id = other.id;
            operation = other.operation;
            other.operation = nullptr;
        }
        return *this;
    }
    /** Returns id of current instruction. */
    int getId() const {
        return id;
    }
    /** Returns operation of current instruction. */
    const Operation& getOperation() const {
        return *operation;
    }
private:
    int id;
    const Operation *operation;
};

/// Instructions in Prospero program.
class Program {
public:
    Program(const std::vector<Instruction *>& instructions):instructions(instructions) {
    }
    ~Program() {
        for (auto& instruction : instructions) {
            delete instruction;
        }
    }
    /** Returns number of instructions in this program. */
    int getNumOperations() const {
        return instructions.size();
    }
    /** Returns instruction at the index in this program. */
    const Instruction& getInstruction(int index) const {
        return *instructions[index];
    }

    /** Returns instruction at the index in this program. */
    const Operation& getOperation(int index) const {
        return instructions[index]->getOperation();
    }
private:
    std::vector<Instruction *> instructions;
};

/// Compiler interface.
struct JitCompiler {
    virtual ~JitCompiler() = default;
    virtual double run(const double x, const double y) const = 0;
};

#ifdef __cplusplus
extern "C" {
#endif

// FFI functions
JitCompiler *create_compiler(const Program *program);
double evaluate(const JitCompiler *jitCompiler, const double x, const double y);
void destroy_compiler(const JitCompiler *jitCompiler);

#ifdef __cplusplus
}
#endif

#endif // ASMJIT_FFI_H
