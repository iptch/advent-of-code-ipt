from collections import Counter

SAMPLE_DATA_A = [
    "obbvb"
]

SAMPLE_DATA_B = [
    "rybryb"
]

SAMPLE_RESULT_A = 16
SAMPLE_RESULT_B = 32

def a(lines):
    waypoints = "roygbv"
    distances = calculate_distances(waypoints)

    total_distance = 0
    current_color = waypoints[0]
    for instruction in lines[0]:
        total_distance += distances[current_color][instruction]
        current_color = instruction

    return total_distance

def calculate_distances(waypoints):
    distances = dict()
    for color in waypoints:
        distances[color] = dict()

    for color1 in waypoints:
        for color2 in waypoints:
            if waypoints.index(color2) > waypoints.index(color1):
                distances[color1][color2] = waypoints.index(color2) - waypoints.index(color1)
            else:
                distances[color1][color2] = len(waypoints) - waypoints.index(color1) + waypoints.index(color2)

    return distances


def b(lines):
    availble_waypoints = list(set(lines[0]))
    distances = calculate_distances(list("roygbv"))
    waypoint_counter = Counter([wp for wp in f"r{lines[0]}"])
    current_waypoint = 'r'
    total_distance = 0

    while availble_waypoints:
        total_distance += distances[current_waypoint][current_waypoint] * (waypoint_counter[current_waypoint] - 1)
        availble_waypoints.remove(current_waypoint)
        current_waypoint, best_distance = get_next_best_option(current_waypoint, availble_waypoints, distances)
        total_distance += best_distance
        
    return total_distance


def get_next_best_option(current_waypoint, available_waypoints, distances):
    best_waypoint, best_distance = '', 0
    for wp in available_waypoints:
        if distances[current_waypoint][wp] > best_distance:
            best_waypoint, best_distance = wp, distances[current_waypoint][wp]
    return best_waypoint, best_distance