# SOFTWARE ARCHITECTURE
## General overview
The application is made of two parts: backend & frontend.
The backend, called "audio_director_service", handles the data management and the runtime tasks. 
The frontend, called "audio_director_ui", is a graphical ui to let the operator to change the data content and the runtime behaviour.

## Programming languages
The backend is written in Rust.
The frontend is written in Typescript.

## Frameworks
### Backend
The backend structure is based on the hexagonal (clean) software architecture. This defines the following parts:
  - Core
    - Domain
    - Application
  - Adapters
  - Handlers
  - Infra
  - Tests

### Frontend
The frontend will use a REACT framework.