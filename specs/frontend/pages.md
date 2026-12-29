# Frontend layout
## Base layout
Layout is cut in three parts:
- Header on top
- Menu on the left
- Content on the rest of the area

### Header
Contains the name of the current page on the left and login information on the right.

### Menu
This is a collapsible menu. Each entry has an icon and a name. The name is not visible when collapsed.
On top of the menu, we have the application icon. A click on it toggle the menu collapse state.

### Content
The content will display the page corresponding of the item selected in the menu.

## Available pages
We find the following pages:
- Dashboard
- Maps
- Asset management
- System state
- Configuration

## Dashboard
A simple dashboard giving a summary of the actual configuration, the state of the system and system events.

## Maps
This page gives access to all the configured maps. Each map comes with a representation of the audio zones and actual streams. 

One map is show at a time. By clicking on a part of a map, we can navigate to another map. A list of maps is available in a top sub header.

## Asset management
The page is a library of all the available assets. Assets are maily sound files. We can browse folders, create new ones, modify the name or delete them. We can import or export assets, we can modify or delete them, we can listen to a selected asset. 

## System state
This page is a view of all the system devices. We can show the current state, retrieve the logs and update them.

## Configuration
This page gives a way to create audio zone in the current campus, add audio sources and audio destinations. We can also manage users and devices.