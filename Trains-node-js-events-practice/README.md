# Trains - Node.js Events Practice

## Title
Trains Event-Driven Train Management System

## Short Description
A Node.js practice project demonstrating the EventEmitter pattern. This application simulates a train management system with a REST API that controls multiple trains and their operations using Node.js EventEmitter for event-driven architecture.

## Full Description
**Trains** is an educational Node.js project that showcases the implementation of the EventEmitter pattern from Node.js's `events` module. The project creates a train management system where you can control and monitor multiple trains through HTTP endpoints.

### Key Features:
- **Event-Driven Architecture**: Uses Node.js `EventEmitter` to handle train operations
- **Multi-Train Management**: Support for creating and managing multiple train instances
- **Train Operations**:
  - Start/Stop trains
  - Accelerate/Decelerate trains
  - Manage fuel with async fueling simulation
  - Add/Remove passengers
  - Add/Remove cars
  - Add/Remove cargo
  - Manage routes and stops
  - Manage stations
- **REST API**: HTTP server providing endpoints to control trains
- **Real-time Fuel Simulation**: Async fuel loading with progress tracking
- **Web UI**: Interactive HTML dashboard for controlling trains

---

## Project Structure

```
trains/
├── train.js          # Main application file
├── package.json      # Project dependencies and scripts
└── README.md         # This file
```

---

## Installation

### Prerequisites
- Node.js (v12 or higher)
- npm

### Setup
```bash
# Clone the repository
git clone https://github.com/Thedevelop3r/Trains-node-js-events-practice.git

# Navigate to the project directory
cd Trains-node-js-events-practice

# Install dependencies
npm install
```

---

## Usage

### Running the Application

**Development Mode** (with file watching):
```bash
npm run dev
```

**Production Mode**:
```bash
npm start
```

The server will start on `http://localhost:8080`

### Available API Endpoints

#### Train Control
- `GET /start` - Start all trains
- `GET /stop` - Stop all trains
- `GET /accelerate` - Accelerate all trains
- `GET /create` - Create a new train

#### Fuel Management
- `GET /addFuel` - Add fuel to all trains
- `GET /getFuel` - Get fuel levels of all trains

#### Passenger Management
- `GET /addPassenger` - Add 1 passenger to all trains
- `GET /getPassengers` - Get passenger count of all trains

#### Car Management
- `GET /addCar` - Add 1 car to all trains
- `GET /getCars` - Get car count of all trains

#### Cargo Management
- `GET /addCargo` - Add 1 unit of cargo to all trains
- `GET /getCargo` - Get cargo amount of all trains

#### Route Management
- `GET /addRoute` - Add a route to all trains
- `GET /getRoute` - Get routes of all trains

#### Stop Management
- `GET /addStop` - Add a stop to all trains
- `GET /getStops` - Get stops of all trains

#### Data Retrieval
- `GET /train` - Get all trains data as JSON
- `GET /` - View interactive HTML dashboard

---

## Train Class

### Constructor
```javascript
new Train(name)
```
Creates a train instance with the following properties:
- `name` - Train identifier
- `fuel` - Current fuel level (0-150,000 liters)
- `speed` - Current speed
- `distance` - Distance traveled
- `passengers` - Number of passengers
- `cars` - Number of cars attached
- `cargo` - Amount of cargo
- `route` - Array of routes
- `stops` - Array of stops
- `stations` - Array of stations

### Events
The Train class extends EventEmitter and emits the following events:
- `start` - Triggered when train starts
- `stop` - Triggered when train stops
- `accelerate` - Triggered when train accelerates
- `decelerate` - Triggered when train decelerates
- `addFuel` - Triggered when fuel is added
- `addPassenger` - Triggered when passenger is added
- `addCar` - Triggered when car is added
- `addCargo` - Triggered when cargo is added
- `addRoute` - Triggered when route is added
- `addStop` - Triggered when stop is added
- `addStation` - Triggered when station is added

### Methods

**Operation Methods:**
- `start()` - Start the train
- `stop()` - Stop the train
- `accelerate()` - Accelerate the train
- `decelerate()` - Decelerate the train

**Fuel Methods:**
- `addFuel()` - Add fuel (async simulation)
- `removeFuel()` - Remove fuel
- `getFuel()` - Get fuel level

**Passenger Methods:**
- `addPassenger(count)` - Add passengers
- `removePassenger(count)` - Remove passengers
- `getPassengers()` - Get passenger count

**Car Methods:**
- `addCar(count)` - Add cars
- `removeCar(count)` - Remove cars
- `getCars()` - Get car count

