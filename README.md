# Multi-Agent Simulation Environment

A high-performance multi-agent simulation environment with Model Predictive Control (MPC) for trajectory planning and collision avoidance.

## Description

### EN
This project implements a continuous multi-agent simulation environment where autonomous agents navigate using Model Predictive Control (MPC) for optimal trajectory planning. The system features:

- **Real-time trajectory optimization** using OpEn (Optimization Engine)
- **Parallel computations** with Rayon for scalable multi-agent simulations
- **Collision avoidance** with AABB (Axis-Aligned Bounding Box) optimization
- **Native reactive GUI** built with Iced framework for real-time visualization and configuration
- **Multi-threaded architecture** ensuring smooth performance with dozens of agents

The environment is designed for research and testing of multi-agent coordination algorithms, path planning strategies, and emergent behavior patterns.

### RU
Проект реализует непрерывную мультиагентную среду моделирования, где автономные агенты перемещаются с использованием Model Predictive Control (MPC) для оптимального планирования траекторий. Система включает:

- **Оптимизацию траекторий в реальном времени** с использованием OpEn (Optimization Engine)
- **Параллельные вычисления** с Rayon для масштабируемых мультиагентных симуляций
- **Избегание столкновений** с оптимизацией AABB (Axis-Aligned Bounding Box)
- **Нативный реактивный GUI** на фреймворке Iced для визуализации и конфигурации в реальном времени
- **Многопоточную архитектуру**, обеспечивающую плавную производительность с десятками агентов

Среда предназначена для исследований и тестирования алгоритмов координации мультиагентных систем, стратегий планирования путей и паттернов эмерджентного поведения.

## Tools

- **Rust** with **Iced** GUI framework

## Libraries

- `anyhow` - Error handling with context
- `thiserror` - Custom error types
- `rand` - Random number generation
- `rand_chacha` - ChaCha random number generator
- `rayon` - Data parallelism
- `iced` - Cross-platform GUI
- `op_en` - Optimization Engine for MPC

## Results

![](docs/results/image_lmapf.png)

![](docs/results/image_lmapf_1.png)

## Building

```bash
cargo build --release