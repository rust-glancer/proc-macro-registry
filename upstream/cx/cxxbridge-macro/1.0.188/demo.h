#pragma once
#include <cstddef>
#include <cstdint>
#include <memory>

namespace demo::sample {
std::uint32_t nextValue(std::uint32_t value);
std::uint32_t parse(std::uint32_t value);

class Store {
public:
    std::size_t size() const;
    std::uint64_t load(std::uint32_t key) const;
    void put(std::uint32_t key, std::uint64_t value);
};

std::unique_ptr<Store> open();
}