**Cargo Methods:**
- `addCargo(amount)` - Add cargo
- `removeCargo(amount)` - Remove cargo
- `getCargo()` - Get cargo amount

**Route Methods:**
- `addRoute(route)` - Add route
- `removeRoute(route)` - Remove route
- `getRoute()` - Get routes

**Stop Methods:**
- `addStop(stop)` - Add stop
- `removeStop(stop)` - Remove stop
- `getStops()` - Get stops

**Station Methods:**
- `addStation(station)` - Add station
- `removeStation(station)` - Remove station
- `getStations()` - Get stations

---

## How It Works

1. **Initialization**: The application creates 4 train instances on startup
2. **HTTP Server**: An HTTP server listens on port 8080
3. **Event Handling**: When an endpoint is called, it triggers events on all train instances
4. **Listeners**: Each event has corresponding listeners that handle the operation
5. **Async Operations**: Fuel addition simulates real-world async operations with progress tracking

### Fuel Loading Process
The fuel loading system demonstrates async operations:
- Generates random fuel amounts (359-1329 liters per cycle)
- Updates fuel progressively with 5ms intervals
- Shows percentage progress and remaining fuel
- Caps fuel at 150,000 liters (fuel capacity)
- Logs progress to console

---

## Example Usage

### Using curl
```bash
# Start all trains
curl http://localhost:8080/start

# Add fuel to all trains
curl http://localhost:8080/addFuel

# Add passengers
curl http://localhost:8080/addPassenger

# Get all trains data
curl http://localhost:8080/train

# View dashboard
curl http://localhost:8080/
```

### Using Node.js
```javascript
const Train = require('./train.js');

const myTrain = new Train('Express Train');

myTrain.on('start', () => {
    console.log('Train is ready to go!');
});

myTrain.start();
myTrain.addFuel();
myTrain.addPassenger(50);
myTrain.accelerate();
```

---

## Learning Concepts

This project demonstrates:
- **EventEmitter Pattern**: Understanding Node.js event-driven architecture
- **Inheritance**: Extending EventEmitter class
- **Async/Await**: Handling asynchronous operations
- **Promise-based Delays**: Using `setImmediate` and Promises
- **HTTP Server**: Building simple REST API with Node.js `http` module
- **Object-Oriented Programming**: Class design and method management
- **Console Logging**: Debugging and state tracking

---

## Technical Details

### Dependencies
- **events** - Built-in Node.js module for EventEmitter
- **http** - Built-in Node.js module for HTTP server

### Configuration
- **Port**: 8080
- **Fuel Capacity**: 150,000 liters
- **Fuel Generation**: 359-1,329 liters per cycle
- **Fuel Update Interval**: 5ms
- **Initial Trains**: 4

---

## Project Info

- **Author**: bilal
- **License**: ISC
- **Version**: 1.0.0
- **Main Entry Point**: train.js

---

## Diff Between File Versions

This is the initial repository state with no prior versions to compare.

**Current State:**
- ✅ Single `train.js` file with complete Train class implementation
- ✅ HTTP REST API with 20+ endpoints
- ✅ EventEmitter-based event handling
- ✅ Async fuel simulation system
- ✅ Interactive HTML dashboard
- ✅ Multi-train management capability

---

## Final Conclusion

**Trains** is a well-structured Node.js practice project that effectively demonstrates the EventEmitter pattern and event-driven programming concepts. The project successfully implements:

✅ **Clean Architecture**: The Train class properly extends EventEmitter with organized methods
✅ **Functional API**: 20+ endpoints covering all train operations
✅ **Async Operations**: Realistic fuel loading simulation with progress tracking
✅ **User-Friendly**: Interactive web dashboard for easy testing
✅ **Educational Value**: Clear examples of event listeners and emitters
✅ **Scalability**: Support for dynamic train creation and multi-train operations

The project is production-ready for learning purposes and can be extended with database integration, authentication, WebSocket support for real-time updates, and more comprehensive train simulation logic. The codebase is maintainable and follows Node.js best practices for event-driven applications.

---

## Future Enhancement Ideas

- Add WebSocket support for real-time updates
- Implement database persistence with MongoDB/PostgreSQL
- Add authentication and authorization
- Create a React/Vue frontend dashboard
- Add train route optimization algorithms
- Implement real-time train tracking
- Add email notifications for train events
- Create comprehensive unit tests
- Add request validation and error handling
- Implement train scheduling system

---

## Support & Contributing

For questions, issues, or contributions, please open an issue on the GitHub repository.

---

**Happy Learning! 🚂**
