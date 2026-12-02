# Elevator Control API

## 1. Basic Layer

Communication between the Control System and the HMI is based on HTTP over TCP/IP. Both systems act as HTTP servers and clients.

### Network Configuration

| Parameter | Control System | HMI |
|---|---|---|
| Bind address | `0.0.0.0` | `0.0.0.0` |
| Port | `8080` | `8081` |
| Default remote host | `localhost` | `localhost` |

The remote host must be configurable on both systems.

### Data Format

Messages containing data use JSON with the following HTTP header:

`Content-Type: application/json`

Boolean values are represented as:

```json
{"value": true}
```

### HTTP Status Codes

| Code | Meaning |
|---|---|
| 200 OK | Requested data returned |
| 202 Accepted | Command accepted for execution |
| 204 No Content | Feedback successfully received |
| 409 Conflict | Command rejected due to motor error |

Command acceptance does not indicate successful completion of the requested operation.

## 2. Application Layer

### Commands (HMI → Control)

The Control System exposes the following endpoints:

| Method | Path | Description |
|---|---|---|
| POST | `/door/open` | Open the door |
| POST | `/door/close` | Close the door |
| POST | `/reset` | Reset the simulation |

Requests have no body.

Responses: `202 Accepted` or `409 Conflict` in case of a motor error.

### Sensor Feedback (Control → HMI)

The HMI exposes the following endpoints:

| Method | Path | Description |
|---|---|---|
| POST | `/door/is_opened` | Door fully opened |
| POST | `/door/is_closed` | Door fully closed |
| POST | `/motor/is_ready` | Motor ready |
| POST | `/motor/is_on` | Motor running |
| POST | `/motor/has_error` | Motor error present |

All requests contain a boolean JSON payload:

```json
{"value": false}
```

The Control System sends feedback whenever the corresponding signal changes.

The HMI responds with `204 No Content`.

### State Retrieval (HMI → Control)

The Control System exposes the same five sensor paths via GET.

Requests have no body. Responses contain the current boolean sensor value as JSON.

Example:

```http
GET /door/is_opened HTTP/1.1
Host: localhost:8080
```

```http
HTTP/1.1 200 OK
Content-Type: application/json
Content-Length: 15

{"value": true}
```

The HMI uses these endpoints to retrieve the initial system state at startup.

## 3. Open Specification Points

The following behavior has not yet been agreed upon:

- Reset behavior during a motor error.
- Commands received during an active door movement.
- Feedback retry behavior on communication failure.
- Connection monitoring and reconnection.
- Ordering of sensor feedback messages.
