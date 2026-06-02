import React from 'react';
import { ListGroup, Button, Container, Row, Col, Form } from 'react-bootstrap';
import { open } from '@tauri-apps/api/dialog';

const DarkModeTable = ({
    destination,
    handleAddDestination,
    selectedPreferences,
    language,
    preferences,
    handleAddPath,
    handleAddDirectoryPath,
    handleRemovePath,
    handleSelectPreference,
    handleRemoveDestination
}) => {

    const texts = {
        EN: {
            placeholderDest: "No destination selected",
            selectFilePath: "Select file",
            selectDirectoryPath: "Select directory",
            destinationDrive: "Select destination (optional)",
            confirmDeletion: "Are you sure you want to delete the path: ",
            confirmDeleteDestination: "Are you sure you want to delete the destination: ",
            confirmTitle: "Confirm Deletion",
            noPathSelected: "No source selected"
        },
        IT: {
            placeholderDest: "Nessuna destinazione selezionata",
            selectFilePath: "Seleziona file",
            selectDirectoryPath: "Seleziona cartella",
            destinationDrive: "Seleziona destinazione (opzionale)",
            confirmDeletion: "Sei sicuro di voler eliminare il percorso: ",
            confirmDeleteDestination: "Sei sicuro di voler eliminare la destinazione: ",
            confirmTitle: "Conferma Eliminazione",
            noPathSelected: "Nessuna sorgente selezionata"
        }
    };

    const handleSelectFilePath = async () => {
        const selected = await open({ multiple: false, directory: false });
        if (selected) {
            handleAddPath(selected);
        }
    };

    const handleSelectDestinationPath = async () => {
        const selected = await open({ multiple: false, directory: true });
        if (selected) {
            handleAddDestination(selected);
        }
    };

    const handleSelectDirectoryPath = async () => {
        const selected = await open({ multiple: false, directory: true });
        if (selected) {
            handleAddDirectoryPath(selected);
        }
    };

    const confirmRemovePath = async (path) => {
        const confirmed = await confirm(`${texts[language].confirmDeletion}${path}?`, {
            title: texts[language].confirmTitle,
            type: "warning"
        });
        if (confirmed) {
            handleRemovePath(path);
        }
    };

    const confirmRemoveDestination = async () => {
        if (!destination) {
            alert(texts[language].placeholderDest);
            return;
        }
        const confirmed = await confirm(`${texts[language].confirmDeleteDestination}${destination}?`, {
            title: texts[language].confirmTitle,
            type: "warning"
        });
        if (confirmed) {
            handleRemoveDestination();
        }
    };

    const alertClicked = (path) => {
        handleSelectPreference(path);
    };

    return (
        <>
            <div className="scrollable-list-group listaPath">
                {Object.keys(preferences).length === 0 ? (
                    <p className='nopath'>{texts[language].noPathSelected}</p>
                ) : (
                    <ListGroup className="dark-list-group">
                        {Object.keys(preferences).sort().map((path, index) => (
                            <ListGroup.Item
                                action
                                onClick={() => alertClicked(path)}
                                key={index}
                                className={selectedPreferences !== null ? (selectedPreferences.path === path ? 'selected' : '') : ''}
                            >
                                <div className='list-group-item-flex'>
                                    <div className="left">{path}</div>
                                    <div className="right">
                                        <i
                                            className="bi bi-trash icon"
                                            onClick={(e) => {
                                                e.stopPropagation();
                                                confirmRemovePath(path);
                                            }}
                                        />
                                    </div>
                                </div>
                            </ListGroup.Item>
                        ))}
                    </ListGroup>
                )}
            </div>
            <Container className='Mycont'>
                <Row>
                    <Col className='col2Pers'>
                        <Button variant="outline-primary" className='buttonp w-100' onClick={handleSelectFilePath}>
                            {texts[language].selectFilePath}
                        </Button>
                    </Col>
                    <Col className='col1Pers d-flex justify-content-end'>
                        <Button variant="outline-primary" className='buttonp w-100' onClick={handleSelectDirectoryPath}>
                            {texts[language].selectDirectoryPath}
                        </Button>
                    </Col>
                    <Row className='lastRow'>
                        <Col className='d-flex flex-column lastCol'>
                            <div className="textDest-wrapper">
                                <Form.Control
                                    className='textDest'
                                    type="text"
                                    placeholder={destination !== null ? destination : texts[language].placeholderDest}
                                    aria-label="Disabled input example"
                                    disabled
                                    readOnly
                                />
                                <i
                                    className="bi bi-trash trash-icon"
                                    onClick={confirmRemoveDestination}
                                />
                            </div>
                            <Button variant="outline-primary" className='buttonp w-100 mt-2' onClick={handleSelectDestinationPath}>
                                {texts[language].destinationDrive}
                            </Button>
                        </Col>
                    </Row>
                </Row>
            </Container>
        </>
    );
};

export default DarkModeTable;
